//! The places of a map as a thief sees them: where a lamp shines, who works there, and where other
//! moto-taxi drivers wait for clients.
//!
//! Places are in metres, as `(x, z)` on the ground.

use super::{Company, Spot};
use crate::{
    map::{AROUND_A_STOP, Area, Building, BuildingKind, HALF_WIDTH, Lot, Map, Street},
    night::Bed,
    region::Region,
    shortcut::Shortcut,
};

/// Someone who works this near sees the bike.
const SEES: f32 = 9.0;
/// Colleagues look after a bike this near.
const LOOK_AFTER: f32 = 11.0;
/// The lamps of a lit crossroads reach this far.
const LAMPS_REACH: f32 = 26.0;
/// No stand is this near to a counter: free help costs a walk.
const FAR_FROM_A_COUNTER: f32 = 50.0;
/// Half the size of a stand, along its road and across it.
const HALF_STAND: (f32, f32) = (2.0, 1.4);
/// From the middle of the road to a stand, the nearest first.
const ASIDE: [f32; 4] = [6.0, 7.0, 8.0, 9.0];
/// From the crossroads to a stand, at least and at most.
const ALONG: (u8, u8) = (9, 24);

/// The driver parks this near to the house where he sleeps.
const AT_HOME: f32 = 7.0;
/// He does not live next to where he starts a new game.
const LIVES_AWAY: f32 = 90.0;

/// From one house that rents a room for a single night to the next, and from his home, at least. The
/// others only rent by the month.
const ROOMS_APART: f32 = 300.0;

/// Where other moto-taxi drivers wait for clients. They look after a colleague's bike for free.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stand {
    /// The ground it takes. Its first side follows the road.
    pub area: Lot,
    /// Which way the bikes look: towards the road. Its length is 1.
    pub towards: (f32, f32),
}

/// What a thief knows about a map.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Places {
    stands: Vec<Stand>,
    open_by_day: Vec<Lot>,
    open_at_night: Vec<Lot>,
    always_open: Vec<Lot>,
    home: Option<Lot>,
    /// The rows of rooms that rent one for a night.
    rooms: Vec<Lot>,
}

impl Places {
    /// The places of this map.
    #[must_use]
    pub fn of(map: &Map) -> Self {
        let buildings = map.buildings();
        let open = |kinds: &[BuildingKind]| -> Vec<Lot> {
            let wanted = buildings.iter().filter(|it| kinds.contains(&it.kind));
            wanted.map(|it| it.area).collect()
        };
        // The driver has one room, and the other towns are far from it.
        let home = home(&buildings).filter(|_| map.region == Region::LargeTown);
        let rooms = rooms(&open(&[BuildingKind::Rooms]), home);
        Self {
            stands: stands(map),
            open_by_day: open(&[
                BuildingKind::Shop,
                BuildingKind::Callbox,
                BuildingKind::Stall,
                BuildingKind::Tailor,
                BuildingKind::Embroiderer,
                BuildingKind::Butcher,
            ]),
            open_at_night: open(&[BuildingKind::Bar, BuildingKind::SoyaGrill]),
            always_open: map
                .kiosk
                .into_iter()
                .chain(map.repair_shops())
                .map(|it| Area::around(it, (0.0, 0.0)).into())
                .collect(),
            home,
            rooms,
        }
    }

    /// The house where the driver rents a room.
    #[must_use]
    pub fn home(&self) -> Option<Lot> {
        self.home
    }

    /// The houses where a room is for rent for one night.
    #[must_use]
    pub fn rooms(&self) -> &[Lot] {
        &self.rooms
    }

    /// Whether a room is for rent at this place.
    #[must_use]
    pub fn has_a_room(&self, at: (f32, f32)) -> bool {
        self.rooms.iter().any(|it| it.distance(at.0, at.1) < AT_HOME)
    }

    /// Where the bike sleeps at this place of `map`, for a driver who pays nothing.
    #[must_use]
    pub fn bed(&self, map: &Map, at: (f32, f32)) -> Bed {
        if self.home.is_some_and(|home| home.distance(at.0, at.1) < AT_HOME) {
            Bed::Home
        } else {
            Bed::Street(self.spot(map, at, false))
        }
    }

    /// Where colleagues wait.
    #[must_use]
    pub fn stands(&self) -> &[Stand] {
        &self.stands
    }

