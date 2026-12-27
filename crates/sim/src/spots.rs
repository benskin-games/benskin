//! Where a police check can stand on the map.
//!
//! Any street has places for one, and a good road only has a higher chance: see
//! [`chance_on`](crate::checkpoint::chance_on). A driver always gets a warning in time to take
//! another way. The other way is a detour over worse roads, and a second officer may wait there:
//! that is its price.

use std::ops::{Range, RangeInclusive};

use crate::{
    checkpoint::{WARNED, WATCHED},
    map::{HALF_WIDTH, Lot, Map, Object, Street},
    passenger::RIDE_LENGTH,
    region::Region,
    riding::TOP_SPEED,
};

mod lanes;
mod planks;
mod ways;

use lanes::{Lane, OnLane};
pub use planks::{ON_PLANKS, PLANKS_BEHIND};
use ways::{Choice, Turns, Ways};
pub(crate) use ways::{careful_speed, legs};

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
const LAST_TURN: f32 = WARNED + SEEN_FROM - TO_SEE;
/// How far a driver rides in that time, in metres. The road is open to the eye from there.
const TO_SEE: f32 = TO_CHOOSE * TOP_SPEED;
/// No crossing is this far before the line, or the officers would watch the drivers who only cross
/// the street. After the line, 12 metres are enough.
const TOO_CLOSE: Range<f32> = -12.0..WATCHED + HALF_WIDTH + 6.0;
/// How close to the colleague the driver has to be to see the warning, in metres.
pub const SEEN_FROM: f32 = 90.0;
/// The way around a check adds at least this many seconds. Where blocks are short, as in a new
/// quarter, everyone would ride around it, so no officer waits there. With more than the most, the
/// warning of the colleague would be worth nothing.
const COSTS_TIME: RangeInclusive<f32> = 20.0..=80.0;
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
    /// Whether it is on a boardwalk, where only thieves in uniform stand.
    pub on_planks: bool,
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
    /// For each of them, where its line is on its lane.
    lines: Vec<OnLane>,
    lanes: Vec<Lane>,
    /// For each way around, where a second officer can wait.
    around: Vec<Vec<Spot>>,
    /// After each place where a check could stand, the driver rides this far to the next one, in
    /// metres.
    pub apart: f32,
}

/// How far a driver rides on this map before the next check can appear, in metres. A map where they
/// have more places needs a longer way, so that a driver meets about 6 checks on 10 km.
fn apart(region: Region) -> f32 {
    match region {
        Region::ForestVillage => RIDE_LENGTH,
        Region::LargeTown => 300.0,
        Region::FirstRoad => 430.0,
        Region::MountainTown => 60.0,
        Region::SecondRoad => 480.0,
        Region::MarketTown => 42.0,
        Region::SlopeTown => 50.0,
        Region::LakeTown => 170.0,
    }
}

