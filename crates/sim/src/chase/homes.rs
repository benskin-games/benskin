//! Where the animals live.

use fastrand::Rng;

use super::{
    Beast, Nature,
    nature::{Natures, bring_to_their_owners},
    plane::{Place, distance, length, minus, plus, right_of, side, times},
};
use crate::{
    crossing::{self, taken},
    map::{Area, HALF_WIDTH, Life, Lot, Lots, Map, Object, Street},
};

/// Between two animals along a street, about.
const SPACING: f32 = 110.0;
/// From the edge of the road to the place where an animal rests.
const BESIDE_THE_ROAD: f32 = 1.6;
/// Between two dogs who live together.
const PAIR: f32 = 1.8;
/// Half the free ground around an animal at rest.
const ROOM: f32 = 1.4;
/// No animal lives this close to where the player starts.
const CLEAR: f32 = 45.0;
/// From the place where people cross to the hen beside them.
const NEXT_TO: f32 = 4.0;
/// The natures have their own chance, so that they never move a home.
const NATURES: u64 = 0x_7a3e;
/// How many places are tried for one animal.
const TRIES: u8 = 12;

/// Where an animal lives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Home {
    /// Which animal.
    pub beast: Beast,
    /// Its place beside the road.
    pub at: Place,
    /// Where it looks: towards the road.
    pub towards: Place,
    /// How it takes people.
    pub nature: Nature,
}

/// Where the animals of a map live: beside the road, where nothing else is. `parties` are those who
/// cross the main street, and the place along it where they do. A hen lives beside every other party
/// with people. An animal that belongs to someone lives beside a seller. No animal lives on the open
/// road, where the police check.
#[must_use]
pub fn homes(map: &Map, seed: u64, parties: &[(crossing::Kind, f32)]) -> Vec<Home> {
    let mut rng = Rng::with_seed(seed);
    let mut taken: Lots = taken(map).into_iter().collect();
    taken.extend(map.quiet_ground());
    taken.extend(parties.iter().map(|&(kind, along)| Lot::from(kind.ground(along))));
    let is_free = |at: Place| {
        let ground = Area::around(at, (ROOM, ROOM));
        length(at) > CLEAR
            && map.has_ground(at.0, at.1)
            && !is_on_a_road(map, at)
            && !taken.overlap(ground)
    };
    let mut natures = Natures::new(seed ^ NATURES);
    let mut homes: Vec<Home> = Vec::new();
    for &(_, along) in parties.iter().filter(|(kind, _)| kind.has_people()).step_by(2) {
        let sides = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)];
        let mut places = sides
            .map(|(x, z)| (x * (HALF_WIDTH + BESIDE_THE_ROAD), along + z * NEXT_TO))
            .into_iter();
        if let Some(at) = places.find(|&at| is_free(at)) {
            let nature = natures.next(Beast::Hen);
            homes.push(Home { beast: Beast::Hen, at, towards: (-side(at.0), 0.0), nature });
        }
    }
    let mut kinds = [Beast::Dog, Beast::Goat, Beast::Dog, Beast::Hen].into_iter().cycle();
    let is_lived_in = |it: &&Street| !matches!(it.life, Life::OpenRoad | Life::Forest);
    for street in map.streets.iter().filter(is_lived_in) {
        for (number, middle) in street.each(SPACING) {
            let Some(beast) = kinds.next() else { break };
            let with_a_friend = beast == Beast::Dog && number % 2 == 0;
            let place = (0..TRIES).find_map(|_| {
                let side = if rng.bool() { 1.0 } else { -1.0 };
                let along = middle + (rng.f32() - 0.5) * SPACING;
                let along = along.clamp(0.0, street.length());
                let at = street.place(side, along, HALF_WIDTH + BESIDE_THE_ROAD);
                let is_alone = |home: &Home| distance(home.at, at) > SPACING / 4.0;
                let towards = street.towards(side);
                let aside = times(right_of(towards), PAIR / 2.0);
                // Two dogs lie side by side along the road.
                let both =
                    if with_a_friend { vec![plus(at, aside), minus(at, aside)] } else { vec![at] };
                let is_free = both.iter().all(|&at| is_free(at));
                (is_free && homes.iter().all(is_alone)).then_some((both, towards))
            });
            let Some((both, towards)) = place else { continue };
            let nature = natures.next(beast);
            homes.extend(both.into_iter().map(|at| Home { beast, at, towards, nature }));
        }
    }
    bring_to_their_owners(&mut homes, map, &taken);
    homes
}

/// Beside one street, a place can still be on the road of the next.
pub(crate) fn is_on_a_road(map: &Map, (x, z): Place) -> bool {
    map.streets.iter().any(|street| {
        let place = street.locate(x, z);
        place.beyond < HALF_WIDTH && place.across.abs() < HALF_WIDTH
    })
}

/// What stops an animal that runs: houses, vehicles, trunks and goods.
#[must_use]
pub fn walls(map: &Map) -> Lots {
    let buildings = map.buildings().into_iter().map(|building| building.area);
    let vehicles = map.vehicles().into_iter().map(|vehicle| vehicle.area);
    buildings.chain(vehicles).chain(map.objects().iter().filter_map(Object::solid)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Street;

    #[test]
    fn homes_are_beside_the_road_with_every_animal_and_room_for_the_others() {
        let map = Map::first(56);
        let crossings = crossing::places(&map, 118, 12, 290.0, 30.0);
        let homes = homes(&map, 11, &crossings);
        let streets = map.streets.iter().filter(|street| street.life != Life::OpenRoad);
        let hundreds = streets.map(Street::length).sum::<f32>() / 100.0;
        let each = homes.len() as f32 / hundreds;
        assert!((0.2..=1.2).contains(&each), "{each} animals on 100 m");
        for beast in Beast::ALL {
            assert!(homes.iter().any(|home| home.beast == beast), "no {beast:?}");
        }
        let beside_people = |home: &&Home| home.beast == Beast::Hen && home.at.0.abs() < 6.0;
        assert!(homes.iter().filter(beside_people).count() >= 2);
        let walls = walls(&map);
        for home in &homes {
            assert!(walls.near(home.at, 0.01).is_empty(), "{home:?}");
            assert!(!is_on_a_road(&map, home.at), "{home:?} is on the road");
        }
    }
}
