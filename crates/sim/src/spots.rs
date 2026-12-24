//! Where a police check can stand on the map.
//!
//! Any street has places for one, and a good road only has a higher chance: see
//! [`chance_on`](crate::checkpoint::chance_on). A driver always gets a warning in time to take
//! another way. The other way is a detour over worse roads, and that is its price.

use std::collections::BTreeSet;

use crate::{
    checkpoint::{WARNED, WATCHED},
    map::{Area, HALF_WIDTH, Life, Map, Object, Street},
    riding::TOP_SPEED,
};

/// From the middle of the road to the end of what stands beside a check, in metres. The houses of
/// a small street start just after that.
pub const ROOM: f32 = 7.8;
/// How far a check reaches along the road before its line and after it, in metres.
pub const LENGTH: (f32, f32) = (7.0, 4.5);
/// Where the colleague who warns the driver stands, from the middle of the road, in metres.
pub const COLLEAGUE_BESIDE: f32 = 4.5;
/// Free ground around the colleague, on each side, in metres.
const COLLEAGUE_ROOM: (f32, f32) = (0.5, 1.2);

/// A check appears at least this far from the driver, and at most this far, in metres.
pub const APPEARS: (f32, f32) = (130.0, 190.0);
/// The driver sees the warning at least this long before the last crossing, in seconds.
const TO_CHOOSE: f32 = 3.0;
/// The last crossing before a check is at least this far from the line, and at most this far, in
/// metres. Nearer, the officers would watch the drivers who only cross the street. Further, the
/// warning would come after the crossing.
const LAST_TURN: (f32, f32) =
    (WATCHED + HALF_WIDTH + 6.0, WARNED + SEEN_FROM - TO_CHOOSE * TOP_SPEED);
/// How close to the colleague the driver has to be to see the warning, in metres.
pub const SEEN_FROM: f32 = 90.0;
/// After the line, no crossing is closer than this, in metres.
const NEXT_TURN: f32 = 12.0;
/// From one place that is tried to the next, in metres.
const STEP: f32 = 2.0;

/// A place where a check can stand, for the drivers who come from one direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// The middle of its line.
    pub at: (f32, f32),
    /// Where the driver comes from, seen from the line: a direction of length 1.
    pub from: (f32, f32),
    /// The side of the officer, for a driver who looks at the line from there: 1 is right and -1
    /// is left.
    pub side: f32,
    /// The quality of the road there.
    pub road: f32,
}

impl Spot {
    /// How far before the line `x`, `z` is, and how far from the middle of the road, towards the
    /// officer.
    #[must_use]
    pub fn seen_from(&self, x: f32, z: f32) -> (f32, f32) {
        let (x, z) = (x - self.at.0, z - self.at.1);
        let (right, back) = self.from;
        (x * right + z * back, (x * back - z * right) * self.side)
    }

    /// Whether a check can appear here for a driver at `x`, `z`, who rides this way: on the same
    /// street, towards it, and still far away.
    #[must_use]
    pub fn is_ahead_of(&self, (x, z): (f32, f32), way: (f32, f32)) -> bool {
        let (before, aside) = self.seen_from(x, z);
        let towards = -(way.0 * self.from.0 + way.1 * self.from.1);
        (APPEARS.0..=APPEARS.1).contains(&before)
            && aside.abs() <= HALF_WIDTH + 4.0
            && towards > 0.5
    }

    /// The ground this far before the line and this far towards the officer.
    fn ground(&self, before: (f32, f32), aside: (f32, f32)) -> Area {
        let (right, back) = self.from;
        let corner = |before: f32, aside: f32| {
            let across = aside * self.side;
            (self.at.0 + before * right + across * back, self.at.1 + before * back - across * right)
        };
        let (one, other) = (corner(before.0, aside.0), corner(before.1, aside.1));
        Area {
            low: (one.0.min(other.0), one.1.min(other.1)),
            high: (one.0.max(other.0), one.1.max(other.1)),
        }
    }
}

/// Every place of the map where a check can stand.
#[must_use]
pub fn spots(map: &Map) -> Vec<Spot> {
    let mut solid: Vec<Area> = map.buildings().into_iter().map(|it| it.area).collect();
    solid.extend(map.objects().iter().filter_map(Object::solid));
    solid.extend(map.lamps().iter().map(|lamp| Area::around(lamp.at, (0.1, 0.1))));
    let ways = Ways::of(map);
    let mut spots = Vec::new();
    for street in &map.streets {
        let area = street.area(0.0);
        let steps = (street.length() / STEP) as u16;
        for step in 0..=steps {
            let along = f32::from(step) * STEP;
            let (at, froms) = if street.is_across() {
                ((area.low.0 + along, area.low.1), [(1.0, 0.0), (-1.0, 0.0)])
            } else {
                ((area.low.0, area.low.1 + along), [(0.0, 1.0), (0.0, -1.0)])
            };
            let road = map.quality(at.0, at.1);
            for from in froms {
                if !ways.leave_a_choice(street, at, from) {
                    continue;
                }
                let sides = [1.0, -1.0].map(|side| Spot { at, from, side, road });
                spots.extend(sides.into_iter().filter(|spot| has_room(spot, &solid)));
            }
        }
    }
    spots
}

