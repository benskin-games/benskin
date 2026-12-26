//! What grows in the forest around a village: a tree every few metres, and high grass and bushes
//! below them. There are far too many trees to keep a list, so each part of the map finds its own.
//! The same seed always gives the same forest. Lengths are in metres.

use fastrand::Rng;

use crate::{
    map::{Area, Behind, Life, Lot, Map, Street, smooth},
    region::RegionKind,
    water::Waters,
};

/// Side of a square that has one tree or none.
const TREE_EVERY: f32 = 5.0;
/// How many of these squares have one.
const TREES: f32 = 0.8;
/// How far a tree stands from the edge of its square, at least, so that two trunks never touch.
const FROM_ITS_EDGE: f32 = 0.6;
/// From the middle of a path to a trunk, at least: a rider who slips off the path still passes.
const BESIDE_A_PATH: f32 = 2.8;
/// The same for the yard of a group of houses.
const BESIDE_A_YARD: f32 = 13.0;
/// From a wall to a trunk, at least.
const BESIDE_A_HOUSE: f32 = 5.0;
/// From one of the plants beside a path to a trunk, at least.
const BESIDE_A_PLANT: f32 = 2.2;
/// How far around a part of the map something matters to its trees.
const MATTERS: f32 = 20.0;
/// High grass starts at the first distance from the middle of a path, and is thickest from the
/// second one on.
const GRASS_BESIDE_A_PATH: (f32, f32) = (0.6, 1.7);
/// The same around a yard.
const GRASS_BESIDE_A_YARD: (f32, f32) = (9.0, 14.0);
/// People keep the grass low around a house, up to this distance from its walls.
const GRASS_BESIDE_A_HOUSE: (f32, f32) = (2.5, 5.0);
/// Light falls through the gap above a path up to there, and grass needs light. Deeper in the
/// forest, broad leaves take its place.
const LIGHT_BESIDE_A_PATH: (f32, f32) = (3.0, 9.0);

/// The kinds of forest trees.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TreeKind {
    /// The highest one, with roots like walls.
    Giant,
    /// One of the many that hold the roof of leaves.
    Tall,
    /// It grows first where someone cut the forest: a thin trunk and leaves like umbrellas.
    Umbrella,
    /// A palm in the shade.
    Palm,
}

impl TreeKind {
    /// Every kind.
    pub const ALL: [Self; 4] = [Self::Giant, Self::Tall, Self::Umbrella, Self::Palm];

    /// Half the width of its trunk, where a bike hits it.
    #[must_use]
    pub fn trunk(self) -> f32 {
        match self {
            Self::Giant => 0.6,
            Self::Tall => 0.26,
            Self::Umbrella => 0.16,
            Self::Palm => 0.22,
        }
    }
}

/// A tree of the forest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tree {
    /// What it is.
    pub kind: TreeKind,
    /// Its foot.
    pub at: (f32, f32),
    /// Its size, as a share of the usual one.
    pub size: f32,
    /// Which way it looks, as a share of a whole turn.
    pub turn: f32,
}

/// The forest of a map.
#[derive(Debug, Clone, PartialEq)]
pub struct Forest {
    seed: u32,
    /// The part of the map it covers.
    area: Area,
    streets: Vec<Street>,
    built: Vec<Lot>,
    plants: Vec<(f32, f32)>,
    waters: Waters,
    /// The forests of the maps behind the gates.
    behind: Behind<Self>,
}

/// No place is in it.
const NOWHERE: Area = Area { low: (f32::MAX, f32::MAX), high: (f32::MIN, f32::MIN) };

impl Forest {
    /// The forest of this map, or behind its gates, if there is one.
    #[must_use]
    pub fn of(map: &Map) -> Option<Self> {
        let own = Self::on(map.alone());
        if own.is_none() && map.joins().all(|(_, there)| Self::on(there).is_none()) {
            return None;
        }
        let or_none = |forest: Option<Self>, map: &Map| forest.unwrap_or_else(|| Self::none(map));
        // A map without a forest answers too, so that this one ends at the gate on both maps.
        let behind = Behind::of(map, |there| or_none(Self::on(there), there));
        Some(Self { behind, ..or_none(own, map) })
    }

    /// No tree and no high grass anywhere.
    fn none(map: &Map) -> Self {
        Self {
            seed: map.seed,
            area: NOWHERE,
            streets: Vec::new(),
            built: Vec::new(),
            plants: Vec::new(),
            waters: Waters::default(),
            behind: Behind::default(),
        }
    }

