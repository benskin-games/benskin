//! The thief rides off, and a colleague takes the driver along behind him.
//!
//! Nothing asks the driver to choose: riding after the thief is the chase. The thief follows the
//! streets and is slower than a good rider. A driver who comes close gets the bike back: the thief
//! drops it and runs. Nobody is hit.
//!
//! Places are in metres, as `(x, z)` on the ground.

use crate::{
    map::{Map, Street},
    riding::TOP_SPEED,
};

/// How fast the thief rides, in metres per second. He does not know the bike.
pub const SPEED: f32 = 0.75 * TOP_SPEED;
/// He needs this long to reach that speed, in seconds.
const STARTS_IN: f32 = 4.0;
/// The driver who comes this close gets the bike back.
const REACH: f32 = 3.5;
/// Further than this, the thief is out of sight.
const LOST_FROM: f32 = 90.0;
/// His way is this long: more than he rides in any chase.
const LONG_ENOUGH: f32 = 300.0;
/// He rides this far from the middle of the road, on his right.
const KEEPS_RIGHT: f32 = 1.4;
/// Chance that a colleague passes when none stands beside the bike.
const PASSES: f32 = 0.5;
/// Chance that the simulated driver catches up with the thief.
const CATCHES: f32 = 0.6;

/// Whether a colleague can take the driver along. `chance` is from 0 to 1.
#[must_use]
pub fn colleague_comes(chance: f32) -> bool {
    chance < PASSES
}

/// Whether a simulated driver catches the thief. In the game, the ride decides.
#[must_use]
pub fn simulated_catch(chance: f32) -> bool {
    chance < CATCHES
}

/// How the chase ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// The driver has his bike back.
    Caught,
    /// The bike is gone.
    Gone,
}

/// The thief on the stolen bike.
#[derive(Debug, Clone, PartialEq)]
pub struct Flight {
    /// Where he goes, one straight line after the other.
    way: Vec<(f32, f32)>,
    /// The corner of `way` that he passed last.
    passed: usize,
    place: (f32, f32),
    ahead: (f32, f32),
    since: f32,
}

impl Flight {
    /// The thief starts at `place` and rides away from the driver along the streets.
    #[must_use]
    pub fn from(map: &Map, place: (f32, f32), driver: (f32, f32)) -> Self {
        let way = way_out(map, place, driver);
        let ahead = way.get(1).map_or((1.0, 0.0), |next| unit(minus(*next, place)));
        Self { way, passed: 0, place, ahead, since: 0.0 }
    }

    /// Where the bike is.
    #[must_use]
    pub fn place(&self) -> (f32, f32) {
        self.place
    }

    /// Where it points, with the length 1.
    #[must_use]
    pub fn ahead(&self) -> (f32, f32) {
        self.ahead
    }

    /// How fast it goes now, in metres per second.
    #[must_use]
    pub fn speed(&self) -> f32 {
        SPEED * (self.since / STARTS_IN).min(1.0)
    }

    /// Rides for a moment. A chase that lasts `longest` seconds is over, wherever the driver is.
    pub fn ride(&mut self, driver: (f32, f32), longest: u32, seconds: f32) -> Option<End> {
        self.since += seconds;
        self.go(self.speed() * seconds);
        let away = length(minus(self.place, driver));
        if away < REACH {
            Some(End::Caught)
        } else if self.since >= longest as f32 || away > LOST_FROM || self.is_at_the_end() {
            Some(End::Gone)
        } else {
            None
        }
    }

    /// Between the houses at the end of a lane, nobody finds him.
    fn is_at_the_end(&self) -> bool {
        self.passed + 1 >= self.way.len()
    }

    fn go(&mut self, mut metres: f32) {
        while let Some(&next) = self.way.get(self.passed + 1) {
            let there = minus(next, self.place);
            let left = length(there);
            if left > metres {
                self.ahead = unit(there);
                self.place.0 += self.ahead.0 * metres;
                self.place.1 += self.ahead.1 * metres;
                return;
            }
            metres -= left;
            self.place = next;
            self.passed += 1;
        }
    }
}

