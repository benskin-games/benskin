//! Where someone goes who moves house: across the town, or to the next one.

use super::{Destinations, Way};
use crate::{
    map::Map,
    region::{Region, RegionKind},
};

/// The shortest and the longest move inside a town, along the streets, in metres. The longest takes a
/// careful driver over three minutes.
pub(crate) const ACROSS_THE_TOWN: (f32, f32) = (350.0, 2_000.0);
/// The same in the town where a move from another one ends, from its gate.
const FROM_THE_GATE: (f32, f32) = (100.0, 800.0);
/// The road between two towns, with the way from the gate to an ordinary new home, in metres.
pub(crate) const TO_THE_NEXT_TOWN: f32 = 4_800.0;

impl Destinations {
    /// The new home of someone who gets on at `from` with their things. `roll` is between 0 and 1.
    #[must_use]
    pub fn across_the_town(&self, from: (f32, f32), roll: f32) -> Option<(f32, f32)> {
        self.home(from, roll, ACROSS_THE_TOWN)
    }

    /// The new home of someone who comes from another town through the gate at `from`.
    #[must_use]
    pub fn new_in_town(&self, from: (f32, f32), roll: f32) -> Option<(f32, f32)> {
        self.home(from, roll, FROM_THE_GATE)
    }

    fn home(&self, from: (f32, f32), roll: f32, (least, most): (f32, f32)) -> Option<(f32, f32)> {
        let from = self.beside(from);
        let is_near = |way: Way| (least..=most).contains(&way.metres);
        let homes = self.fronts.iter();
        let homes: Vec<_> = homes
            .filter(|to| self.fastest(&from, to).is_some_and(|found| is_near(found.0)))
            .collect();
        let turn = (roll.clamp(0.0, 1.0) * homes.len() as f32) as usize;
        homes.get(turn.min(homes.len().saturating_sub(1))).map(|to| to.at)
    }
}

impl Map {
    /// A town that a road joins to this one. `None` on a road. `roll` is between 0 and 1.
    #[must_use]
    pub fn next_town(&self, roll: f32) -> Option<Region> {
        if self.region.kind() != RegionKind::Town {
            return None;
        }
        let towns = self.gates.iter().filter_map(|gate| gate.to.town_after(self.region));
        let towns: Vec<_> = towns.collect();
        let turn = (roll.clamp(0.0, 1.0) * towns.len() as f32) as usize;
        towns.get(turn.min(towns.len().saturating_sub(1))).copied()
    }

    /// Where a rider leaves this map on the way to that town: a neighbour of this one, or the end
    /// of this road.
    #[must_use]
    pub fn way_out(&self, town: Region) -> Option<(f32, f32)> {
        let leads = |to: Region| to == town || to.town_after(self.region) == Some(town);
        self.gates.iter().find(|gate| leads(gate.to)).map(|gate| gate.at)
    }
}

impl Way {
    /// This way to the gate of a town, and on to a home in the next one. Nobody can know the other
    /// roads as well as their own.
    #[must_use]
    pub fn to_the_next_town(self) -> Self {
        self + Self::usual_metres(TO_THE_NEXT_TOWN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_move_is_a_long_ride_from_every_street() {
        let map = Map::first(1);
        let places = Destinations::of(&map);
        for street in map.streets.iter().step_by(9) {
            let from = street.point(street.length() / 2.0, 0.0);
            for roll in [0.0, 0.5, 0.999] {
                let to = places.across_the_town(from, roll).unwrap();
                let metres = places.normal_way(from, to).unwrap().metres;
                let (least, most) = ACROSS_THE_TOWN;
                assert!((least..=most).contains(&metres), "{metres} m from {from:?}");
            }
        }
    }

    #[test]
    fn a_move_to_the_next_town_follows_the_road_to_a_home() {
        for (town, next) in [
            (Region::LargeTown, Region::MountainTown),
            (Region::MountainTown, Region::MarketTown),
            (Region::MarketTown, Region::MountainTown),
        ] {
            let here = Map::of(town, 1);
            assert!([0.0, 0.999].iter().any(|&roll| here.next_town(roll) == Some(next)));
            let out = here.way_out(next).unwrap();
            let gate = here.gates.iter().find(|gate| gate.at == out).unwrap();
            let road = Map::of(gate.to, 1);
            assert_eq!(road.next_town(0.5), None);
            let (first, last) = (road.gate_to(town).unwrap(), road.way_out(next).unwrap());
            let there = Map::of(next, 1);
            let entry = there.gate_to(gate.to).unwrap().comes_in();
            let places = Destinations::of(&there);
            let home = places.new_in_town(entry, 0.5).unwrap();
            let in_town = places.normal_way(entry, home).unwrap().metres;
            let on_the_road = Destinations::of(&road).normal_way(first.at, last).unwrap().metres;
            let share = (on_the_road + in_town) / TO_THE_NEXT_TOWN;
            assert!((0.8..1.2).contains(&share), "{on_the_road} m and {in_town} m to {next:?}");
        }
    }
}
