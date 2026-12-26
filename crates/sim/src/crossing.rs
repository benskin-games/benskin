//! Who crosses the street, and how they do it without a trap for anyone. Free of any engine.
//!
//! `across` is measured from the middle of the road and `along` from the place where a party
//! crosses. Lengths are in metres, times in seconds and speeds in metres per second.
//!
//! Three rules hold for everyone. They show it at the edge for [`NOTICE`] before they leave it.
//! Nobody steps on the road in front of a bike that could not stop. And everyone steps out of the way
//! of a bike that does not brake.
//!
//! Faster than about 40 km/h, a grown-up or a hen may be too late. The bike knocks them over, they get
//! up, and go on. A child, and a mother with her baby, are never too late. Nobody is ever hurt.

use fastrand::Rng;

use crate::map::{AROUND_A_STOP, Area, Lot, Map, Object};

mod bike;
mod down;
mod kind;
mod party;

pub use bike::Bike;
pub(crate) use down::{ASIDE, KNOCKS, TAKES, too_late};
pub use down::{Down, graze};
pub use kind::{Kind, Who};
pub(crate) use party::{JUMPING, JUMPS_WITHIN};
pub use party::{Member, Party};

/// How long the first of a party faces the road before they step on it.
pub const NOTICE: f32 = 0.8;
/// Share of the speed of a bike that scares its client like a jolt, when someone jumps aside.
const SCARE: f32 = 0.25;
/// Nobody crosses this close to the middle of a crossroads: a bike that turns could not see them.
const CROSSROADS: f32 = 14.0;
/// Two parties are at least this far from each other, so that one can be read after the other.
const APART: f32 = 12.0;
/// How many places a party tries in its part of the street, and then in the rest.
const TRIES: u8 = 60;
/// Nobody crosses closer than this to an end of the main street, in metres.
const FROM_AN_END: f32 = 20.0;

/// The jolt that a client feels when someone jumps away from their bike, in metres per second.
#[must_use]
pub fn scare(speed: f32) -> f32 {
    SCARE * speed.abs()
}

/// Where parties cross the main street of a map: their kind and their place along it, between
/// `clear` and `half_length` from the start of the player on each side. Six parties in a row are of
/// six kinds. A party that finds no room between the houses stays at home.
#[must_use]
pub fn places(map: &Map, seed: u64, count: u8, half_length: f32, clear: f32) -> Vec<(Kind, f32)> {
    let taken = taken(map);
    let mut rng = Rng::with_seed(seed);
    let mut kinds = [Kind::ALL; 2];
    kinds.iter_mut().for_each(|kinds| rng.shuffle(kinds));
    // The main street can end before that, and not on both sides at the same place.
    let ends = [-1.0, 1.0].map(|side| {
        let main = map.streets.iter().filter(|street| street.main);
        let end = main.map(|it| (it.from.1 * side).max(it.to.1 * side)).fold(f32::MIN, f32::max);
        if end > clear { (end - FROM_AN_END).min(half_length) } else { half_length }
    });
    let mut places: Vec<(Kind, f32)> = Vec::new();
    for number in 0..count {
        let half = usize::from(number % 2);
        let turn = number / 2;
        let kind = kinds[half][usize::from(turn) % 6];
        let side = if half == 0 { -1.0 } else { 1.0 };
        let half_length = ends[half];
        let gap = (half_length - clear) / f32::from(count.div_ceil(2).max(1));
        // Each party has its part of the street. If that part is full, it goes anywhere else.
        let own = (clear + gap * (f32::from(turn) + 0.1), gap * 0.8);
        let anywhere = (clear, half_length - clear);
        let place = (0..2 * TRIES)
            .map(|number| if number < TRIES { own } else { anywhere })
            .map(|(from, length)| side * (from + length * rng.f32()))
            .find(|&place| {
                let ground = kind.ground(place);
                taken.iter().all(|area| !area.overlaps(ground))
                    && places.iter().all(|(_, other)| (other - place).abs() > APART)
            });
        places.extend(place.map(|place| (kind, place)));
    }
    places
}

/// The ground of the map where nobody waits to cross, and no animal lives.
pub(crate) fn taken(map: &Map) -> Vec<Lot> {
    let mut taken: Vec<_> = map.buildings().into_iter().map(|building| building.area).collect();
    let posts = map.lamps().into_iter().map(|lamp| Area::around(lamp.at, (0.5, 0.5)));
    let objects = map.objects();
    let trunks = objects.iter().filter_map(Object::solid).map(|area| area.grown(0.3));
    let stops = map.counters().map(|stop| Area::around(stop, AROUND_A_STOP));
    taken.extend(map.vehicles().into_iter().map(|vehicle| vehicle.area.grown(0.3)));
    let crossings = map.crossings().into_iter();
    let crossings = crossings.map(|at| Area::around(at, (CROSSROADS, CROSSROADS)));
    taken.extend(trunks);
    taken.extend(map.shortcuts.iter().flat_map(|it| [it.free(), it.yard()]));
    taken.extend(posts.chain(stops).chain(crossings).map(Lot::from));
    taken
}

#[cfg(test)]
mod tests;