impl Places {
    /// Finds them all. It takes a moment, so do it once.
    #[must_use]
    pub fn of(map: &Map) -> Self {
        let mut solid: Vec<Lot> = map.buildings().into_iter().map(|it| it.area).collect();
        solid.extend(map.vehicles().into_iter().map(|it| it.area));
        solid.extend(map.objects().iter().filter_map(Object::solid));
        let post = |at| Lot::around(at, (0.1, 0.1), (1.0, 0.0));
        solid.extend(map.lamps().iter().map(|lamp| post(lamp.at)));
        let ways = Ways::of(map);
        let stands = stands(map, &ways, &solid);
        let mut places = Self { apart: apart(map.region), ..Self::default() };
        // For each lane and two crossings, which list of `around` belongs to them. Some have no
        // check.
        let mut known: Vec<((usize, Turns), Option<usize>)> = Vec::new();
        // What stands around the street that the loop is at: the rest is too far away to ask it.
        let mut beside: (Option<Street>, Vec<Lot>) = (None, Vec::new());
        for Stand { street, line, spot } in &stands {
            if beside.0 != Some(*street) {
                let ground = street.area(ROOM).grown(WARNED + COLLEAGUE_ROOM.1);
                let near = solid.iter().filter(|it| ground.overlaps(**it)).copied();
                beside = (Some(*street), near.collect());
            }
            if !has_room_for_the_colleague(&ways.lanes[line.lane], *line, spot, &beside.1) {
                continue;
            }
            let around = match ways.choice(street.life, *line, spot) {
                None => continue,
                Some(Choice::OpenLand) => None,
                Some(Choice::Around(turns)) => {
                    let turns = (line.lane, turns);
                    let found = known.iter().find(|(it, _)| *it == turns).map(|it| it.1);
                    let around = found.unwrap_or_else(|| {
                        let way = ways.around_lane(turns.0, turns.1);
                        let list = way.filter(|way| COSTS_TIME.contains(&way.costs)).map(|way| {
                            places.around.push(stands_beside(&ways.lanes, &way.stops, &stands));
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
            places.spots.push(Spot { around, ..*spot });
            places.lines.push(*line);
        }
        for thieves in planks::stands(map, &ways, &solid) {
            places.spots.push(thieves.spot);
            places.lines.push(thieves.line);
        }
        places.lanes = ways.lanes;
        places
    }

    /// Where a check can appear for a driver at `at` who rides this way: ahead on the same lane,
    /// also behind a bend.
    #[must_use]
    pub fn ahead(&self, at: (f32, f32), way: (f32, f32)) -> Vec<&Spot> {
        let beside = |part: &Street| {
            let place = part.locate(at.0, at.1);
            (place.beyond <= 0.0 && place.across.abs() <= HALF_WIDTH + 4.0).then_some(place)
        };
        // Beside a crossing or a bend, the driver is on more than one part.
        let parts = self.lanes.iter().enumerate();
        let parts = parts.flat_map(|(lane, it)| it.parts().iter().map(move |part| (lane, part)));
        let here: Vec<_> = parts.filter_map(|it| Some((it, beside(it.1)?))).collect();
        let is_ahead = |spot: &Spot, line: &OnLane| {
            here.iter().filter(|((lane, _), _)| *lane == line.lane).any(|((_, part), place)| {
                // The same place and the same way on a lane that is as straight as at the check.
                let ahead = self.lanes[line.lane].at(line.along).1;
                let turned = |along: f32, across: f32| {
                    (along * ahead.0 - across * ahead.1, along * ahead.1 + across * ahead.0)
                };
                let (x, z) = turned(part.before + place.along - line.along, place.across);
                let (along, across) = part.ahead();
                let way = turned(way.0 * along + way.1 * across, way.1 * along - way.0 * across);
                spot.is_ahead_of((spot.at.0 + x, spot.at.1 + z), way)
            })
        };
        let spots = self.spots.iter().zip(&self.lines);
        spots.filter(|(spot, line)| is_ahead(spot, line)).map(|(spot, _)| spot).collect()
    }

    /// Where the colleague stands who warns the driver about this check, and the direction to the
    /// driver from there. A colleague stands beside the same lane, also behind a bend. There is none
    /// beside a boardwalk.
    #[must_use]
    pub fn colleague(&self, spot: &Spot) -> Option<((f32, f32), (f32, f32))> {
        if spot.on_planks {
            return None;
        }
        let line = self.lines[self.spots.iter().position(|it| it == spot)?];
        Some(colleague(&self.lanes[line.lane], line, spot))
    }

    /// Where a second officer can wait for the drivers who turn off before this spot. No colleague
    /// warns about them. Beside a road through open land there is nobody.
    #[must_use]
    pub fn around(&self, spot: &Spot) -> &[Spot] {
        spot.around.and_then(|at| self.around.get(at)).map_or(&[], Vec::as_slice)
    }
}

/// A place with enough room for the officers.
struct Stand {
    street: Street,
    line: OnLane,
    spot: Spot,
}

/// Every place with enough room for the officers, where they watch no crossing.
fn stands(map: &Map, ways: &Ways, solid: &[Lot]) -> Vec<Stand> {
    let mut stands = Vec::new();
    let streets = ways.lanes.iter().enumerate();
    let streets = streets.flat_map(|(at, lane)| lane.parts().iter().map(move |it| (at, lane, it)));
    // Nobody waits for riders on a path.
    for (number, lane, street) in streets.filter(|it| it.2.half_width >= HALF_WIDTH) {
        // The walls of the other quarters are too far away to ask them for each place.
        let beside = street.area(ROOM).grown(LENGTH.0);
        let solid: Vec<_> = solid.iter().filter(|it| beside.overlaps(**it)).collect();
        let near = map.around(street);
        let (x, z) = street.ahead();
        let steps = (street.length() / STEP) as u16;
        for step in 0..=steps {
            let along = f32::from(step) * STEP;
            let at = street.point(along, 0.0);
            // Nobody stops riders on a bridge.
            if near.waters.is_near(at.0, at.1, OFF_A_BRIDGE) {
                continue;
            }
            let line = OnLane { lane: number, along: street.before + along };
            let road = near.quality(at.0, at.1);
            for (from, towards) in [((x, z), 1.0), ((-x, -z), -1.0)] {
                if ways.before(line, towards).any(|(away, _)| TOO_CLOSE.contains(&away)) {
                    continue;
                }
                let sides = [1.0, -1.0].map(|side| Spot {
                    at,
                    from,
                    side,
                    road,
                    around: None,
                    on_planks: false,
                });
                // Where the lane bends more, the officers would not see who comes.
                let first_seen = lane.at(line.along + towards * WATCHED).0;
                if sides[0].seen_from(first_seen.0, first_seen.1).1.abs() > ROOM {
                    continue;
                }
                let is_free = |spot: &Spot| {
                    let needed = spot.ground((-LENGTH.1, LENGTH.0), (-HALF_WIDTH, ROOM));
                    solid.iter().all(|it| !it.overlaps(needed))
                };
                let free = sides.into_iter().filter(is_free);
                stands.extend(free.map(|spot| Stand { street: *street, line, spot }));
            }
        }
    }
    stands
}

/// Where the colleague stands who warns about this check, and the direction to the driver.
fn colleague(lane: &Lane, line: OnLane, spot: &Spot) -> ((f32, f32), (f32, f32)) {
    let towards = lane.towards(line.along, spot.from);
    let ((x, z), ahead) = lane.at(line.along + towards * WARNED);
    let from = (ahead.0 * towards, ahead.1 * towards);
    let aside = -COLLEAGUE_BESIDE * spot.side;
    ((x + aside * from.1, z - aside * from.0), from)
}

fn has_room_for_the_colleague(lane: &Lane, line: OnLane, spot: &Spot, solid: &[Lot]) -> bool {
    let (at, from) = colleague(lane, line, spot);
    let (wide, long) = COLLEAGUE_ROOM;
    let needed = Lot::around(at, (long, wide), from);
    solid.iter().all(|it| !it.overlaps(needed))
}

/// The places beside the way through these stops, for those who take it.
fn stands_beside(lanes: &[Lane], way: &[(f32, f32)], stands: &[Stand]) -> Vec<Spot> {
    let legs = way.windows(2).flat_map(|leg| {
        let streets = lanes.iter().flat_map(Lane::parts);
        let streets = streets.filter(move |it| leg.iter().all(|&stop| it.passes(stop)));
        streets.map(move |street| (street, leg))
    });
    let legs: Vec<_> = legs.collect();
    let is_met = |stand: &&Stand| {
        legs.iter().any(|(street, leg)| {
            **street == stand.street
                && stand.spot.before(leg[0]) > 0.0
                && stand.spot.before(leg[1]) < 0.0
        })
    };
    stands.iter().filter(is_met).map(|stand| stand.spot).collect()
}

#[cfg(test)]
mod tests;
