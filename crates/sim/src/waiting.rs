//! Where people wait for a moto-taxi beside the lanes, away from the main street.
//!
//! On the main street, `traffic::waiting_place` says where they wait. Places are in metres, as
//! `(x, z)` on the ground.

use fastrand::Rng;

use crate::{
    clutter::clutter,
    map::{HALF_WIDTH, Lot, Map, Object, STRIP, Street},
    traffic::BESIDE_THE_ROAD,
};

/// A client waits at least and at most this far from the driver, in metres: they never appear in
/// front of him, and he meets them after a short ride.
pub const NEAR_THE_DRIVER: (f32, f32) = (60.0, 150.0);
/// One place for each of these metres of a lane.
const APART: f32 = 8.0;
/// Nobody waits closer than this to a crossing, in metres.
const FREE_CROSSING: f32 = 8.0;
/// The room that a person needs around the middle of their place, in metres.
const ROOM: f32 = 0.5;

/// Every place beside a lane where someone can wait.
#[derive(Debug, Clone, PartialEq)]
pub struct WaitingPlaces {
    main: Vec<Street>,
    beside: Vec<(f32, f32)>,
}

impl WaitingPlaces {
    /// The places of this map, on ground where nothing stands.
    #[must_use]
    pub fn of(map: &Map) -> Self {
        let (main, lanes): (Vec<Street>, Vec<Street>) =
            map.streets.iter().partition(|street| street.main);
        let mut places = Self { main, beside: Vec::new() };
        let crossings = map.crossings();
        let mut taken: Vec<Lot> = map.buildings().into_iter().map(|it| it.area).collect();
        taken.extend(map.vehicles().into_iter().map(|it| it.area));
        taken.extend(map.objects().iter().filter_map(Object::solid));
        taken.extend(clutter(map).into_iter().map(|it| it.area));
        let beside = lanes.iter().flat_map(|lane| {
            // What is too far from this lane to matter would only take time.
            let ground = lane.area(0.0).grown(HALF_WIDTH + BESIDE_THE_ROAD + FREE_CROSSING);
            let near = map.around(lane);
            let taken: Vec<_> = taken.iter().filter(|it| it.overlaps(ground)).collect();
            let crossings: Vec<_> =
                crossings.iter().filter(|at| ground.contains(at.0, at.1)).collect();
            let is_free = |&(x, z): &(f32, f32)| {
                let is_near = |at: &&(f32, f32)| (at.0 - x).hypot(at.1 - z) < FREE_CROSSING;
                let is_on =
                    |street: &Street| !street.main && street.area(street.half_width).contains(x, z);
                map.has_ground(x, z)
                    && map.waters.has_a_stand(x, z, ROOM)
                    && !crossings.iter().any(is_near)
                    && !near.streets.iter().any(is_on)
                    && taken.iter().all(|lot| lot.distance(x, z) > ROOM)
            };
            let across = lane.half_width + BESIDE_THE_ROAD;
            let steps = 1..(lane.length() / APART) as u16;
            let both = steps.flat_map(|step| {
                [-1.0, 1.0].map(|side| lane.point(f32::from(step) * APART, side * across))
            });
            both.filter(is_free).filter(|&at| places.is_beside_a_lane(at)).collect::<Vec<_>>()
        });
        let beside: Vec<_> = beside.collect();
        places.beside = beside;
        places
    }

    /// Every place beside a lane.
    #[cfg(test)]
    pub(crate) fn beside_the_lanes(&self) -> &[(f32, f32)] {
        &self.beside
    }

    /// Whether `x`, `z` is away from the main street and its sides.
    #[must_use]
    pub fn is_beside_a_lane(&self, (x, z): (f32, f32)) -> bool {
        !self.main.iter().any(|street| street.area(STRIP).contains(x, z))
    }

    /// Where the next client waits while the driver is at `driver`. `None` when he is on the main
    /// street, or when no lane is near. `turn` counts the people who waited before.
    #[must_use]
    pub fn near(&self, driver: (f32, f32), seed: u64, turn: u32) -> Option<(f32, f32)> {
        if !self.is_beside_a_lane(driver) {
            return None;
        }
        let (least, most) = NEAR_THE_DRIVER;
        let away = |at: &(f32, f32)| (at.0 - driver.0).hypot(at.1 - driver.1);
        let near: Vec<_> =
            self.beside.iter().filter(|at| (least..most).contains(&away(at))).collect();
        let mut rng = Rng::with_seed(seed ^ u64::from(turn).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        rng.choice(near).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{map::HALF_PATH, region::Region};

    #[test]
    fn someone_waits_near_every_lane() {
        let map = Map::first(21);
        let places = WaitingPlaces::of(&map);
        let lanes = map.streets.iter().filter(|street| !street.main);
        for lane in lanes {
            let driver = lane.point(lane.length() / 2.0, 0.0);
            if !places.is_beside_a_lane(driver) {
                continue;
            }
            for turn in 0..20 {
                let (x, z) = places.near(driver, 3, turn).unwrap();
                let away = (x - driver.0).hypot(z - driver.1);
                assert!((60.0..150.0).contains(&away), "{away} m from the driver at {driver:?}");
            }
        }
    }

    #[test]
    fn in_the_village_people_wait_right_beside_the_path() {
        let map = Map::of(Region::ForestVillage, 21);
        let places = WaitingPlaces::of(&map);
        for path in map.streets.iter().step_by(7) {
            let driver = path.point(path.length() / 2.0, 0.0);
            let (x, z) = places.near(driver, 3, 0).unwrap();
            let away = |it: &Street| {
                let place = it.locate(x, z);
                place.across.abs().max(place.beyond)
            };
            let nearest = map.streets.iter().map(away).fold(f32::MAX, f32::min);
            assert!((HALF_PATH..2.0).contains(&nearest), "{nearest} m from a path");
        }
    }

    #[test]
    fn nobody_waits_in_a_house_or_on_a_road() {
        let map = Map::first(21);
        let places = WaitingPlaces::of(&map);
        assert!(places.beside.len() > 200, "only {} places", places.beside.len());
        let buildings = map.buildings();
        for &(x, z) in &places.beside {
            assert!(!buildings.iter().any(|it| it.area.contains(x, z)), "in a house at {x}, {z}");
            let on_it = |it: &&Street| it.area(HALF_WIDTH).contains(x, z);
            assert!(!map.streets.iter().any(|it| on_it(&it)), "on a road at {x}, {z}");
        }
    }

    #[test]
    fn beside_the_main_street_the_lanes_offer_nobody() {
        let places = WaitingPlaces::of(&Map::first(21));
        assert_eq!(places.near((2.0, -40.0), 3, 0), None);
    }

    #[test]
    fn clients_wait_in_many_places() {
        let places = WaitingPlaces::of(&Map::first(21));
        let mut seen: Vec<_> =
            (0..20).filter_map(|turn| places.near((-306.0, -10.0), 3, turn)).collect();
        seen.sort_by(|one, other| one.0.total_cmp(&other.0));
        seen.dedup();
        assert!(seen.len() > 10, "only {} places", seen.len());
    }
}
