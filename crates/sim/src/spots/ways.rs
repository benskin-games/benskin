//! The ways around a police check.

use std::{cmp::Reverse, collections::BinaryHeap};

use super::{
    APPEARS, LAST_TURN, ROOM, SEEN_FROM, Spot, TO_SEE,
    lanes::{Lane, OnLane},
};
use crate::{
    checkpoint::WARNED,
    map::{HALF_WIDTH, Life, Map},
    region::Region,
};

/// The last crossing before a check, and the next one after it.
pub(super) type Turns = ((f32, f32), (f32, f32));

/// How a driver avoids a check.
pub(super) enum Choice {
    OpenLand,
    Around(Turns),
}

/// A way that avoids a check.
pub(super) struct Around {
    pub(super) stops: Vec<(f32, f32)>,
    /// How many seconds longer it takes than the straight one.
    pub(super) costs: f32,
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
pub(super) struct Ways {
    pub(super) lanes: Vec<Lane>,
    /// Whether a check only stands on a straight road. The streets of the large town are still those of
    /// before, and more places would bring more checks there. The paths of the forest have nearly none.
    only_straight: bool,
    #[cfg(test)]
    pub(super) crossings: Vec<(f32, f32)>,
    /// For each lane, how far from its start its crossings are.
    turns: Vec<Vec<(f32, (f32, f32))>>,
    pub(super) stops: Vec<(f32, f32)>,
    /// For each stop, those that follow it, and the seconds that a careful driver takes.
    pub(super) next: Vec<Vec<(usize, f32)>>,
}

impl Ways {
    pub(super) fn of(map: &Map) -> Self {
        let lanes = Lane::all(map);
        let stops = map.stops();
        let mut next = vec![Vec::new(); stops.len()];
        for (from, to, seconds) in legs(map, &stops) {
            next[from].push((to, seconds));
        }
        let crossings = map.crossings();
        let turns = lanes.iter().map(|lane| {
            let on_it = |&place: &(f32, f32)| Some((lane.along(place)?, place));
            crossings.iter().filter_map(on_it).collect()
        });
        let turns = turns.collect();
        Self {
            lanes,
            only_straight: matches!(map.region, Region::LargeTown | Region::ForestVillage),
            #[cfg(test)]
            crossings,
            turns,
            stops,
            next,
        }
    }

    /// How far before the line of this check each crossing of its lane is.
    pub(super) fn before(
        &self,
        line: OnLane,
        towards: f32,
    ) -> impl Iterator<Item = (f32, (f32, f32))> {
        let turns = self.turns[line.lane].iter();
        turns.map(move |&(along, place)| ((along - line.along) * towards, place))
    }

    /// How a driver who comes to this check can still avoid it, if they can.
    pub(super) fn choice(&self, life: Life, line: OnLane, spot: &Spot) -> Option<Choice> {
        let lane = &self.lanes[line.lane];
        let towards = lane.towards(line.along, spot.from);
        // A check needs a driver who comes from far enough on the same lane.
        let before = if towards > 0.0 { lane.length() - line.along } else { line.along };
        if before < APPEARS.0 {
            return None;
        }
        if self.only_straight && !lane.is_straight(line.along, line.along + APPEARS.0 * towards) {
            return None;
        }
        // The driver sees the colleague this far before the line, round no corner.
        let sees_from = |away: f32| {
            let [colleague, driver] =
                [WARNED, away.min(before)].map(|away| line.along + away * towards);
            lane.is_open(colleague, driver, ROOM)
        };
        let crossings = || self.before(line, towards);
        if crossings().any(|(away, _)| (away - WARNED).abs() < HALF_WIDTH * 2.0) {
            return None;
        }
        // The open land beside such a road is wide enough to ride around the check.
        if life == Life::OpenRoad {
            return sees_from(WARNED + SEEN_FROM / 2.0).then_some(Choice::OpenLand);
        }
        let nearest = |one: &(f32, _), other: &(f32, _)| one.0.abs().total_cmp(&other.0.abs());
        let (away, last) = crossings().filter(|it| it.0 > 0.0).min_by(nearest)?;
        let (_, next) = crossings().filter(|it| it.0 < 0.0).min_by(nearest)?;
        (away <= LAST_TURN && sees_from(away + TO_SEE)).then_some(Choice::Around((last, next)))
    }

    /// The fastest way from the first crossing to the second that does not follow this lane.
    pub(super) fn around_lane(&self, lane: usize, (last, next): Turns) -> Option<Around> {
        let lane = &self.lanes[lane];
        let (from, to) = (lane.along(last)?, lane.along(next)?);
        let place = |place| self.stops.iter().position(|stop| *stop == place);
        let (start, end) = (place(last)?, place(next)?);
        // The stops of the straight way, where the lane bends.
        let on_it = (from.min(to)..=from.max(to), (from - to).signum());
        let stops = self.stops.iter().enumerate();
        let stops = stops.filter_map(|(number, stop)| Some((lane.along(*stop)?, number)));
        let mut straight: Vec<_> = stops.filter(|it| on_it.0.contains(&it.0)).collect();
        straight.sort_by(|one, other| (other.0 * on_it.1).total_cmp(&(one.0 * on_it.1)));
        let is_straight =
            |here, there| straight.windows(2).any(|leg| (leg[0].1, leg[1].1) == (here, there));
        let seconds = |leg: &[(f32, usize)]| {
            self.next[leg[0].1].iter().find(|it| it.0 == leg[1].1).map(|it| it.1)
        };
        let straight_seconds: f32 = straight.windows(2).map(seconds).sum::<Option<f32>>()?;

        let mut best = vec![(f32::MAX, start); self.stops.len()];
        best[start].0 = 0.0;
        // The nearest stop comes first. The order of the bits is that of the seconds, as none is
        // below 0.
        let mut waiting = BinaryHeap::from([Reverse((0.0_f32.to_bits(), start))]);
        while let Some(Reverse((so_far, here))) = waiting.pop() {
            let so_far = f32::from_bits(so_far);
            if here == end {
                break;
            }
            if so_far > best[here].0 {
                continue;
            }
            for &(there, leg) in &self.next[here] {
                let seconds = so_far + leg;
                if seconds < best[there].0 && !is_straight(here, there) {
                    best[there] = (seconds, here);
                    waiting.push(Reverse((seconds.to_bits(), there)));
                }
            }
        }
        if best[end].0 == f32::MAX {
            return None;
        }
        let mut stops = vec![next];
        let mut at = end;
        while at != start {
            at = best[at].1;
            stops.push(self.stops[at]);
        }
        stops.reverse();
        Some(Around { stops, costs: best[end].0 - straight_seconds })
    }

    /// The same for the shortest lane between the two.
    #[cfg(test)]
    pub(super) fn around(&self, turns: Turns) -> Option<Around> {
        let length = |lane: &Lane| Some((lane.along(turns.0)? - lane.along(turns.1)?).abs());
        let lanes = self.lanes.iter().enumerate();
        let lanes = lanes.filter_map(|(number, lane)| Some((length(lane)?, number)));
        self.around_lane(lanes.min_by(|one, other| one.0.total_cmp(&other.0))?.1, turns)
    }
}
