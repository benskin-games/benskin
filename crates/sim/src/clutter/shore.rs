//! The boats of a fishing village: some lie on the beach with their nets, some float.

use fastrand::Rng;

use super::{Clutter, Kept};
use crate::map::{Lot, Map, PlaceKind};

/// How far from the middle of the village the boats lie, in metres. The shore is about 80 metres away.
const AROUND: f32 = 130.0;
/// From one place on the beach to the next.
const STEP: f32 = 7.5;
/// What lies on the beach, one place after the other. Where there is nothing, people walk to the
/// water.
const ON_THE_BEACH: [Option<Clutter>; 9] = [
    Some(Clutter::Boat),
    Some(Clutter::BlueBoat),
    None,
    Some(Clutter::Nets),
    Some(Clutter::BlueBoat),
    Some(Clutter::Boat),
    None,
    Some(Clutter::OldBoat),
    None,
];
/// Every so many places on the beach, a boat floats in front of it.
const FLOATS: usize = 3;
/// How far from the line where the water starts the middle of each thing is. A boat on the beach
/// has its stern in the water, and the others lie on level ground.
const BOAT: f32 = -4.4;
const DRY: f32 = -12.0;
const AFLOAT: (f32, f32) = (12.0, 24.0);

/// The boats and the nets along the shore of each fishing village. Some may lie where something else
/// stands.
pub(super) fn boats(map: &Map) -> Vec<Kept> {
    let mut rng = Rng::with_seed(u64::from(map.seed) ^ 0xb0a7);
    let villages = map.places.iter().filter(|it| it.kind == PlaceKind::FishingVillage);
    villages.flat_map(|village| along_the_shore(map, village.at, &mut rng)).collect()
}

fn along_the_shore(map: &Map, village: (f32, f32), rng: &mut Rng) -> Vec<Kept> {
    let shore = map.waters.shore();
    let mut kept = Vec::new();
    let (mut number, mut left) = (0, 0.0);
    for ends in shore.windows(2) {
        let (from, to) = (ends[0], ends[1]);
        let (x, z) = (to.0 - from.0, to.1 - from.1);
        let length = x.hypot(z);
        // Who follows the shore has the sea on the right.
        let along = (x / length, z / length);
        let out = (-along.1, along.0);
        while left < length {
            let at = (from.0 + along.0 * left, from.1 + along.1 * left);
            left += STEP;
            if (at.0 - village.0).hypot(at.1 - village.1) > AROUND {
                continue;
            }
            let place = |away: f32| (at.0 + out.0 * away, at.1 + out.1 * away);
            if let Some(kind) = ON_THE_BEACH[number % ON_THE_BEACH.len()] {
                let (away, towards) = match kind {
                    // Its front points to the land.
                    Clutter::Boat | Clutter::BlueBoat => (BOAT, (-out.0, -out.1)),
                    Clutter::OldBoat => (DRY, along),
                    _ => (DRY + 1.0, (-out.0, -out.1)),
                };
                kept.push(lying(kind, place(away), turned(towards, rng.f32() * 0.4 - 0.2)));
            }
            if number % FLOATS == 1 {
                let kind = if rng.bool() { Clutter::Boat } else { Clutter::BlueBoat };
                let away = AFLOAT.0 + (AFLOAT.1 - AFLOAT.0) * rng.f32();
                // At anchor they all turn the same way, into the wind from the sea.
                let towards = turned((-0.8, 0.6), rng.f32() * 0.5 - 0.25);
                kept.push(lying(kind, place(away), towards));
            }
            number += 1;
        }
        left -= length;
    }
    kept
}

fn lying(kind: Clutter, middle: (f32, f32), towards: (f32, f32)) -> Kept {
    let (wide, deep, _) = kind.size();
    Kept { kind, area: Lot::around(middle, (deep / 2.0, wide / 2.0), towards), towards }
}

fn turned((x, z): (f32, f32), angle: f32) -> (f32, f32) {
    let (sin, cos) = angle.sin_cos();
    (x * cos - z * sin, x * sin + z * cos)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{clutter::clutter, water::LEVEL};

    #[test]
    fn boats_lie_on_the_beach_and_float_in_front_of_the_village() {
        let map = Map::first(21);
        let boats: Vec<_> = clutter(&map).into_iter().filter(|it| it.kind.floats()).collect();
        let depth = |it: &Kept| map.waters.depth(it.area.middle().0, it.area.middle().1);
        let afloat = boats.iter().filter(|it| depth(it) > 0.0).count();
        assert!(afloat >= 5 && boats.len() - afloat >= 8, "{afloat} of {}", boats.len());
        for boat in &boats {
            let ((x, z), half) = (boat.area.middle(), boat.kind.size().1 / 2.0);
            let end =
                |side: f32| (x + boat.towards.0 * half * side, z + boat.towards.1 * half * side);
            let (front, back) = (end(1.0), end(-1.0));
            if depth(boat) > 0.0 {
                // No part of it touches the ground.
                let is_deep = |(x, z): (f32, f32)| map.waters.depth(x, z) > 0.4;
                assert!(is_deep(front) && is_deep(back), "aground at {x}, {z}");
            } else {
                let bed = |(x, z): (f32, f32)| map.waters.bed(x, z);
                assert!(bed(front) > bed(back) && bed(back) > LEVEL - 0.4, "at {x}, {z}");
            }
        }
    }
}
