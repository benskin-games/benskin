//! The names on the large map: those of the towns, and in smaller letters those of the villages beside
//! the roads.

use bevy::prelude::*;

use super::{Country, Place};

/// The names of the towns show on a map smaller than this, in pixels for each metre. On a larger one
/// they would hide the streets.
const NAMES_UP_TO: f32 = 0.45;
/// The names of the villages show from this size on. On a smaller map they would hide the roads.
const VILLAGES_FROM: f32 = 0.12;
/// A road that he has not taken yet has its sign this far behind the gate, in metres.
const BEHIND: f32 = 60.0;
/// The room for a name, in logical pixels.
pub(super) const PLACE: Vec2 = Vec2::new(260.0, 28.0);

/// What a name belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Town,
    /// Beside a road, on the map of that road.
    Village,
    /// A road behind a gate that he saw, but never took.
    Road,
}

impl Kind {
    /// Whether it shows on a map with so many pixels for each metre.
    pub(super) fn shows(self, scale: f32) -> bool {
        match self {
            Self::Town => scale < NAMES_UP_TO,
            Self::Village => (VILLAGES_FROM..NAMES_UP_TO).contains(&scale),
            Self::Road => true,
        }
    }
}

/// Words at a place of the country.
#[derive(Component, Debug, Clone, PartialEq)]
pub(in super::super) struct Name {
    pub(super) words: String,
    /// In the metres of the country.
    pub(super) at: Vec2,
    pub(super) kind: Kind,
}

impl Country {
    /// Each name that the large map writes, and where.
    pub(super) fn names(&self) -> Vec<Name> {
        let places: Vec<&Place> =
            self.here.iter().chain(self.others.iter().map(|other| &other.place)).collect();
        let towns = places.iter().filter_map(|place| {
            let at = place.region.laid().out(place.area.middle());
            Some(Name { words: place.name()?, at: at.into(), kind: Kind::Town })
        });
        let villages = places.iter().flat_map(|place| {
            let seen = place.region.villages().iter().filter(|village| {
                let (x, z) = village.area.middle();
                place.seen.shows(x, z)
            });
            seen.map(|village| {
                let at = place.region.laid().out(village.area.middle());
                Name { words: village.name.into(), at: at.into(), kind: Kind::Village }
            })
        });
        let roads = places.iter().flat_map(|place| {
            let new = place
                .gates
                .iter()
                .filter(|gate| place.seen.shows(gate.at.0, gate.at.1) && !self.has(gate.to));
            new.map(|gate| {
                let behind = Vec2::from(gate.at) - Vec2::from(gate.inwards) * BEHIND;
                let at = place.region.laid().out(behind.into());
                Name { words: "?".into(), at: at.into(), kind: Kind::Road }
            })
        });
        towns.chain(villages).chain(roads).collect()
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::{known::Known, map::Map, region::Region};

    use super::*;
    use crate::street;

    /// The names on the map of a driver who rode to these places of this region.
    fn names(region: Region, ridden: &[(f32, f32)]) -> Vec<Name> {
        let text: String = ridden.iter().map(|(x, z)| format!("ridden {x:.0} {z:.0}\n")).collect();
        let here = Place::of(&Map::of(region, street::SEED), &Known::from_text(&text));
        Country { here: Some(here), ..default() }.names()
    }

    fn villages(names: &[Name]) -> Vec<&str> {
        let villages = names.iter().filter(|name| name.kind == Kind::Village);
        villages.map(|name| name.words.as_str()).collect()
    }

    #[test]
    fn a_village_has_its_name_once_the_driver_was_there() {
        let [first, second, _] = Region::FirstRoad.villages() else { panic!("three villages") };
        assert!(villages(&names(Region::FirstRoad, &[(-880.0, 810.0)])).is_empty());
        let one = names(Region::FirstRoad, &[first.area.middle()]);
        assert_eq!(villages(&one), ["Small Stop"]);
        let two = names(Region::FirstRoad, &[first.area.middle(), second.area.middle()]);
        assert_eq!(villages(&two), ["Small Stop", "Demi-Tour"]);
    }

    #[test]
    fn no_name_lies_on_another_one_on_the_smallest_map_with_villages() {
        // Generous: the longest one, "Vieux Kwat · 100 %", is shorter.
        let room = |kind| Vec2::new(if kind == Kind::Village { 130.0 } else { 190.0 }, 28.0);
        let all: Vec<Name> = Region::ALL
            .into_iter()
            .flat_map(|region| {
                let middles = region.villages().iter().map(|it| it.area.middle());
                names(region, &middles.chain([(0.0, 0.0)]).collect::<Vec<_>>())
            })
            .filter(|name| name.kind != Kind::Road)
            .collect();
        assert!(all.len() >= 10);
        for (number, one) in all.iter().enumerate() {
            for other in &all[number + 1..] {
                let apart = (one.at - other.at).abs() * VILLAGES_FROM;
                let needs = (room(one.kind) + room(other.kind)) / 2.0;
                assert!(apart.x > needs.x || apart.y > needs.y, "{one:?} and {other:?}: {apart}");
            }
        }
    }

    #[test]
    fn a_map_of_the_whole_country_and_one_of_the_streets_have_no_villages() {
        assert_eq!([0.05, 0.2, 0.6].map(|scale| Kind::Village.shows(scale)), [false, true, false]);
        assert_eq!([0.05, 0.2, 0.6].map(|scale| Kind::Town.shows(scale)), [true, true, false]);
    }
}