/// From `place` to the nearest road, then from one crossing to the next, away from the driver.
fn way_out(map: &Map, place: (f32, f32), driver: (f32, f32)) -> Vec<(f32, f32)> {
    let far = |street: &&Street| length(minus(street.nearest(place.0, place.1), place));
    let nearest = map.streets.iter().min_by(|one, other| far(one).total_cmp(&far(other)));
    let Some(street) = nearest else { return vec![place] };
    let road = street.nearest(place.0, place.1);
    let along = |at: (f32, f32)| street.locate(at.0, at.1).along;
    let forwards = along(driver) <= along(place);
    let stops = map.stops();
    // How far each stop of this street is, in the two directions.
    let first = |forwards: bool| {
        let sign = if forwards { 1.0 } else { -1.0 };
        let on_it = stops.iter().filter(|stop| street.passes(**stop));
        on_it
            .map(|stop| ((along(*stop) - along(road)) * sign, *stop))
            .filter(|(metres, _)| *metres > 1.0)
            .min_by(|one, other| one.0.total_cmp(&other.0))
    };
    let mut corners = vec![road];
    let (chosen, other) = (first(forwards), first(!forwards));
    if let Some((metres, stop)) = chosen.or(other) {
        // He never turns back to where the driver is.
        let behind = chosen.and(other).map(|it| it.1);
        corners.push(stop);
        ride_on(map, &mut corners, behind, LONG_ENOUGH - metres);
    }
    std::iter::once(place).chain(on_the_right(&corners)).collect()
}

/// Adds crossings until the way has so many metres more. He avoids a way without an exit, unless
/// there is no other. Returns how many metres are missing.
fn ride_on(
    map: &Map,
    corners: &mut Vec<(f32, f32)>,
    behind: Option<(f32, f32)>,
    metres: f32,
) -> f32 {
    let Some(&at) = corners.last().filter(|_| metres > 0.0) else { return 0.0 };
    let (length_now, mut best, mut missing) = (corners.len(), Vec::new(), metres);
    // He tries the straightest way first: a sharp bend would bring him back to the driver.
    let before = length_now.checked_sub(2).map_or(at, |it| corners[it]);
    let ahead = unit(minus(at, before));
    let straight = |stop: &(f32, f32)| {
        let there = unit(minus(*stop, at));
        ahead.0 * there.0 + ahead.1 * there.1
    };
    let mut crossings: Vec<_> = map.next_stops(at).into_iter().collect();
    crossings.sort_by(|one, other| straight(other).total_cmp(&straight(one)));
    for next in crossings {
        if corners.contains(&next) || behind == Some(next) {
            continue;
        }
        corners.push(next);
        let left = ride_on(map, corners, behind, metres - length(minus(next, at)));
        if left <= 0.0 {
            return 0.0;
        }
        let rest = corners.split_off(length_now);
        if left < missing {
            (best, missing) = (rest, left);
        }
    }
    corners.extend(best);
    missing
}

/// The same way, on the right side of the road.
fn on_the_right(corners: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut way = Vec::new();
    for line in corners.windows(2) {
        let [from, to] = [line[0], line[1]];
        let ahead = unit(minus(to, from));
        // `x` goes to the right and `z` goes back, so this is on the right of `ahead`.
        let aside = (-ahead.1 * KEEPS_RIGHT, ahead.0 * KEEPS_RIGHT);
        let room = (length(minus(to, from)) / 2.0).min(3.0);
        for (at, side) in [(from, 1.0), (to, -1.0)] {
            way.push((
                at.0 + aside.0 + ahead.0 * room * side,
                at.1 + aside.1 + ahead.1 * room * side,
            ));
        }
    }
    way
}

fn minus(one: (f32, f32), other: (f32, f32)) -> (f32, f32) {
    (one.0 - other.0, one.1 - other.1)
}

fn length(of: (f32, f32)) -> f32 {
    of.0.hypot(of.1)
}

