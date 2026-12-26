//! Where strangers want to go: "over there, and then a bit further", or somewhere dark.

use super::{Beside, Destinations};

/// How far it is from the first place that someone vague names to the next one, in metres.
const FURTHER: (f32, f32) = (35.0, 130.0);
/// And at least this much further from where they got on, in metres: nobody is sent back.
const NOT_BACK: f32 = 30.0;
/// A bandit stays this far from every lit crossroads, in metres.
const FROM_THE_LIGHTS: f32 = 50.0;

impl Destinations {
    /// The next place that someone vague names, once the driver is near the first one. They got on
    /// at `start`. `roll` is between 0 and 1.
    #[must_use]
    pub fn further_on(
        &self,
        start: (f32, f32),
        first: (f32, f32),
        roll: f32,
    ) -> Option<(f32, f32)> {
        let is_further = self.is_further(start, first);
        self.next_place(first, roll, FURTHER, |_, to, _| is_further(to))
    }

    /// Where a bandit takes the driver: a street without lamps, and no lit crossroads on the way.
    /// It is as far as any client goes, for the same two rolls as in [`Self::choose`].
    /// `None` when there is no such place.
    #[must_use]
    pub fn in_the_dark(&self, from: (f32, f32), rolls: [f32; 2]) -> Option<(f32, f32)> {
        let from = self.beside(from);
        self.picked(&from, rolls, |to, _| self.stays_dark(&from, to, self.by_road(&from, to)))
    }

    /// The next place that a vague bandit names. It is dark too.
    #[must_use]
    pub fn further_into_the_dark(
        &self,
        start: (f32, f32),
        first: (f32, f32),
        roll: f32,
    ) -> Option<(f32, f32)> {
        let is_further = self.is_further(start, first);
        self.next_place(first, roll, FURTHER, |first, to, metres| {
            is_further(to) && self.stays_dark(first, to, metres)
        })
    }

    fn is_further(&self, start: (f32, f32), first: (f32, f32)) -> impl Fn(&Beside) -> bool {
        let start = self.beside(start);
        let before = self.by_road(&start, &self.beside(first));
        move |to| self.by_road(&start, to) >= before + NOT_BACK
    }

    fn stays_dark(&self, from: &Beside, to: &Beside, metres: f32) -> bool {
        let is_dark = !to.streets.iter().any(|&street| self.streets[street].has_lamps());
        is_dark
            && self.lit.iter().all(|lit| {
                let after = self.by_road(lit, to);
                after > FROM_THE_LIGHTS && self.by_road(from, lit) + after > metres + 1.0
            })
    }

    fn next_place(
        &self,
        from: (f32, f32),
        roll: f32,
        (least, most): (f32, f32),
        fits: impl Fn(&Beside, &Beside, f32) -> bool,
    ) -> Option<(f32, f32)> {
        let from = self.beside(from);
        let found: Vec<_> = self
            .fronts
            .iter()
            .filter(|to| {
                let metres = self.by_road(&from, to);
                (least..=most).contains(&metres) && fits(&from, to, metres)
            })
            .collect();
        let turn = (roll.clamp(0.0, 1.0) * found.len() as f32) as usize;
        found.get(turn.min(found.len().saturating_sub(1))).map(|to| to.at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Map;

    const ROLLS: [f32; 4] = [0.0, 0.3, 0.6, 0.999];

    /// Along the main street and the road out, and in the middle of every lane.
    fn pickups(map: &Map) -> Vec<(f32, f32)> {
        map.streets.iter().map(|street| street.point(street.length() / 2.0, 0.0)).collect()
    }

    #[test]
    fn someone_vague_names_a_second_place_that_is_not_far() {
        let map = Map::first(1);
        let places = Destinations::of(&map);
        let mut found = 0;
        for from in pickups(&map) {
            let Some(first) = places.choose(from, [0.5; 2]) else { continue };
            for to in ROLLS.into_iter().filter_map(|roll| places.further_on(from, first, roll)) {
                found += 1;
                assert!((35.0..=130.0).contains(&places.metres(first, to)), "{first:?}, {to:?}");
                assert!(places.metres(from, to) > places.metres(from, first), "{from:?}, {to:?}");
            }
        }
        assert!(found > 40, "{found}");
    }

    #[test]
    fn a_bandit_finds_a_dark_place_from_most_streets() {
        let map = Map::first(1);
        let places = Destinations::of(&map);
        let pickups = pickups(&map);
        let dark =
            pickups.iter().filter(|&&from| places.in_the_dark(from, [0.5; 2]).is_some()).count();
        assert!(dark * 10 > pickups.len() * 7, "{dark} of {}", pickups.len());
    }

    #[test]
    fn a_vague_bandit_mostly_has_a_second_dark_place() {
        let map = Map::first(1);
        let places = Destinations::of(&map);
        let (mut found, mut all) = (0, 0);
        for from in pickups(&map) {
            for first in ROLLS.into_iter().filter_map(|roll| places.in_the_dark(from, [roll; 2])) {
                all += 1;
                found += u32::from(places.further_into_the_dark(from, first, 0.5).is_some());
            }
        }
        assert!(found * 10 >= all * 7, "{found} of {all}");
    }

    #[test]
    fn the_way_to_the_dark_place_passes_no_lit_crossroads() {
        let map = Map::first(1);
        let places = Destinations::of(&map);
        for from in pickups(&map) {
            for to in ROLLS.into_iter().filter_map(|roll| places.in_the_dark(from, [roll; 2])) {
                let metres = places.metres(from, to);
                for &lit in &map.lit {
                    let over = places.metres(from, lit) + places.metres(lit, to);
                    assert!(over > metres, "{from:?} to {to:?} passes {lit:?}");
                }
                let lamps = map.streets.iter().any(|street| {
                    let place = street.locate(to.0, to.1);
                    street.has_lamps() && place.beyond == 0.0 && place.across.abs() < 4.0
                });
                assert!(!lamps, "{to:?} has street lamps");
            }
        }
    }
}
