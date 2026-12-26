//! The roads of a map, to compare a shortcut with.

use std::{cmp::Reverse, collections::BinaryHeap, sync::OnceLock};

use super::Place;
use crate::{
    map::Map,
    spots::{self, careful_speed},
};

/// How long a careful driver takes over the streets.
pub(super) struct Roads {
    crossings: Vec<Place>,
    stops: Vec<Place>,
    /// For each street, the speed of a careful driver and the stops on it.
    ends: Vec<(f32, Vec<usize>)>,
    /// From each stop to the next ones, and the time in seconds.
    legs: Vec<Vec<(usize, f32)>>,
    /// From each stop to each other one, in seconds. Most stops of a large town are never asked for.
    seconds: Vec<OnceLock<Vec<f32>>>,
}

impl Roads {
    pub(super) fn of(map: &Map) -> Self {
        let stops = map.stops();
        let count = stops.len();
        let mut legs = vec![Vec::new(); count];
        for (from, to, time) in spots::legs(map, &stops) {
            legs[from].push((to, time));
        }
        let ends = map.streets.iter().map(|street| {
            let on_it = (0..count).filter(|stop| street.passes(stops[*stop]));
            (careful_speed(street.quality), on_it.collect())
        });
        let ends = ends.collect();
        let seconds = (0..count).map(|_| OnceLock::new()).collect();
        Self { crossings: map.crossings(), stops, ends, legs, seconds }
    }

    pub(super) fn is_far_from_crossings(&self, (x, z): Place) -> bool {
        self.crossings.iter().all(|it| (it.0 - x).hypot(it.1 - z) >= super::FROM_A_CROSSING)
    }

    /// From a place on one street, given by its number, to a place on another. `None` when no
    /// street leads there.
    pub(super) fn seconds(&self, from: (usize, Place), to: (usize, Place)) -> Option<f32> {
        let ends = |(street, at): (usize, Place)| {
            let (speed, ends) = &self.ends[street];
            ends.iter().map(move |&end| {
                let stop = self.stops[end];
                (end, (stop.0 - at.0).hypot(stop.1 - at.1) / speed)
            })
        };
        let ways = ends(from).flat_map(|(first, before)| {
            let seconds = self.seconds[first].get_or_init(|| self.seconds_from(first));
            ends(to).map(move |(last, after)| before + seconds[last] + after)
        });
        ways.min_by(f32::total_cmp).filter(|time| time.is_finite())
    }

    /// From this stop to each other one. The nearest stop that is left is always the next one.
    fn seconds_from(&self, first: usize) -> Vec<f32> {
        let mut seconds = vec![f32::INFINITY; self.stops.len()];
        seconds[first] = 0.0;
        // The bits of times that are not negative have the same order as the times.
        let mut next = BinaryHeap::from([Reverse((0.0_f32.to_bits(), first))]);
        while let Some(Reverse((bits, stop))) = next.pop() {
            let time = f32::from_bits(bits);
            if time > seconds[stop] {
                continue;
            }
            for &(to, more) in &self.legs[stop] {
                if time + more < seconds[to] {
                    seconds[to] = time + more;
                    next.push(Reverse((seconds[to].to_bits(), to)));
                }
            }
        }
        seconds
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_round_wins_over_a_slow_street_and_nothing_leads_to_an_island() {
        let legs = vec![vec![(1, 10.0), (2, 2.0)], vec![], vec![(3, 3.0)], vec![(1, 1.0)], vec![]];
        let seconds = (0..5).map(|_| OnceLock::new()).collect();
        let stops = vec![(0.0, 0.0); 5];
        let roads = Roads { crossings: Vec::new(), stops, ends: Vec::new(), legs, seconds };
        assert_eq!(roads.seconds_from(0), [0.0, 6.0, 2.0, 5.0, f32::INFINITY]);
        assert_eq!(roads.seconds_from(3), [f32::INFINITY, 1.0, f32::INFINITY, 0.0, f32::INFINITY]);
    }
}