    /// What a thief finds at this place of `map`. `by_day` says whether the sun shines.
    #[must_use]
    pub fn spot(&self, map: &Map, (x, z): (f32, f32), by_day: bool) -> Spot {
        let open = if by_day { &self.open_by_day } else { &self.open_at_night };
        let mut traders = self.always_open.iter().chain(open);
        let company = if self.stands.iter().any(|it| it.area.distance(x, z) < LOOK_AFTER) {
            Company::Colleagues
        } else if traders.any(|it| it.distance(x, z) < SEES) {
            Company::Trader
        } else {
            Company::Nobody
        };
        Spot { lit: by_day || has_a_lamp(map, x, z), company }
    }
}

/// The nearest row of rooms to rent that is some way from the start.
fn home(buildings: &[Building]) -> Option<Lot> {
    let away = |lot: &Lot| lot.distance(0.0, 0.0);
    let rooms = buildings.iter().filter(|it| it.kind == BuildingKind::Rooms).map(|it| it.area);
    rooms.filter(|it| away(it) > LIVES_AWAY).min_by(|a, b| away(a).total_cmp(&away(b)))
}

/// Some of these houses, far from each other and from `home`.
fn rooms(houses: &[Lot], home: Option<Lot>) -> Vec<Lot> {
    let mut rooms: Vec<Lot> = Vec::new();
    for house in houses {
        let (x, z) = house.middle();
        if home.iter().chain(&rooms).all(|other| other.distance(x, z) >= ROOMS_APART) {
            rooms.push(*house);
        }
    }
    rooms
}

fn has_a_lamp(map: &Map, x: f32, z: f32) -> bool {
    let is_on = |street: &Street| street.area(2.0 * HALF_WIDTH).contains(x, z);
    map.streets.iter().any(|street| street.has_lamps() && is_on(street))
        || map.lit.iter().any(|lit| (lit.0 - x).hypot(lit.1 - z) < LAMPS_REACH)
}

/// One stand beside each lit crossroads that is not next to a counter.
fn stands(map: &Map) -> Vec<Stand> {
    let taken = taken(map);
    let is_far = |lit: &&(f32, f32)| {
        map.counters().all(|it| (it.0 - lit.0).hypot(it.1 - lit.1) > FAR_FROM_A_COUNTER)
    };
    map.lit.iter().filter(is_far).filter_map(|lit| stand_near(map, *lit, &taken)).collect()
}

/// The ground that something else takes.
fn taken(map: &Map) -> Vec<Lot> {
    let around = |at, half| Lot::around(at, (half, half), (1.0, 0.0));
    let buildings = map.buildings().into_iter().map(|it| it.area);
    let vehicles = map.vehicles().into_iter().map(|it| it.area);
    let objects = map.objects().into_iter().map(|it| around(it.at, it.kind.room()));
    let lamps = map.lamps().into_iter().map(|it| around(it.at, 0.5));
    let ways = map.shortcuts.iter().map(Shortcut::free);
    let stops = map.counters().map(|it| Lot::from(Area::around(it, AROUND_A_STOP)));
    buildings.chain(vehicles).chain(objects).chain(lamps).chain(ways).chain(stops).collect()
}