/// Whether nothing stands on the road, beside the officer, or where the colleague waits.
fn has_room(spot: &Spot, solid: &[Area]) -> bool {
    let (wide, long) = COLLEAGUE_ROOM;
    let needed = [
        spot.ground((-LENGTH.1, LENGTH.0), (-HALF_WIDTH, ROOM)),
        spot.ground(
            (WARNED - long, WARNED + long),
            (-COLLEAGUE_BESIDE - wide, -COLLEAGUE_BESIDE + wide),
        ),
    ];
    solid.iter().all(|it| needed.iter().all(|area| !it.overlaps(area)))
}

/// The crossings of the map, and the ways between them.
struct Ways<'a> {
    map: &'a Map,
    crossings: Vec<(f32, f32)>,
}

impl<'a> Ways<'a> {
    fn of(map: &'a Map) -> Self {
        Self { map, crossings: map.crossings() }
    }

    /// Whether a driver who comes from this direction can still avoid a check at `at`.
    fn leave_a_choice(&self, street: &Street, at: (f32, f32), from: (f32, f32)) -> bool {
        let before = |place: (f32, f32)| (place.0 - at.0) * from.0 + (place.1 - at.1) * from.1;
        // A check needs a driver who comes from far enough on the same street.
        if before(street.from).max(before(street.to)) < APPEARS.0 {
            return false;
        }
        let on_it = |place: &&(f32, f32)| {
            let there = street.locate(place.0, place.1);
            there.across == 0.0 && there.beyond == 0.0
        };
        let crossings = || self.crossings.iter().filter(on_it).map(|&place| (before(place), place));
        let too_close = |away: f32| (-NEXT_TURN..LAST_TURN.0).contains(&away);
        let on_the_colleague = |away: f32| (away - WARNED).abs() < HALF_WIDTH * 2.0;
        if crossings().any(|(away, _)| too_close(away) || on_the_colleague(away)) {
            return false;
        }
        // The open land beside such a road is wide enough to ride around the check.
        if street.life == Life::OpenRoad {
            return true;
        }
        let nearest = |one: &(f32, _), other: &(f32, _)| one.0.abs().total_cmp(&other.0.abs());
        let last = crossings().filter(|it| it.0 > 0.0).min_by(nearest);
        let next = crossings().filter(|it| it.0 < 0.0).min_by(nearest);
        let (Some((away, last)), Some((_, next))) = (last, next) else { return false };
        away <= LAST_TURN.1 && self.lead_around(last, next)
    }

