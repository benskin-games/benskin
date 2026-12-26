//! Where the streets meet, and how a rider goes from one place to the next.

use fastrand::Rng;

use super::{Map, ON_IT, Street, apart};

impl Map {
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

    /// Whether one of the [`Self::crossings`] on this street is within `far` metres of a place. It asks
    /// only the streets around that place, so it is quick enough for every frame.
    #[must_use]
    pub fn has_a_crossing_near(&self, street: &Street, (x, z): (f32, f32), far: f32) -> bool {
        let near = |it: &&Street| {
            let place = it.locate(x, z);
            place.beyond <= far + ON_IT && place.across.abs() <= far + ON_IT
        };
        let near: Vec<&Street> = self.streets.iter().filter(near).collect();
        let mut places = near.iter().enumerate().flat_map(|(at, one)| {
            near[at + 1..].iter().filter_map(|other| one.meets(other)).collect::<Vec<_>>()
        });
        places.any(|at| {
            apart(at, (x, z)) <= far
                && street.passes(at)
                && near.iter().map(|it| it.arms(at)).sum::<u8>() > 2
        })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crossing_is_near_exactly_where_the_list_of_all_has_one() {
        let map = Map::first(1);
        let crossings = map.crossings();
        let (mut near, mut all) = (0, 0);
        for street in &map.streets {
            for share in [0.0, 0.1, 0.35, 0.5, 0.8, 1.0] {
                let at = street.point(street.length() * share, 1.0);
                let of_all = |far: f32| {
                    crossings.iter().any(|it| street.passes(*it) && apart(*it, at) <= far)
                };
                // Two crossings within a metre are one in the list, so the border is not sharp.
                if of_all(14.0) == of_all(16.0) {
                    all += 1;
                    near += u32::from(of_all(15.0));
                    assert_eq!(map.has_a_crossing_near(street, at, 15.0), of_all(15.0), "{at:?}");
                }
            }
        }
        assert!(near > 100 && all - near > 100, "{near} of {all}");
    }
}
