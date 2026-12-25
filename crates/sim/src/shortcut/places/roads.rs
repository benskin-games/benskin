//! The roads of a map, to compare a shortcut with.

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
    /// From each stop to each other one, in seconds.
    seconds: Vec<Vec<f32>>,
}

impl Roads {
    pub(super) fn of(map: &Map) -> Self {
        let stops = map.stops();
        let count = stops.len();
        let mut seconds = vec![vec![f32::INFINITY; count]; count];
        for (from, to, time) in spots::legs(map, &stops) {
            seconds[from][to] = time.min(seconds[from][to]);
        }
        for (stop, from) in seconds.iter_mut().enumerate() {
            from[stop] = 0.0;
        }
        for through in 0..count {
            let rest = seconds[through].clone();
            for from in &mut seconds {
                let first = from[through];
                for (time, rest) in from.iter_mut().zip(&rest) {
                    *time = time.min(first + rest);
                }
            }
        }
        let ends = map.streets.iter().map(|street| {
            let on_it = (0..count).filter(|stop| street.passes(stops[*stop]));
            (careful_speed(street.quality), on_it.collect())
        });
        let ends = ends.collect();
        Self { crossings: map.crossings(), stops, ends, seconds }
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
            ends(to).map(move |(last, after)| before + self.seconds[first][last] + after)
        });
        ways.min_by(f32::total_cmp).filter(|time| time.is_finite())
    }
}
