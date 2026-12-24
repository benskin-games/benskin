//! Where a police check can stand on the map.
//!
//! Any street has places for one, and a good road only has a higher chance: see
//! [`chance_on`](crate::checkpoint::chance_on). A driver always gets a warning in time to take
//! another way. The other way is a detour over worse roads, and a second officer may wait there:
//! that is its price.

use std::ops::Range;

use crate::{
    checkpoint::{WARNED, WATCHED},
    map::{HALF_WIDTH, Life, Lot, Map, Object, Street},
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
/// The last crossing before a check is at most this far from the line, in metres. Further, the
/// warning would come after the crossing.
const LAST_TURN: f32 = WARNED + SEEN_FROM - TO_CHOOSE * TOP_SPEED;
/// No crossing is this far before the line, or the officers would watch the drivers who only cross
/// the street. After the line, 12 metres are enough.
const TOO_CLOSE: Range<f32> = -12.0..WATCHED + HALF_WIDTH + 6.0;
/// How close to the colleague the driver has to be to see the warning, in metres.
pub const SEEN_FROM: f32 = 90.0;
/// The way around a check adds at least this many seconds. Where blocks are short, as in a new
/// quarter, everyone would ride around it, so no officer waits there.
const COSTS_TIME: f32 = 20.0;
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
    /// Which list of [`Places`] holds the spots of a second officer. Open land has none.
    around: Option<usize>,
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

    fn before(&self, place: (f32, f32)) -> f32 {
        self.seen_from(place.0, place.1).0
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
    fn ground(&self, before: (f32, f32), aside: (f32, f32)) -> Lot {
        let (right, back) = self.from;
        let away = f32::midpoint(before.0, before.1);
        let across = f32::midpoint(aside.0, aside.1) * self.side;
        let middle =
            (self.at.0 + away * right + across * back, self.at.1 + away * back - across * right);
        Lot::around(middle, ((before.1 - before.0) / 2.0, (aside.1 - aside.0) / 2.0), self.from)
    }
}

/// Every place of the map where a check can stand.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Places {
    /// Where a check stands that a colleague warns about.
    pub spots: Vec<Spot>,
    /// For each way around, where a second officer can wait.
    around: Vec<Vec<Spot>>,
}

impl Places {
    /// Finds them all. It takes a moment, so do it once.
    #[must_use]
    pub fn of(map: &Map) -> Self {
        let mut solid: Vec<Lot> = map.buildings().into_iter().map(|it| it.area).collect();
        solid.extend(map.vehicles().into_iter().map(|it| it.area));
        solid.extend(map.objects().iter().filter_map(Object::solid).map(Lot::from));
        let post = |at| Lot::around(at, (0.1, 0.1), (1.0, 0.0));
        solid.extend(map.lamps().iter().map(|lamp| post(lamp.at)));
        let stands = stands(map, &solid);
        let ways = Ways::of(map);
        let mut places = Self::default();
        // For each two crossings, which list of `around` belongs to them. Some have no check.
        let mut known: Vec<(Turns, Option<usize>)> = Vec::new();
        for (street, stand) in &stands {
            if !has_room_for_the_colleague(stand, &solid) {
                continue;
            }
            let around = match ways.choice(street, stand) {
                None => continue,
                Some(Choice::OpenLand) => None,
                Some(Choice::Around(turns)) => {
                    let found = known.iter().find(|(it, _)| *it == turns).map(|it| it.1);
                    let around = found.unwrap_or_else(|| {
                        let way = ways.around(turns).filter(|way| way.costs >= COSTS_TIME);
                        let list = way.map(|way| {
                            places.around.push(stands_beside(&way.stops, &stands));
                            places.around.len() - 1
                        });
                        known.push((turns, list));
                        list
                    });
                    if around.is_none() {
                        continue;
                    }
                    around
                }
            };
            places.spots.push(Spot { around, ..*stand });
        }
        places
    }