    /// The forest of one map alone: only a village stands in the middle of it.
    fn on(map: &Map) -> Option<Self> {
        let area = map.zones.first()?.area;
        (map.region.kind() == RegionKind::Village).then(|| Self {
            seed: map.seed,
            area,
            streets: map.streets.clone(),
            built: map.buildings().into_iter().map(|it| it.area).collect(),
            plants: map.objects().into_iter().map(|it| it.at).collect(),
            waters: map.waters.clone(),
            behind: Behind::default(),
        })
    }

    /// The same forest inside `area`, faster to ask: it forgets what is too far to matter there.
    #[must_use]
    pub fn within(&self, area: &Area) -> Self {
        let near = area.grown(MATTERS);
        let streets = self.streets.iter().filter(|it| it.area(0.0).overlaps(near));
        Self {
            seed: self.seed,
            area: self.area,
            streets: streets.copied().collect(),
            built: self.built.iter().filter(|it| it.overlaps(near)).copied().collect(),
            plants: self.plants.iter().filter(|it| near.contains(it.0, it.1)).copied().collect(),
            waters: self.waters.within(&near),
            behind: self.behind.within(area, Self::within),
        }
    }

    /// Every tree whose foot is in this part of the map.
    #[must_use]
    pub fn trees(&self, area: &Area) -> Vec<Tree> {
        let part = self.within(area);
        let squares = |low: f32, high: f32| {
            (low / TREE_EVERY).floor() as i32..(high / TREE_EVERY).ceil() as i32
        };
        let rows = squares(area.low.1, area.high.1);
        let all = rows.flat_map(|row| {
            squares(area.low.0, area.high.0).filter_map(move |column| tree(self.seed, column, row))
        });
        let is_here = |(x, z): (f32, f32)| {
            (area.low.0..area.high.0).contains(&x) && (area.low.1..area.high.1).contains(&z)
        };
        let mut trees: Vec<_> = all.filter(|it| is_here(it.at) && part.has_room(it)).collect();
        for (join, there, part) in self.behind.parts(area) {
            trees.retain(|it| join.over_there(it.at).is_none());
            let near = there.trees(&part).into_iter().map(|it| {
                let turn = join.turned_on(it.turn);
                Tree { at: join.laid().out(it.at), turn, ..it }
            });
            trees.extend(near.filter(|it| is_here(it.at) && join.over_there(it.at).is_some()));
        }
        trees
    }

    fn has_room(&self, tree: &Tree) -> bool {
        let ((x, z), trunk) = (tree.at, tree.kind.trunk());
        self.area.contains(x, z)
            && self.streets.iter().all(|street| {
                let place = street.locate(x, z);
                let away = place.across.abs().max(place.beyond);
                away - trunk > if is_yard(street) { BESIDE_A_YARD } else { BESIDE_A_PATH }
            })
            && self.built.iter().all(|it| it.distance(x, z) - trunk > BESIDE_A_HOUSE)
            && self.plants.iter().all(|at| (at.0 - x).hypot(at.1 - z) - trunk > BESIDE_A_PLANT)
            && !self.waters.is_near(x, z, trunk)
    }

    /// How thick and high the grass and the bushes are, from 0 for free ground to 1.
    #[must_use]
    pub fn undergrowth(&self, x: f32, z: f32) -> f32 {
        self.behind.mixed((x, z), || self.own_undergrowth(x, z), Self::undergrowth)
    }

    fn own_undergrowth(&self, x: f32, z: f32) -> f32 {
        if !self.area.contains(x, z) || self.waters.depth(x, z) > 0.0 {
            return 0.0;
        }
        let beside = |(from, to): (f32, f32), away: f32| smooth(from, to, away);
        let bridges = self.waters.bridges.iter().map(|it| it.area().distance(x, z));
        let mut thick = beside((0.2, 1.2), bridges.fold(f32::MAX, f32::min));
        for street in &self.streets {
            let place = street.locate(x, z);
            let away = place.across.abs().max(place.beyond);
            let free = if is_yard(street) { GRASS_BESIDE_A_YARD } else { GRASS_BESIDE_A_PATH };
            thick = thick.min(beside(free, away));
        }
        for house in &self.built {
            thick = thick.min(beside(GRASS_BESIDE_A_HOUSE, house.distance(x, z)));
        }
        thick
    }

    /// How much light reaches the ground, from 0 in the deep forest to 1 on a path or in a yard.
    #[must_use]
    pub fn light(&self, x: f32, z: f32) -> f32 {
        self.behind.mixed((x, z), || self.own_light(x, z), Self::light)
    }

