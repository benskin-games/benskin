//! Where water stands on the street, so that no wave crosses dry ground. These are the shores that
//! `water.wesl` draws around a puddle, and `wet.wesl` around the water in the ruts: a number that
//! changes there changes here too.

use benskin_sim::{
    country::Laid,
    region::Region,
    relief::{Cover, Relief},
    soil::Soils,
};
use bevy::{ecs::system::SystemParam, math::Vec3Swizzles, prelude::*, tasks::ComputeTaskPool};

use crate::{
    country_net::corner,
    ground::{Shape, Town},
    hazard::PUDDLE_SIZE,
    view::SHORE,
    waves::Square,
};

/// What asphalt drinks, in its cracks.
const TAR_DRINKS: f32 = 0.3;
/// How much lower the ground of a worn rut counts.
const RUT: f32 = 0.16;
/// A street is never as wet as this.
const NEVER: f32 = f32::MAX;
/// Nobody has asked yet how wet the street must be here.
const UNKNOWN: f32 = f32::INFINITY;
/// So many cells find out in one frame, each in up to a millionth of a second. A fast bike brings
/// 620 new ones in a frame.
const LEARNT: usize = 1024;
/// One thread finds out about so many of them at a time.
const ASKS: usize = 128;
/// The water of the puddles is looked at again after the square moved this far, in cells. That is
/// less than the calm border of the waves.
const MOVED: i32 = 6;
/// A smaller change of a puddle does not matter, as a share of its size.
const GREW: f32 = 0.01;

/// The noise of `street_water.wesl`: its height, then how it tips.
fn noise(at: Vec2) -> (f32, Vec2) {
    let cell = at.floor();
    let part = at - cell;
    let ease = part * part * (3.0 - 2.0 * part);
    let [a, b, c, d] = [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE].map(|at| corner(cell + at));
    let twist = a - b - c + d;
    let height = a + (b - a) * ease.x + (c - a) * ease.y + twist * ease.x * ease.y;
    (height, 6.0 * part * (1.0 - part) * (Vec2::new(b - a, c - a) + twist * ease.yx()))
}

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let share = ((at - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// Whether the water of this puddle covers a place. The bays of the shore belong to the country.
fn in_puddle(puddle: &Transform, at: Vec2, laid: Laid) -> bool {
    let half = PUDDLE_SIZE.xz() * puddle.scale.xz() * SHORE / 2.0;
    let away = (at - puddle.translation.xz()) / half;
    // The mesh ends there, and most places are far from every puddle.
    if away.length_squared() > 1.0 {
        return false;
    }
    let at = Vec2::from(laid.out(at.into()));
    let bend = noise(at * 0.75 + 5.0).1 * 0.05;
    let shore = noise(at * 0.8).0 * 0.6 + noise(at * 2.3).0 * 0.28 + noise(at * 7.0).0 * 0.12;
    1.0 - (away / 2.0 + bend).length() * 2.0 - 0.44 * shore > 0.1
}

/// How wet the street must be before water stands at this place. Above 1, it never does.
///
/// The shader also moves the tracks of the wheels a little with the stains of the ground. This does
/// not, so its shore can lie a few centimetres beside the one that the player sees.
fn stands_from(relief: &Relief, soils: &Soils, laid: Laid, at: Vec2) -> f32 {
    let place = Vec2::from(laid.out(at.into()));
    let low = noise(place * Vec2::new(0.3, 0.17)).0 * 0.62
        + noise(place * 1.1).0 * 0.24
        + noise(place * 4.1).0 * 0.11
        + noise(place * 13.0).0 * 0.03;
    // Even clay in the deepest rut needs more than this, so many places are done here.
    if low <= 0.5 - RUT {
        return NEVER;
    }
    let worn = relief.worn(at.x, at.y);
    let low = low + RUT * worn;
    if low <= 0.5 {
        return NEVER;
    }
    let Cover { across, asphalt, .. } = relief.cover(at.x, at.y);
    let beside = |track: f32, wide: f32| 1.0 - smooth(0.25, wide, (across - track).abs());
    let track = beside(0.95, 0.75).max(beside(2.6, 0.8)) * (1.0 - smooth(3.6, 4.6, across));
    let packed = (track * 0.8).max(worn).clamp(0.0, 1.0);
    let earth = (1.0 - 0.45 * packed) * soils.drinks(at.x, at.y);
    let drinks = if asphalt > 0.0 { TAR_DRINKS } else { earth };
    (1.0 - low) / 0.5_f32.lerp(0.12, smooth(0.0, 1.0, drinks))
}

/// The ground that the rain falls on.
#[derive(SystemParam)]
pub(crate) struct Land<'w> {
    shape: Option<Res<'w, Shape>>,
    town: Option<Res<'w, Town>>,
}

impl Land<'_> {
    /// Whether a river or the sea is within this many metres of a place.
    pub(crate) fn has_open_water(&self, at: Vec2, metres: f32) -> bool {
        self.town.as_ref().is_some_and(|town| town.0.shown().waters.is_near(at.x, at.y, metres))
    }

    /// How the map lies in the country.
    pub(crate) fn laid(&self) -> Laid {
        let own = |town: &Res<Town>| town.0.region.laid();
        self.town.as_ref().map_or(Region::LargeTown.laid(), own)
    }

    /// How to ask [`stands_from`] about each place. Without a map, water stands on
    /// all wet ground.
    pub(crate) fn stands_from(&self) -> impl Fn(Vec2) -> f32 + Sync {
        let known = self.shape.as_ref().zip(self.town.as_ref());
        let known = known.map(|(shape, town)| (&shape.0, town.0.shown().soils()));
        let waters = self.town.as_ref().map(|town| &town.0.shown().waters);
        let laid = self.laid();
        move |at| {
            if waters.is_some_and(|waters| waters.depth(at.x, at.y) > 0.0) {
                return 0.0;
            }
            known
                .as_ref()
                .map_or(f32::MIN_POSITIVE, |(relief, soils)| stands_from(relief, soils, laid, at))
        }
    }
}