    /// Where a second officer can wait for the drivers who turn off before this spot. No colleague
    /// warns about them. Beside a road through open land there is nobody.
    #[must_use]
    pub fn around(&self, spot: &Spot) -> &[Spot] {
        spot.around.and_then(|at| self.around.get(at)).map_or(&[], Vec::as_slice)
    }
}

/// Every place with enough room for the officers, where they watch no crossing.
fn stands<'a>(map: &'a Map, solid: &[Lot]) -> Vec<(&'a Street, Spot)> {
    let crossings = map.crossings();
    let mut stands = Vec::new();
    for street in &map.streets {
        // The walls of the other quarters are too far away to ask them for each place.
        let beside = street.area(ROOM).grown(LENGTH.0);
        let solid: Vec<_> = solid.iter().filter(|it| beside.overlaps(*it)).collect();
        let turns: Vec<_> = crossings.iter().filter(|turn| street.passes(**turn)).collect();
        let (x, z) = street.ahead();
        let steps = (street.length() / STEP) as u16;
        for step in 0..=steps {
            let at = street.point(f32::from(step) * STEP, 0.0);
            let road = map.quality(at.0, at.1);
            for from in [(x, z), (-x, -z)] {
                let sides = [1.0, -1.0].map(|side| Spot { at, from, side, road, around: None });
                let is_free = |spot: &Spot| {
                    let needed = spot.ground((-LENGTH.1, LENGTH.0), (-HALF_WIDTH, ROOM));
                    turns.iter().all(|turn| !TOO_CLOSE.contains(&spot.before(**turn)))
                        && solid.iter().all(|it| !it.overlaps(needed))
                };
                stands.extend(sides.into_iter().filter(is_free).map(|spot| (street, spot)));
            }
        }
    }
    stands
}

fn has_room_for_the_colleague(spot: &Spot, solid: &[Lot]) -> bool {
    let (wide, long) = COLLEAGUE_ROOM;
    let needed = spot.ground(
        (WARNED - long, WARNED + long),
        (-COLLEAGUE_BESIDE - wide, -COLLEAGUE_BESIDE + wide),
    );
    solid.iter().all(|it| !it.overlaps(needed))
}

/// The last crossing before a check, and the next one after it.
type Turns = ((f32, f32), (f32, f32));

/// How a driver avoids a check.
enum Choice {
    OpenLand,
    Around(Turns),
}

/// A way that avoids a check.
struct Around {
    stops: Vec<(f32, f32)>,
    /// How many seconds longer it takes than the straight one.
    costs: f32,
}

/// How fast a careful driver rides on a road of this quality, in metres per second.
fn careful_speed(road: f32) -> f32 {
    5.0 + 7.0 * road
}

/// The crossings of the map, and the ways between them.
struct Ways {
    crossings: Vec<(f32, f32)>,
    stops: Vec<(f32, f32)>,
    /// From one stop to one that follows it, and the seconds that a careful driver takes.
    legs: Vec<(usize, usize, f32)>,
}

impl Ways {
    fn of(map: &Map) -> Self {
        let stops = map.stops();
        let mut legs = Vec::new();
        for (from, &(x, z)) in stops.iter().enumerate() {
            for next in map.next_stops((x, z)) {
                let Some(to) = stops.iter().position(|stop| *stop == next) else { continue };
                let road = map.quality(f32::midpoint(x, next.0), f32::midpoint(z, next.1));
                legs.push((from, to, (x - next.0).hypot(z - next.1) / careful_speed(road)));
            }
        }
        Self { crossings: map.crossings(), legs, stops }
    }