    fn own_light(&self, x: f32, z: f32) -> f32 {
        let (from, to) = LIGHT_BESIDE_A_PATH;
        let ways = self.streets.iter().map(|street| {
            let place = street.locate(x, z);
            let wide = if is_yard(street) { BESIDE_A_YARD } else { 0.0 };
            1.0 - smooth(from + wide, to + wide, place.across.abs().max(place.beyond))
        });
        let is_on_a_bank = self.waters.is_near(x, z, from);
        ways.fold(if is_on_a_bank { 1.0 } else { 0.0 }, f32::max)
    }
}

fn is_yard(street: &Street) -> bool {
    street.life != Life::Forest
}

/// The tree of a square, wherever it is.
fn tree(seed: u32, column: i32, row: i32) -> Option<Tree> {
    let place = u64::from(column.cast_unsigned()) << 32 | u64::from(row.cast_unsigned());
    let mut rng = Rng::with_seed(place ^ u64::from(seed) << 13 ^ 0x7e3);
    // The first numbers of two seeds that are close to each other are alike.
    rng.u64(..);
    if rng.f32() > TREES {
        return None;
    }
    let kind = match rng.u8(0..20) {
        0 => TreeKind::Giant,
        1..=3 => TreeKind::Umbrella,
        4 | 5 => TreeKind::Palm,
        _ => TreeKind::Tall,
    };
    let mut along = |step: i32| {
        let inside = FROM_ITS_EDGE + (TREE_EVERY - 2.0 * FROM_ITS_EDGE) * rng.f32();
        step as f32 * TREE_EVERY + inside
    };
    let at = (along(column), along(row));
    Some(Tree { kind, at, size: 0.8 + 0.35 * rng.f32(), turn: rng.f32() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::Region;

    fn village() -> (Map, Forest) {
        let map = Map::of(Region::ForestVillage, 21);
        let forest = Forest::of(&map).expect("the village stands in a forest");
        (map, forest)
    }

    #[test]
    fn only_a_village_stands_in_a_forest() {
        assert_eq!(Forest::of(&Map::of(Region::LargeTown, 21)), None);
        assert_eq!(Forest::of(&Map::of(Region::FirstRoad, 21)), None);
    }

    #[test]
    fn no_tree_stands_on_a_path_in_a_yard_or_in_the_water() {
        let (map, forest) = village();
        let trees = forest.trees(&map.zones[0].area);
        // About one for each 35 square metres.
        assert!((90_000..130_000).contains(&trees.len()), "{}", trees.len());
        for street in &map.streets {
            let near = street.area(0.0).grown(4.0);
            let on_it = trees.iter().filter(|it| near.contains(it.at.0, it.at.1));
            for tree in on_it {
                let place = street.locate(tree.at.0, tree.at.1);
                assert!(place.across.abs().max(place.beyond) > 2.0, "{tree:?}");
            }
        }
        assert!(trees.iter().all(|it| map.waters.bed(it.at.0, it.at.1) == 0.0));
    }

    #[test]
    fn a_part_of_the_forest_is_like_the_whole() {
        let (_, forest) = village();
        let whole = forest.trees(&Area { low: (-60.0, -60.0), high: (60.0, 60.0) });
        let parts = [(-60.0, -60.0), (0.0, -60.0), (-60.0, 0.0), (0.0, 0.0)]
            .map(|(x, z)| forest.trees(&Area { low: (x, z), high: (x + 60.0, z + 60.0) }));
        let parts = parts.concat();
        assert_eq!(parts.len(), whole.len());
        assert!(parts.iter().all(|tree| whole.contains(tree)));
    }

    #[test]
    fn grass_leaves_the_path_free_and_is_high_beside_it() {
        let (map, forest) = village();
        let paths = map.streets.iter().filter(|it| it.life == Life::Forest);
        for path in paths.step_by(9) {
            let middle = path.length() / 2.0;
            let grass = |across: f32| {
                let (x, z) = path.point(middle, across);
                forest.undergrowth(x, z)
            };
            assert_eq!((grass(0.0), grass(0.5), grass(-0.5)), (0.0, 0.0, 0.0));
            let (x, z) = path.point(middle, 0.0);
            let is_wet = map.waters.is_near(x, z, 3.0);
            assert!(is_wet || (grass(2.0) > 0.9 && grass(-2.0) > 0.9));
        }
    }
}