fn unit(of: (f32, f32)) -> (f32, f32) {
    let length = length(of);
    if length > f32::EPSILON { (of.0 / length, of.1 / length) } else { (1.0, 0.0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::HALF_WIDTH;

    const LONGEST: u32 = 20;
    const STEP: f32 = 1.0 / 64.0;

    /// Bikes beside every seventh street, each with a driver 10 m away who is on no road.
    fn stops(map: &Map) -> Vec<((f32, f32), (f32, f32))> {
        let places = map.streets.iter().step_by(7).flat_map(|street| {
            [0.2, 0.5, 0.8].map(|share| {
                let along = share * street.length();
                (street.point(along, 5.0), street.point(along, 15.0))
            })
        });
        let is_on_a_road =
            |(x, z)| map.streets.iter().any(|it| it.area(HALF_WIDTH).distance(x, z) < REACH);
        places.filter(|(_, driver)| !is_on_a_road(*driver)).collect()
    }

    #[test]
    fn he_stays_on_the_roads_and_never_jumps() {
        let map = Map::first(21);
        for (start, driver) in stops(&map) {
            let mut flight = Flight::from(&map, start, driver);
            let mut before = start;
            for step in 0..LONGEST * 64 {
                flight.ride((9_999.0, 9_999.0), u32::MAX, STEP);
                let at = flight.place();
                assert!(length(minus(at, before)) <= SPEED * STEP + 1e-3);
                before = at;
                let on_a_road = |street: &Street| {
                    length(minus(street.nearest(at.0, at.1), at)) < HALF_WIDTH + 1.0
                };
                let is_asked = step > 64 * 4 && step % 8 == 0;
                assert!(!is_asked || map.streets.iter().any(on_a_road), "{at:?} from {start:?}");
            }
        }
    }

    #[test]
    fn he_gets_away_from_a_driver_who_stands_still() {
        let map = Map::first(21);
        for (start, driver) in stops(&map) {
            let mut flight = Flight::from(&map, start, driver);
            let end = (0..).find_map(|_| flight.ride(driver, LONGEST, STEP));
            assert_eq!(
                end,
                Some(End::Gone),
                "from {start:?}, driver at {driver:?}, way {:?}",
                flight.way
            );
            assert!(flight.since <= LONGEST as f32 + STEP);
        }
    }

    #[test]
    fn a_good_rider_catches_him_and_a_slow_one_does_not() {
        let map = Map::first(21);
        // The driver goes to where his bike stood, then rides on the line of the thief.
        let chase = |(start, driver): ((f32, f32), (f32, f32)), speed: f32| {
            let mut flight = Flight::from(&map, start, driver);
            let far = length(minus(start, driver));
            let (mut line, mut ridden) = (vec![(driver, 0.0), (start, far)], 0.0);
            (0..).find_map(|step| {
                let (last, metres) = line[line.len() - 1];
                line.push((flight.place(), metres + length(minus(flight.place(), last))));
                ridden += speed * (step as f32 * STEP / 3.0).min(1.0) * STEP;
                let reached = line.iter().rfind(|(_, metres)| *metres <= ridden);
                flight.ride(reached.map_or(driver, |it| it.0), LONGEST, STEP)
            })
        };
        let all = stops(&map);
        let caught =
            |speed| all.iter().filter(|it| chase(**it, speed) == Some(End::Caught)).count();
        assert!(all.len() > 50);
        // A lane without an exit can end too soon.
        assert!(caught(0.95 * TOP_SPEED) * 100 > all.len() * 97);
        // At a bend of a lane, he can also turn back to the driver by another one.
        assert!(caught(0.65 * TOP_SPEED) * 100 <= all.len());
    }

    #[test]
    fn the_thief_rides_away_from_the_driver() {
        let map = Map::first(21);
        let street = map.streets.iter().find(|street| street.main).unwrap();
        let middle = street.length() / 2.0;
        for side in [-1.0, 1.0] {
            let driver = street.point(middle + side * 15.0, 5.0);
            let mut flight = Flight::from(&map, street.point(middle, 5.0), driver);
            (0..64 * 5).for_each(|_| {
                flight.ride(driver, LONGEST, STEP);
            });
            let along = street.locate(flight.place().0, flight.place().1).along;
            assert!((along - middle) * side < 0.0, "{along}, driver on side {side}");
        }
    }
}