    /// Whether another way than the straight one leads from this crossing to its neighbour.
    fn lead_around(&self, last: (f32, f32), next: (f32, f32)) -> bool {
        let key = |(x, z): (f32, f32)| (x.to_bits(), z.to_bits());
        let mut seen = BTreeSet::from([key(last)]);
        let mut to_visit = vec![last];
        while let Some(here) = to_visit.pop() {
            for there in self.map.next_stops(here) {
                if here == last && there == next {
                    continue;
                }
                if there == next {
                    return true;
                }
                if seen.insert(key(there)) {
                    to_visit.push(there);
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{checkpoint::OUT_OF_THE_WAY, map::STRIP, tariffs::Tariffs};

    const SEED: u32 = 21;

    /// How fast a careful driver rides on a road of this quality, in metres per second.
    fn careful_speed(road: f32) -> f32 {
        5.0 + 7.0 * road
    }

    fn count(spots: &[Spot], street: &Street) -> usize {
        let is_on = |spot: &&Spot| {
            let place = street.locate(spot.at.0, spot.at.1);
            place.across == 0.0 && place.beyond == 0.0 && street.is_across() == (spot.from.0 != 0.0)
        };
        spots.iter().filter(is_on).count()
    }

    #[test]
    fn every_good_road_has_places_for_a_check_in_both_directions() {
        let map = Map::first(SEED);
        let spots = spots(&map);
        for street in map.streets.iter().filter(|street| street.quality > 0.5) {
            for sign in [-1.0, 1.0] {
                let one_way: Vec<_> = spots
                    .iter()
                    .copied()
                    .filter(|spot| (spot.from.0 + spot.from.1) * sign > 0.0)
                    .collect();
                assert!(count(&one_way, street) > 10, "{street:?} from {sign}");
            }
        }
    }

    #[test]
    fn the_old_main_street_still_has_places() {
        let map = Map::first(SEED);
        assert!(count(&spots(&map), &map.streets[0]) > 50);
    }

    #[test]
    fn the_officers_never_watch_a_crossing() {
        let map = Map::first(SEED);
        for spot in spots(&map) {
            for (x, z) in map.crossings() {
                let (before, aside) = spot.seen_from(x, z);
                let is_watched = (0.0..=WATCHED).contains(&before) && aside.abs() < HALF_WIDTH;
                assert!(!is_watched, "{spot:?} watches {x}, {z}");
            }
        }
    }

    /// Beside a road through open land, the ground goes on further than the officers look.
    #[test]
    fn the_open_land_is_wide_enough_to_ride_around_a_check() {
        const { assert!(STRIP > OUT_OF_THE_WAY + 5.0 && LAST_TURN.0 < LAST_TURN.1) };
    }

    #[test]
    fn a_check_only_appears_far_ahead_on_the_same_street() {
        let spot = Spot { at: (0.0, -200.0), from: (0.0, 1.0), side: 1.0, road: 0.5 };
        assert!(spot.is_ahead_of((1.0, -50.0), (0.0, -1.0)));
        assert!(!spot.is_ahead_of((1.0, -100.0), (0.0, -1.0)), "in sight");
        assert!(!spot.is_ahead_of((1.0, -50.0), (0.0, 1.0)), "behind the driver");
        assert!(!spot.is_ahead_of((120.0, -50.0), (0.0, -1.0)), "in another street");
    }

    #[test]
    fn the_side_of_the_officer_is_seen_from_the_driver() {
        for from in [(0.0, 1.0), (0.0, -1.0), (1.0, 0.0), (-1.0, 0.0)] {
            let spot = Spot { at: (3.0, 4.0), from, side: 1.0, road: 0.5 };
            // The right hand of someone who looks at the line.
            let right = (from.1, -from.0);
            let at = (3.0 + 30.0 * from.0 + 5.0 * right.0, 4.0 + 30.0 * from.1 + 5.0 * right.1);
            assert_eq!(spot.seen_from(at.0, at.1), (30.0, 5.0));
        }
    }

    /// The seconds that the best way around adds, for a check between two crossings.
    fn detour(map: &Map, last: (f32, f32), next: (f32, f32)) -> f32 {
        let stops = map.stops();
        let ride = |one: (f32, f32), other: (f32, f32)| {
            let middle = ((one.0 + other.0) / 2.0, (one.1 + other.1) / 2.0);
            let length = (one.0 - other.0).hypot(one.1 - other.1);
            length / careful_speed(map.quality(middle.0, middle.1))
        };
        let mut best = vec![f32::MAX; stops.len()];
        best[stops.iter().position(|stop| *stop == last).unwrap()] = 0.0;
        for _ in 0..stops.len() {
            for at in 0..stops.len() {
                for there in map.next_stops(stops[at]) {
                    let to = stops.iter().position(|stop| *stop == there).unwrap();
                    if stops[at] != last || there != next {
                        best[to] = best[to].min(best[at] + ride(stops[at], there));
                    }
                }
            }
        }
        best[stops.iter().position(|stop| *stop == next).unwrap()] - ride(last, next)
    }

    /// `data/tariffs.toml` says how long a detour is for the simulated days. The map decides it.
    #[test]
    fn the_way_around_takes_about_as_long_as_the_simulated_days_say() {
        let map = Map::first(SEED);
        let mut detours = Vec::new();
        for spot in spots(&map) {
            let before = |place: &(f32, f32)| {
                let (before, aside) = spot.seen_from(place.0, place.1);
                (aside == 0.0).then_some((before, *place))
            };
            let places = || map.crossings().into_iter().filter_map(|place| before(&place));
            let nearest = |one: &(f32, _), other: &(f32, _)| one.0.abs().total_cmp(&other.0.abs());
            let last = places().filter(|it| it.0 > 0.0).min_by(nearest);
            let next = places().filter(|it| it.0 < 0.0).min_by(nearest);
            if let (Some((_, last)), Some((_, next))) = (last, next) {
                detours.push(detour(&map, last, next));
            }
        }
        assert!(detours.iter().all(|it| *it > 10.0), "a way around that costs nothing");
        let average = detours.iter().sum::<f32>() / detours.len() as f32;
        let told = Tariffs::shipped().unwrap().time.detour as f32;
        assert!((average - told).abs() < 8.0, "{average} s on the map, {told} s in the tariffs");
    }
}
