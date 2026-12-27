//! The boats of a town on a lake: tied up beside the boardwalks, and out on the open water.

use fastrand::Rng;

use super::{Clutter, Kept};
use crate::{
    map::{Lot, Map},
    water::{Deck, DeckKind, Waters},
};

/// From one place beside a boardwalk to the next, in metres.
const STEP: f32 = 13.0;
/// How far from the planks a boat lies, in metres.
const BESIDE: f32 = 0.35;
/// One place in so many has a boat.
const ONE_IN: u8 = 3;
/// So often someone looks for a place between the houses or in front of them, and how far from the
/// middle of a boardwalk, in metres.
const TRIES: usize = 700;
const AWAY: (f32, f32) = (6.0, 60.0);
/// Water that carries a boat, in metres.
const DEEP: f32 = 0.6;

/// The boats of this map. Two may lie at one place, and one may lie where a house stands.
pub(super) fn boats(map: &Map) -> Vec<Kept> {
    let mut rng = Rng::with_seed(u64::from(map.seed) ^ 0x1a6e);
    let decks = map.waters.decks();
    let walks: Vec<&Deck> = decks.iter().filter(|it| it.kind == DeckKind::Walk).collect();
    let mut boats: Vec<Kept> = walks.iter().flat_map(|walk| tied(walk, &mut rng)).collect();
    if !walks.is_empty() {
        boats.extend((0..TRIES).filter_map(|_| anchored(&walks, &mut rng)));
    }
    boats.retain(|it| floats(&map.waters, &it.area));
    boats
}

/// Whether a boat has water under all of it, and no planks over it.
fn floats(waters: &Waters, area: &Lot) -> bool {
    waters.is_free_of_decks(&area.grown(BESIDE / 2.0))
        && area.corners().iter().all(|&(x, z)| waters.depth(x, z) > DEEP)
}

fn lying(kind: Clutter, middle: (f32, f32), towards: (f32, f32)) -> Kept {
    let (wide, long, _) = kind.size();
    Kept { kind, area: Lot::around(middle, (long / 2.0, wide / 2.0), towards), towards }
}

fn one_of_two(rng: &mut Rng) -> Clutter {
    if rng.bool() { Clutter::Boat } else { Clutter::BlueBoat }
}

/// Boats on both sides of a boardwalk, along it.
fn tied(walk: &Deck, rng: &mut Rng) -> Vec<Kept> {
    let ((x, z), (long, wide)) = (walk.area.middle(), walk.area.size());
    let (ahead_x, ahead_z) = walk.area.ahead();
    let places = (long / STEP) as u16;
    let mut boats = Vec::new();
    for (place, side) in (0..places).flat_map(|place| [(place, -1.0), (place, 1.0)]) {
        let kind = one_of_two(rng);
        if rng.u8(0..ONE_IN) > 0 {
            continue;
        }
        let along = (f32::from(place) + 0.5 - f32::from(places) / 2.0) * STEP + rng.f32() * 2.0;
        let across = side * (wide / 2.0 + BESIDE + kind.size().0 / 2.0);
        let middle =
            (x + ahead_x * along - ahead_z * across, z + ahead_z * along + ahead_x * across);
        let way = if rng.bool() { 1.0 } else { -1.0 };
        boats.push(lying(kind, middle, (ahead_x * way, ahead_z * way)));
    }
    boats
}

/// A boat at anchor somewhere around a boardwalk. Between the houses it lies along it, and further out it
/// turns into the wind.
fn anchored(walks: &[&Deck], rng: &mut Rng) -> Option<Kept> {
    let walk = rng.choice(walks)?.area;
    let (x, z) = walk.middle();
    let (sin, cos) = (rng.f32() * std::f32::consts::TAU).sin_cos();
    let away = AWAY.0 + (AWAY.1 - AWAY.0) * rng.f32();
    let (ahead_x, ahead_z) = if away < AWAY.1 / 2.0 { walk.ahead() } else { (-0.86, -0.5) };
    let (lean, up) = (rng.f32() * 0.5 - 0.25).sin_cos();
    let towards = (ahead_x * up - ahead_z * lean, ahead_z * up + ahead_x * lean);
    Some(lying(one_of_two(rng), (x + cos * away, z + sin * away), towards))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{clutter::clutter, region::Region};

    #[test]
    fn many_boats_float_between_the_houses_on_the_lake() {
        let map = Map::of(Region::LakeTown, 1);
        let boats: Vec<Kept> = clutter(&map).into_iter().filter(|it| it.kind.floats()).collect();
        assert!((80..250).contains(&boats.len()), "{}", boats.len());
        for boat in &boats {
            assert!(floats(&map.waters, &boat.area), "{boat:?}");
            assert!(map.buildings().iter().all(|it| !it.area.overlaps(boat.area)), "{boat:?}");
        }
    }
}
