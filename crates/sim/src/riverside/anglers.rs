//! Where people fish along the deep rivers of a map. They know the fish that speaks.

use super::OFF_A_BRIDGE;
use crate::{
    map::{Building, Map, Object},
    water::River,
};

/// Someone who fishes at a river.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Angler {
    /// Where they stand.
    pub at: (f32, f32),
    /// Which way they look, with the length 1: at the water.
    pub towards: (f32, f32),
}

/// About how far one of them is from the next along the same river.
const APART: f32 = 340.0;
/// They look for a place this far down the river when the last one was no good.
const NEXT_TRY: f32 = 7.0;
/// The room that one needs, and how far they keep from the middle of a street.
const ROOM: f32 = 1.2;
const OFF_THE_ROAD: f32 = 5.0;
/// How far they keep from a tree, a bush or a pole: the rod is long.
const OFF_A_TREE: f32 = 4.0;
/// How far from the top of the bank they stand.
const FROM_THE_TOP: f32 = 0.3;
/// The bank ends where the ground is less than this below the land around.
const LEVEL_GROUND: f32 = -0.02;

/// Everyone who fishes on this map. The same map always has the same ones.
#[must_use]
pub fn anglers(map: &Map) -> Vec<Angler> {
    let mut all = Vec::<Angler>::new();
    let (buildings, objects) = (map.buildings(), map.objects());
    let bank = Bank { map, buildings: &buildings, objects: &objects };
    for river in map.waters.rivers.iter().filter(|river| !river.is_shallow()) {
        let mut along = APART / 2.0;
        while along < river.length() {
            let is_apart =
                |it: &Angler| all.iter().all(|other| away(other.at, it.at) > APART / 2.0);
            let sides = if all.len().is_multiple_of(2) { [1.0, -1.0] } else { [-1.0, 1.0] };
            let mut spots = sides.into_iter().filter_map(|side| bank.spot(river, along, side));
            let spot = spots.find(is_apart);
            along += if spot.is_some() { APART } else { NEXT_TRY };
            all.extend(spot);
        }
    }
    all
}

fn away(one: (f32, f32), other: (f32, f32)) -> f32 {
    (one.0 - other.0).hypot(one.1 - other.1)
}

/// What stands near the rivers.
struct Bank<'a> {
    map: &'a Map,
    buildings: &'a [Building],
    objects: &'a [Object],
}

impl Bank<'_> {
    /// The free place at the top of the bank on this side, 1 or -1, so many metres down the river.
    fn spot(&self, river: &River, along: f32, side: f32) -> Option<Angler> {
        let (middle, edge) = (river.place(along, 0.0)?, river.place(along, side)?);
        let long = away(middle, edge).max(f32::MIN_POSITIVE);
        let out = ((edge.0 - middle.0) / long, (edge.1 - middle.1) / long);
        let on = |far: f32| (edge.0 + out.0 * far, edge.1 + out.1 * far);
        let top = (0..80u8)
            .map(|step| f32::from(step) * 0.1)
            .find(|far| self.map.waters.bed(on(*far).0, on(*far).1) > LEVEL_GROUND)?;
        let at = on(top + FROM_THE_TOP);
        self.is_free(at).then_some(Angler { at, towards: (-out.0, -out.1) })
    }

    fn is_free(&self, (x, z): (f32, f32)) -> bool {
        let Self { map, buildings, objects } = self;
        map.has_ground(x, z)
            && map.waters.depth(x, z) == 0.0
            && map.waters.bridges.iter().all(|it| it.area().distance(x, z) > OFF_A_BRIDGE)
            && map.streets.iter().all(|street| away(street.nearest(x, z), (x, z)) > OFF_THE_ROAD)
            && buildings.iter().all(|it| it.area.distance(x, z) > ROOM)
            && objects.iter().all(|it| away(it.at, (x, z)) > OFF_A_TREE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_people_fish_at_the_deep_rivers_and_stand_on_dry_ground() {
        let map = Map::first(21);
        let all = anglers(&map);
        assert!((3..=20).contains(&all.len()), "{}", all.len());
        for Angler { at: (x, z), towards } in all {
            assert_eq!(map.waters.depth(x, z), 0.0);
            // A cast of a few metres reaches the water.
            let reaches = (1..12u8)
                .map(f32::from)
                .any(|far| map.waters.depth(x + towards.0 * far, z + towards.1 * far) > 0.0);
            assert!(reaches, "{x}, {z} looks at no water");
        }
    }
}