    /// How a driver who comes to this check can still avoid it, if they can.
    fn choice(&self, street: &Street, spot: &Spot) -> Option<Choice> {
        // A check needs a driver who comes from far enough on the same street.
        if spot.before(street.from).max(spot.before(street.to)) < APPEARS.0 {
            return None;
        }
        let crossings = || {
            let on_it = self.crossings.iter().filter(|place| street.passes(**place));
            on_it.map(|&place| (spot.before(place), place))
        };
        if crossings().any(|(away, _)| (away - WARNED).abs() < HALF_WIDTH * 2.0) {
            return None;
        }
        // The open land beside such a road is wide enough to ride around the check.
        if street.life == Life::OpenRoad {
            return Some(Choice::OpenLand);
        }
        let nearest = |one: &(f32, _), other: &(f32, _)| one.0.abs().total_cmp(&other.0.abs());
        let (away, last) = crossings().filter(|it| it.0 > 0.0).min_by(nearest)?;
        let (_, next) = crossings().filter(|it| it.0 < 0.0).min_by(nearest)?;
        (away <= LAST_TURN).then_some(Choice::Around((last, next)))
    }

    /// The fastest way from the first crossing to the second that is not the straight one.
    fn around(&self, (last, next): Turns) -> Option<Around> {
        let number = |place| self.stops.iter().position(|stop| *stop == place);
        let (start, end) = (number(last)?, number(next)?);
        let mut best = vec![(f32::MAX, start); self.stops.len()];
        best[start].0 = 0.0;
        for _ in 0..self.stops.len() {
            for &(here, there, seconds) in &self.legs {
                let seconds = best[here].0 + seconds;
                if (here, there) != (start, end) && seconds < best[there].0 {
                    best[there] = (seconds, here);
                }
            }
        }
        if best[end].0 == f32::MAX {
            return None;
        }
        let straight = self.legs.iter().find(|leg| (leg.0, leg.1) == (start, end))?.2;
        let mut stops = vec![next];
        let mut at = end;
        while at != start {
            at = best[at].1;
            stops.push(self.stops[at]);
        }
        stops.reverse();
        Some(Around { stops, costs: best[end].0 - straight })
    }
}

