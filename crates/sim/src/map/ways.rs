//! Where the streets meet, and how a rider goes from one place to the next.

use fastrand::Rng;

use super::{Map, ON_IT, apart};
use crate::region::Region;

impl Map {
    /// Whether the street of this number has random numbers of its own for its holes and its parked
    /// vehicles. Only the large town grows by whole quarters, so the streets of the other maps share
    /// theirs.
    pub(super) fn has_own_numbers(&self, number: usize) -> bool {
        self.region == Region::LargeTown && number >= self.older_streets
    }

    /// Random numbers that belong to one place, so that nothing new elsewhere changes them.
    pub(super) fn numbers_of(&self, place: (f32, f32), what: u64) -> Rng {
        let own = u64::from(place.0.to_bits()) << 32 | u64::from(place.1.to_bits());
        Rng::with_seed(own ^ u64::from(self.seed) ^ what)
    }

    /// Every place where streets cross or one leaves another, once. Where a lane only bends, a rider
    /// has nothing to choose.
    #[must_use]
    pub fn crossings(&self) -> Vec<(f32, f32)> {
        let mut crossings: Vec<(f32, f32)> = Vec::new();
        for (at, street) in self.streets.iter().enumerate() {
            for other in &self.streets[at + 1..] {
                let Some(place) = street.meets(other) else { continue };
                let is_new = crossings.iter().all(|it| apart(*it, place) > 1.0);
                if is_new && self.streets.iter().map(|it| it.arms(place)).sum::<u8>() > 2 {
                    crossings.push(place);
                }
            }
        }
        crossings
    }

    /// The map without the streets that came after the first three neighbourhoods.
    pub(super) fn before_it_grew(&self) -> Self {
        let streets = self.streets[..self.first_streets].to_vec();
        Self { streets, older_streets: self.first_streets, ..self.clone() }
    }

    /// The crossings, the bends and the ends of the streets: a rider goes straight from one to the
    /// next.
    #[must_use]
    pub fn stops(&self) -> Vec<(f32, f32)> {
        let mut stops = self.crossings();
        for end in self.streets.iter().flat_map(|street| [street.from, street.to]) {
            if stops.iter().all(|stop| apart(*stop, end) > 1.0) {
                stops.push(end);
            }
        }
        stops
    }

    /// The stops that a rider at the stop `at` can go to without passing another one.
    #[must_use]
    pub fn next_stops(&self, at: (f32, f32)) -> Vec<(f32, f32)> {
        self.next_of(&self.stops(), at)
    }

    /// The same, for who already asked for all `stops` of the map.
    pub(crate) fn next_of(&self, stops: &[(f32, f32)], at: (f32, f32)) -> Vec<(f32, f32)> {
        let mut next: Vec<(f32, f32)> = Vec::new();
        for street in &self.streets {
            let along = |stop: &(f32, f32)| {
                street.passes(*stop).then(|| street.locate(stop.0, stop.1).along)
            };
            let Some(here) = along(&at) else { continue };
            let others = stops.iter().filter_map(|stop| Some((*stop, along(stop)? - here)));
            let others: Vec<_> = others.collect();
            for side in [-1.0, 1.0] {
                let nearest = others
                    .iter()
                    .filter(|(_, away)| away * side > ON_IT)
                    .min_by(|one, other| one.1.abs().total_cmp(&other.1.abs()));
                next.extend(nearest.map(|(stop, _)| *stop).filter(|it| !next.contains(it)));
            }
        }
        next
    }
}
