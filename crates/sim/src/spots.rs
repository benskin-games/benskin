//! Where a police check can stand on the map.
//!
//! Any street has places for one, and a good road only has a higher chance: see
//! [`chance_on`](crate::checkpoint::chance_on). A driver always gets a warning in time to take
//! another way. The other way is a detour over worse roads, and a second officer may wait there:
//! that is its price.

use std::ops::Range;

use crate::{
    checkpoint::{WARNED, WATCHED},
    clutter::{Clutter, Kept, clutter},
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
/// Free ground around the goods of a trader, where their customers stand, in metres.
const CUSTOMERS: f32 = 3.0;
/// No check is closer than this to a river, in metres.
const OFF_A_BRIDGE: f32 = 12.0;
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
        solid.extend(map.objects().iter().filter_map(Object::solid));
        let is_a_trader = |it: &Kept| matches!(it.kind, Clutter::Market(_));
        solid.extend(
            clutter(map).into_iter().filter(is_a_trader).map(|it| it.area.grown(CUSTOMERS)),
        );
        let post = |at| Lot::around(at, (0.1, 0.1), (1.0, 0.0));
        solid.extend(map.lamps().iter().map(|lamp| post(lamp.at)));
        let stands = stands(map, &solid);
        let ways = Ways::of(map);
        let mut places = Self::default();
        // For each two crossings, which list of `around` belongs to them. Some have no check.
        let mut known: Vec<(Turns, Option<usize>)> = Vec::new();
        // What stands beside the street that the loop is at: the rest is too far away to ask it.
        let mut beside: (Option<&Street>, Vec<Lot>) = (None, Vec::new());
        for (street, stand) in &stands {
            if beside.0 != Some(*street) {
                let ground = street.area(ROOM).grown(WARNED + COLLEAGUE_ROOM.1);
                let near = solid.iter().filter(|it| ground.overlaps(**it)).copied();
                beside = (Some(*street), near.collect());
            }
            if !has_room_for_the_colleague(stand, &beside.1) {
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
        let near = map.around(street);
        let (x, z) = street.ahead();
        let steps = (street.length() / STEP) as u16;
        for step in 0..=steps {
            let at = street.point(f32::from(step) * STEP, 0.0);
            // Nobody stops riders on a bridge.
            if near.waters.is_near(at.0, at.1, OFF_A_BRIDGE) {
                continue;
            }
            let road = near.quality(at.0, at.1);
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
pub(crate) fn careful_speed(road: f32) -> f32 {
    5.0 + 7.0 * road
}

/// From one stop to one that follows it, by their numbers in `stops`, and the seconds that a careful
/// driver takes.
pub(crate) fn legs(map: &Map, stops: &[(f32, f32)]) -> Vec<(usize, usize, f32)> {
    let mut legs = Vec::new();
    for (from, &(x, z)) in stops.iter().enumerate() {
        for next in map.next_of(stops, (x, z)) {
            let Some(to) = stops.iter().position(|stop| *stop == next) else { continue };
            let road = map.quality(f32::midpoint(x, next.0), f32::midpoint(z, next.1));
            legs.push((from, to, (x - next.0).hypot(z - next.1) / careful_speed(road)));
        }
    }
    legs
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
        let legs = legs(map, &stops);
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
            let mut is_shorter = false;
            for &(here, there, seconds) in &self.legs {
                let seconds = best[here].0 + seconds;
                if (here, there) != (start, end) && seconds < best[there].0 {
                    best[there] = (seconds, here);
                    is_shorter = true;
                }
            }
            if !is_shorter {
                break;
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
mod tests;