fn stand_near(map: &Map, (x, z): (f32, f32), taken: &[Lot]) -> Option<Stand> {
    let roads: Vec<_> = map.streets.iter().filter(|street| street.passes((x, z))).collect();
    let is_free = |stand: &Stand| {
        let (x, z) = stand.area.middle();
        let is_on_a_road = |street: &Street| street.area(HALF_WIDTH).overlaps(stand.area);
        map.has_ground(x, z)
            && !map.streets.iter().any(is_on_a_road)
            && !taken.iter().any(|it| it.overlaps(stand.area))
    };
    (ALONG.0..=ALONG.1)
        .flat_map(|along| ASIDE.map(|aside| (f32::from(along), aside)))
        .flat_map(|(along, aside)| {
            [(along, aside), (along, -aside), (-along, aside), (-along, -aside)]
        })
        .flat_map(|place| roads.iter().map(move |road| (*road, place)))
        .filter_map(|(road, (along, across))| {
            let from = road.locate(x, z).along + along;
            (0.0..=road.length()).contains(&from).then(|| {
                let ahead = road.ahead();
                let side = across.signum();
                Stand {
                    area: Lot::around(road.point(from, across), HALF_STAND, ahead),
                    towards: (ahead.1 * side, -ahead.0 * side),
                }
            })
        })
        .find(is_free)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{KIOSK, WORKSHOP};

    #[test]
    fn colleagues_wait_beside_the_road_at_lit_crossroads_away_from_the_counters() {
        let map = Map::first(21);
        let places = Places::of(&map);
        assert_eq!(places.stands().len(), 6);
        for stand in places.stands() {
            let (x, z) = stand.area.middle();
            let night = places.spot(&map, (x, z), false);
            assert_eq!(night, Spot { lit: true, company: Company::Colleagues });
            // The bikes look at a road.
            let front = (x + stand.towards.0 * 9.0, z + stand.towards.1 * 9.0);
            let is_near =
                |street: &Street| street.area(HALF_WIDTH + 1.0).contains(front.0, front.1);
            assert!(map.streets.iter().any(is_near), "{stand:?} looks away from the road");
        }
    }

    #[test]
    fn the_driver_lives_beside_a_road_some_way_from_the_start() {
        for seed in 0..20 {
            let map = Map::first(seed);
            let places = Places::of(&map);
            let home = places.home().expect("someone rents rooms in each town");
            let (x, z) = home.middle();
            let road = map
                .streets
                .iter()
                .map(|street| street.nearest(x, z))
                .min_by(|a, b| home.distance(a.0, a.1).total_cmp(&home.distance(b.0, b.1)))
                .expect("there are roads");
            assert!(home.distance(road.0, road.1) < 25.0, "a long way from the road");
            assert_ne!(places.bed(&map, (0.0, 0.0)), Bed::Home);
            assert_eq!(places.bed(&map, (x, z)), Bed::Home);
        }
    }

    #[test]
    fn rooms_are_for_rent_in_several_places_and_never_at_home() {
        let map = Map::first(21);
        let places = Places::of(&map);
        let count = places.rooms().len();
        assert!((5..=30).contains(&count), "{count} houses rent rooms");
        for room in places.rooms() {
            let (x, z) = room.middle();
            assert!(places.has_a_room((x, z)));
            let near = places.rooms().iter().filter(|it| it.distance(x, z) < ROOMS_APART);
            assert_eq!(near.count(), 1, "only itself");
        }
        let home = places.home().expect("he lives somewhere").middle();
        assert!(places.rooms().iter().all(|it| it.middle() != home));
        assert!(!places.has_a_room((0.0, 0.0)));
    }

    #[test]
    fn traders_see_a_bike_at_the_counters_day_and_night() {
        let map = Map::first(21);
        let places = Places::of(&map);
        for (x, z) in [KIOSK, WORKSHOP] {
            for by_day in [true, false] {
                assert_eq!(places.spot(&map, (x, z + 5.0), by_day).company, Company::Trader);
            }
        }
    }

    #[test]
    fn some_places_are_dark_and_empty_at_night_and_none_is_dark_by_day() {
        let map = Map::first(21);
        let places = Places::of(&map);
        let beside = |street: &Street| street.point(street.length() / 2.0, 5.0);
        let spots = |by_day| map.streets.iter().map(move |it| (beside(it), by_day));
        let dangerous = spots(false)
            .filter(|(at, by_day)| {
                places.spot(&map, *at, *by_day) == Spot { lit: false, company: Company::Nobody }
            })
            .count();
        assert!(dangerous > 0);
        assert!(spots(true).all(|(at, by_day)| places.spot(&map, at, by_day).lit));
    }

    #[test]
    fn the_driver_has_a_room_in_the_large_town_only() {
        let has_a_home = |region| Places::of(&Map::of(region, 21)).home().is_some();
        let homes: Vec<_> = Region::ALL.into_iter().filter(|&it| has_a_home(it)).collect();
        assert_eq!(homes, [Region::LargeTown]);
    }

    /// He may stop for the night in the other towns too, though nobody waits for him there.
    #[test]
    fn a_room_is_for_rent_wherever_someone_rents_rooms() {
        for region in Region::ALL {
            let map = Map::of(region, 21);
            let rents = map.buildings().iter().any(|it| it.kind == BuildingKind::Rooms);
            let rooms = Places::of(&map).rooms().len();
            println!("{region:?}: {rooms}");
            assert_eq!(rooms > 0, rents, "{region:?}");
        }
    }
}
