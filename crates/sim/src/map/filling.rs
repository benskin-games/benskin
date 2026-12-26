//! What people put into the free ground between two buildings of a street: stands, booths, small
//! shops, and the walls of yards.

use fastrand::Rng;

use crate::{arena::Arena, scrapyards};

use super::{
    Building, BuildingKind, Lot, Map, PASSAGE, Street, beside::NEAR_A_STREET, row::AGAINST,
};

/// How deep the free ground beside a street is, at least, in metres.
const STRIP: f32 = 2.3;
/// Along a street, the ground is asked about in steps of this many metres.
const STEP: f32 = 0.5;
/// The way that somebody leaves open now and then, for people and bikes, in metres.
const WAY: (f32, f32) = (PASSAGE + 0.1, 4.5);
/// The length of the wall of one yard, at least and at most, in metres.
const WALL: (f32, f32) = (4.0, 13.0);
/// How often people close a yard with a wall, although something else has room.
const WALLS: f32 = 0.45;
/// From the edge of the lots to the wall of a yard, in metres.
const WALL_BEHIND: f32 = 0.6;
/// Two pieces of a wall that lie in each other are this far apart, so that they never show the same
/// face, in metres.
const PIECES_APART: f32 = 0.06;

/// So many kinds of small buildings fill one street.
const KINDS: usize = 3;

/// Something that fills a part of the free ground.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Filling {
    /// A small building.
    Small(BuildingKind),
    /// A wall in front of a yard, this long.
    Wall(f32),
}

impl Map {
    /// What stands between these buildings, along every street where people live or trade.
    pub(super) fn fillings(&self, buildings: &[Building]) -> Vec<Building> {
        let mut fillings: Vec<Building> = Vec::new();
        for street in self.streets.iter().filter(|it| it.life.fills() > 0.0) {
            // Each street has random numbers of its own: a change in one moves nothing in another.
            let own = u64::from(street.from.0.to_bits()) << 32 | u64::from(street.from.1.to_bits());
            let mut rng = Rng::with_seed(own ^ u64::from(self.seed) ^ 0xf111);
            let ground = street.area(0.0).grown(NEAR_A_STREET);
            let near = buildings.iter().chain(&fillings).filter(|it| it.area.overlaps(ground));
            let mut near: Vec<_> = near.copied().collect();
            // One street has a few kinds of them: each further kind in a view is another draw call.
            let mut kinds = street.life.fillers().to_vec();
            rng.shuffle(&mut kinds);
            kinds.truncate(KINDS);
            // The same booth stands along one street, and another one along the next.
            let variant = Rng::with_seed(own ^ 0xb007).u8(..);
            let known = near.len();
            let map = self.around(street);
            for side in [-1.0, 1.0] {
                for (from, to) in map.gaps(street, side, &near) {
                    map.fill(street, side, (from, to), (&kinds, variant), &mut rng, &mut near);
                }
            }
            fillings.extend(near.drain(known..));
        }
        fillings
    }

    /// Where nothing stands along one side of a street: from where to where, in metres.
    fn gaps(&self, street: &Street, side: f32, buildings: &[Building]) -> Vec<(f32, f32)> {
        let strip = street.lot(
            side,
            street.length() / 2.0,
            street.setback(),
            (street.length() + PASSAGE, STRIP),
        );
        let mut taken: Vec<(f32, f32)> = buildings
            .iter()
            .filter(|it| it.area.overlaps(strip))
            .map(|it| {
                let along = it.area.corners().map(|(x, z)| street.locate(x, z).along);
                (along.into_iter().fold(f32::MAX, f32::min), along.into_iter().fold(0.0, f32::max))
            })
            .collect();
        let steps = (street.length() / STEP) as u16;
        taken.extend((0..steps).map(|step| f32::from(step) * STEP).filter_map(|along| {
            let lot = street.lot(side, along + STEP / 2.0, street.setback(), (STEP, STRIP));
            let (x, z) = lot.middle();
            let is_free = self.is_in_a_zone(x, z)
                && self.has_ground(x, z)
                && self
                    .streets
                    .iter()
                    .all(|it| it == street || !it.area(it.setback() - 0.1).overlaps(lot))
                && self.shortcuts.iter().all(|it| {
                    !it.free().grown(0.3).overlaps(lot) && !it.yard().grown(0.3).overlaps(lot)
                });
            (!is_free).then_some((along, along + STEP))
        }));
        taken.push((street.length(), f32::MAX));
        taken.sort_by(|one, other| one.0.total_cmp(&other.0));
        let (mut gaps, mut done) = (Vec::new(), 0.0_f32);
        for (from, to) in taken {
            if from > done {
                gaps.push((done, from));
            }
            done = done.max(to);
        }
        gaps
    }