/// Which cells around the player have water now.
#[derive(Debug)]
pub(crate) struct Shores {
    square: Square,
    /// How the map of the puddles lies in the country.
    pub(crate) laid: Laid,
    /// How wet the street must be before water stands in each cell.
    from: Vec<f32>,
    /// 1 where a puddle is.
    pools: Vec<f32>,
    /// The puddles in `pools`, and the first cell of the square at that time.
    drawn: (Vec<Transform>, IVec2),
    /// 1 where any water is.
    water: Vec<f32>,
    /// The places in the memory of the unknown cells, some of them twice.
    unknown: Vec<usize>,
}

impl Shores {
    pub(crate) fn new(square: Square) -> Self {
        let cells = square.side * square.side;
        let dry = vec![0.0; cells];
        let from = vec![UNKNOWN; cells];
        let drawn = (Vec::new(), square.first);
        let laid = Region::LargeTown.laid();
        Self {
            square,
            laid,
            from,
            pools: dry.clone(),
            drawn,
            water: dry,
            unknown: (0..cells).collect(),
        }
    }

    /// 1 for each cell with water, and 0 for dry ground.
    pub(crate) fn water(&self) -> &[f32] {
        &self.water
    }

    /// Finds the water in the square of the waves, on a street this wet.
    pub(crate) fn find(
        &mut self,
        square: Square,
        // `None` where only the rain brings water, and it is dry.
        wetness: Option<f32>,
        puddles: impl Iterator<Item = Transform>,
        stands_from: impl Fn(Vec2) -> f32 + Sync,
    ) {
        let old = std::mem::replace(&mut self.square, square);
        if square != old {
            square.for_each_new(old, |index| {
                self.from[index] = UNKNOWN;
                self.unknown.push(index);
            });
        }
        // On a dry street nobody asks, and the list grows.
        if self.unknown.len() > 2 * self.from.len() {
            self.unknown.sort_unstable();
            self.unknown.dedup();
        }
        if wetness.is_some() {
            self.learn(stands_from);
        }
        self.draw_puddles(puddles);
        for ((water, from), pool) in self.water.iter_mut().zip(&self.from).zip(&self.pools) {
            *water = if wetness.is_some_and(|wetness| *from <= wetness) { 1.0 } else { *pool };
        }
    }

    fn learn(&mut self, stands_from: impl Fn(Vec2) -> f32 + Sync) {
        let last = self.unknown.split_off(self.unknown.len().saturating_sub(LEARNT));
        let asked: Vec<usize> = last.into_iter().filter(|&it| self.from[it] == UNKNOWN).collect();
        let ask = |part: &[usize]| -> Vec<f32> {
            let place = |&index: &usize| self.square.middle(self.square.cell_at(index));
            part.iter().map(|index| stands_from(place(index))).collect()
        };
        // Several threads share the work, because the frame waits for it. A test may have none.
        let answers = match ComputeTaskPool::try_get() {
            Some(pool) if asked.len() > ASKS => pool.scope(|scope| {
                for part in asked.chunks(ASKS) {
                    let ask = &ask;
                    scope.spawn(async move { ask(part) });
                }
            }),
            _ => vec![ask(&asked)],
        };
        for (index, from) in asked.into_iter().zip(answers.into_iter().flatten()) {
            self.from[index] = from;
        }
    }