/// The places beside the way through these stops, for those who take it.
fn stands_beside(way: &[(f32, f32)], stands: &[(&Street, Spot)]) -> Vec<Spot> {
    let is_met = |leg: &[(f32, f32)], street: &Street, spot: &Spot| {
        leg.iter().all(|&stop| street.passes(stop))
            && spot.before(leg[0]) > 0.0
            && spot.before(leg[1]) < 0.0
    };
    let on_a_leg =
        |(street, spot): &&(&Street, Spot)| way.windows(2).any(|leg| is_met(leg, street, spot));
    stands.iter().filter(on_a_leg).map(|(_, spot)| *spot).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{checkpoint::OUT_OF_THE_WAY, map::STRIP, tariffs::Tariffs};

    const SEED: u32 = 21;

    fn count(spots: &[Spot], street: &Street) -> usize {
        let (x, z) = street.ahead();
        let follows = |(from_x, from_z): (f32, f32)| (from_x * x + from_z * z).abs() > 0.99;
        let is_on = |spot: &&Spot| street.passes(spot.at) && follows(spot.from);
        spots.iter().filter(is_on).count()
    }

    /// The short blocks of the new quarter are not worth it: see [`COSTS_TIME`].
    #[test]
    fn every_good_road_outside_the_new_quarter_has_places_for_a_check_in_both_directions() {
        let map = Map::first(SEED);
        let spots = Places::of(&map).spots;
        let is_new = |street: &Street| street.life != Life::Axis && street.to.0 > 200.0;
        for street in map.streets.iter().filter(|street| street.quality > 0.5 && !is_new(street)) {
            for sign in [-1.0, 1.0] {
                let one_way: Vec<_> = spots
                    .iter()
                    .copied()
                    .filter(|spot| (spot.from.0 + spot.from.1) * sign > 0.0)
                    .collect();
                assert!(count(&one_way, street) >= 10, "{street:?} from {sign}");
            }
        }
    }

    #[test]
    fn a_second_officer_can_wait_on_most_ways_around() {
        let map = Map::first(SEED);
        let places = Places::of(&map);
        let turned: Vec<_> = places.spots.iter().filter(|spot| spot.around.is_some()).collect();
        let watched = turned.iter().filter(|spot| !places.around(spot).is_empty()).count();
        println!("{watched} of {} spots, {} ways", turned.len(), places.around.len());
        assert!(watched * 10 >= turned.len() * 9, "{watched} of {}", turned.len());
    }

    #[test]
    fn a_second_officer_never_stands_between_the_two_crossings_of_the_check() {
        let places = Places::of(&Map::first(SEED));
        for spot in &places.spots {
            for second in places.around(spot) {
                let (before, aside) = spot.seen_from(second.at.0, second.at.1);
                assert!(aside.abs() > 1.0 || before.abs() > 12.0, "{second:?} beside {spot:?}");
            }
        }
    }

    #[test]
    fn the_old_main_street_still_has_places() {
        let map = Map::first(SEED);
        assert!(count(&Places::of(&map).spots, &map.streets[0]) > 50);
    }

    #[test]
    fn the_officers_never_watch_a_crossing() {
        let map = Map::first(SEED);
        for spot in Places::of(&map).spots {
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
        const { assert!(STRIP > OUT_OF_THE_WAY + 5.0 && TOO_CLOSE.end < LAST_TURN) };
    }

    #[test]
    fn a_check_only_appears_far_ahead_on_the_same_street() {
        let spot = Spot { at: (0.0, -200.0), from: (0.0, 1.0), side: 1.0, road: 0.5, around: None };
        assert!(spot.is_ahead_of((1.0, -50.0), (0.0, -1.0)));
        assert!(!spot.is_ahead_of((1.0, -100.0), (0.0, -1.0)), "in sight");
        assert!(!spot.is_ahead_of((1.0, -50.0), (0.0, 1.0)), "behind the driver");
        assert!(!spot.is_ahead_of((120.0, -50.0), (0.0, -1.0)), "in another street");
    }

    #[test]
    fn the_side_of_the_officer_is_seen_from_the_driver() {
        for from in [(0.0, 1.0), (0.0, -1.0), (1.0, 0.0), (-1.0, 0.0)] {
            let spot = Spot { at: (3.0, 4.0), from, side: 1.0, road: 0.5, around: None };
            // The right hand of someone who looks at the line.
            let right = (from.1, -from.0);
            let at = (3.0 + 30.0 * from.0 + 5.0 * right.0, 4.0 + 30.0 * from.1 + 5.0 * right.1);
            assert_eq!(spot.seen_from(at.0, at.1), (30.0, 5.0));
        }
    }

    /// `data/tariffs.toml` says how long a detour is for the simulated days. The map decides it.
    #[test]
    fn the_way_around_takes_about_as_long_as_the_simulated_days_say() {
        let map = Map::first(SEED);
        let ways = Ways::of(&map);
        let mut detours = Vec::new();
        for spot in Places::of(&map).spots {
            let before = |place: &(f32, f32)| {
                let (before, aside) = spot.seen_from(place.0, place.1);
                (aside.abs() < 0.05).then_some((before, *place))
            };
            let places = || ways.crossings.iter().filter_map(before);
            let nearest = |one: &(f32, _), other: &(f32, _)| one.0.abs().total_cmp(&other.0.abs());
            let last = places().filter(|it| it.0 > 0.0).min_by(nearest);
            let next = places().filter(|it| it.0 < 0.0).min_by(nearest);
            if let (Some((_, last)), Some((_, next))) = (last, next) {
                detours.push(ways.around((last, next)).unwrap().costs);
            }
        }
        assert!(detours.iter().all(|it| *it > 10.0), "a way around that costs nothing");
        let average = detours.iter().sum::<f32>() / detours.len() as f32;
        let told = Tariffs::shipped().unwrap().time.detour as f32;
        println!("a way around takes {average} s more");
        assert!((average - told).abs() < 8.0, "{average} s on the map, {told} s in the tariffs");
    }
}