    /// Fills one gap from its start to its end, and leaves a way open now and then.
    fn fill(
        &self,
        street: &Street,
        side: f32,
        (from, to): (f32, f32),
        (kinds, variant): (&[BuildingKind], u8),
        rng: &mut Rng,
        buildings: &mut Vec<Building>,
    ) {
        let life = street.life;
        let between = |(least, most): (f32, f32), roll: f32| least + (most - least) * roll;
        let mut done = from;
        while to - done > PASSAGE {
            let is_filled = rng.f32() < life.fills();
            let (long, beside) = (between(WALL, rng.f32()), between(AGAINST, rng.f32()));
            let way = between(WAY, rng.f32());
            let mut kinds = kinds.to_vec();
            rng.shuffle(&mut kinds);
            // Without this roll, everything on the streets of today would move.
            rng.u8(..);
            let has_yard = rng.f32() < WALLS;
            if !is_filled {
                done += way;
                continue;
            }
            let start = done + beside;
            // Up to the next building, or so that a bike gets through between the two.
            let room = to - start;
            let fits = |width: f32| {
                let left = room - width;
                (AGAINST.0..=AGAINST.1).contains(&left) || left >= PASSAGE
            };
            let most = room - AGAINST.0;
            let wall = if most <= long { most } else { long.min(most - PASSAGE).max(WALL.0) };
            let walls = vec![Filling::Wall(wall), Filling::Wall(most)].into_iter();
            // The walls come first or last.
            let first = if has_yard { walls.clone() } else { Vec::new().into_iter() };
            let mut tries = first.chain(kinds.into_iter().map(Filling::Small)).chain(walls);
            let found = tries.find_map(|it| {
                let width = match it {
                    Filling::Small(kind) => kind.size().0,
                    Filling::Wall(long) => long,
                };
                let new = place(street, side, start, it, variant)?;
                let has_room = new.iter().all(|it| self.fits_between(&it.area, buildings));
                (fits(width) && has_room).then_some((width, new))
            });
            if let Some((width, new)) = found {
                done = start + width;
                buildings.extend(new);
            } else {
                done += way;
            }
        }
    }

    /// Whether something small has room there. It stands against its neighbours or leaves a passage:
    /// a bike would get caught between them otherwise.
    fn fits_between(&self, area: &Lot, buildings: &[Building]) -> bool {
        let (close, against) = (area.grown(AGAINST.0 / 2.0), area.grown(AGAINST.1 + 0.1));
        let passage = area.grown(PASSAGE);
        let arena = Arena::of(&self.places).map(|it| it.free());
        self.has_a_lot(area)
            // A booth has no base of stones: on a slope, one side of it would hang in the air.
            && !self.is_steep(area)
            && arena.iter().flatten().all(|it| !it.overlaps(area))
            && scrapyards::yards(&self.places).iter().all(|it| it.is_clear_of(area))
            && self.shortcuts.iter().all(|it| {
                !it.free().grown(0.3).overlaps(area) && !it.yard().grown(0.3).overlaps(area)
            })
            && buildings.iter().all(|it| {
                !it.area.overlaps(passage)
                    || (it.kind.has_neighbours()
                        && it.area.overlaps(against)
                        && !it.area.overlaps(close))
            })
            // This takes long, so it comes last.
            && self.waters.leaves(area)
    }
}

/// The parts of a filling that starts this far along the street. `None` when it is too short.
fn place(
    street: &Street,
    side: f32,
    start: f32,
    filling: Filling,
    variant: u8,
) -> Option<Vec<Building>> {
    let long = match filling {
        Filling::Small(kind) => {
            let middle = start + kind.size().0 / 2.0;
            return Some(vec![street.building(kind, side, middle, street.setback(), variant)]);
        }
        Filling::Wall(long) => long,
    };
    let width = BuildingKind::YardWall.size().0;
    if long < width {
        return None;
    }
    let count = (long / width).ceil() as u8;
    let step = (long - width) / f32::from(count.max(2) - 1);
    let piece = |number: u8| {
        let middle = start + width / 2.0 + step * f32::from(number);
        let from = street.setback() + WALL_BEHIND + f32::from(number % 2) * PIECES_APART;
        street.building(BuildingKind::YardWall, side, middle, from, number)
    };
    Some((0..count).map(piece).collect())
}