    fn draw_puddles(&mut self, puddles: impl Iterator<Item = Transform>) {
        let Square { side, cell, first } = self.square;
        let middle = (first + side as i32 / 2).as_vec2() * cell;
        let reach = side as f32 * cell / 2.0;
        let half = |puddle: &Transform| PUDDLE_SIZE.xz() * puddle.scale.xz() * SHORE / 2.0;
        let near: Vec<_> = puddles
            .filter(|puddle| {
                let away = (puddle.translation.xz() - middle).abs() - half(puddle);
                away.max_element() < reach
            })
            .collect();
        let (old, at) = &self.drawn;
        let is_same = |(a, b): (&Transform, &Transform)| {
            a.translation.xz() == b.translation.xz() && (a.scale.x - b.scale.x).abs() < GREW
        };
        let has_moved = (first - *at).abs().max_element() >= MOVED;
        if !has_moved && near.len() == old.len() && near.iter().zip(old).all(is_same) {
            return;
        }
        self.pools.fill(0.0);
        for puddle in &near {
            let place = puddle.translation.xz();
            let low = ((place - half(puddle)) / cell).floor().as_ivec2().max(first);
            let high =
                ((place + half(puddle)) / cell).ceil().as_ivec2().min(first + side as i32 - 1);
            for z in low.y..=high.y {
                for x in low.x..=high.x {
                    let at = IVec2::new(x, z);
                    if in_puddle(puddle, self.square.middle(at), self.laid) {
                        self.pools[self.square.index(at)] = 1.0;
                    }
                }
            }
        }
        self.drawn = (near, first);
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::soil::Soil;

    use super::*;

    const HERE: Laid = Laid { at: (0.0, 0.0), turn: 0.0 };
    const SQUARE: Square = Square { side: 128, cell: 0.1, first: IVec2::splat(-64) };

    fn wet_at(shores: &Shores, at: Vec2) -> bool {
        let square = shores.square;
        shores.water()[square.index((at / square.cell).floor().as_ivec2())] == 1.0
    }

    #[test]
    fn a_puddle_has_water_in_its_middle_and_none_beyond_its_shore() {
        let puddle = Transform::from_xyz(2.0, 0.0, 1.0);
        assert!(in_puddle(&puddle, Vec2::new(2.0, 1.0), HERE));
        assert!(!in_puddle(&puddle, Vec2::new(4.1, 1.0), HERE));
        assert!(!in_puddle(&puddle.with_scale(Vec3::splat(0.5)), Vec2::new(3.1, 1.0), HERE));
    }

    #[test]
    fn ground_between_two_puddles_is_dry_until_the_street_is_flooded() {
        let puddles = [Transform::from_xyz(-3.0, 0.0, 0.0), Transform::from_xyz(3.0, 0.0, 0.0)];
        let mut shores = Shores::new(SQUARE);
        let mut find = |wetness: f32| {
            for _ in 0..16 {
                shores.find(SQUARE, Some(wetness), puddles.into_iter(), |_| 0.6);
            }
            [-3.0, 0.0, 3.0].map(|x| wet_at(&shores, Vec2::X * x))
        };
        assert_eq!(find(0.5), [true, false, true]);
        assert_eq!(find(0.7), [true; 3]);
        assert_eq!(find(0.0), [true, false, true]);
    }

    #[test]
    fn water_keeps_its_place_while_the_square_follows_the_player() {
        let puddle = Transform::from_xyz(3.0, 0.0, 0.0);
        let mut shores = Shores::new(SQUARE);
        for step in 0..40 {
            let square = Square { first: SQUARE.first + IVec2::X * step, ..SQUARE };
            shores.find(square, Some(0.0), std::iter::once(puddle), |_| NEVER);
            assert!(wet_at(&shores, Vec2::X * 3.0) && !wet_at(&shores, Vec2::X * 0.5));
        }
    }

    #[test]
    fn more_rain_never_takes_water_away_and_sand_keeps_less_of_it() {
        let map = crate::street::map();
        let relief = Relief::of(&map);
        let on = |soil| {
            let mut map = map.clone();
            map.zones.iter_mut().for_each(|zone| zone.soil = soil);
            let soils = map.soils();
            let places = (0..2500).map(|n| Vec2::new((n % 50) as f32, (n / 50) as f32) * 0.31);
            places.filter(|at| stands_from(&relief, &soils, HERE, *at) <= 1.0).count()
        };
        let (clay, sand) = (on(Soil::RedClay), on(Soil::CoastSand));
        assert!(clay > 2 * sand && sand > 0, "{clay} on clay, {sand} on sand");
    }
}
