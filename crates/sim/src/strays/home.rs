//! Where the animals beside the streets live.

use std::f32::consts::SQRT_2;

use fastrand::Rng;

use super::{Kind, market};
use crate::{
    chase::{
        Place,
        plane::{distance, length, minus, plus, times, unit},
    },
    clutter::clutter,
    crossing::taken,
    map::{Area, Building, BuildingKind, HALF_WIDTH, Life, Lot, Map, PlaceKind, Street},
    verge::Verge,
};

/// From the edge of a road to the side of an animal, at least.
const OFF_THE_ROAD: f32 = 1.0;
/// From the edge of a road to the middle of a place in the grass, at least and at most.
const BESIDE_THE_ROAD: (f32, f32) = (3.0, 9.0);
/// Free ground around an animal, beyond its own size.
const ROOM: f32 = 0.15;
/// Between two animals who live together, at least, beyond their length.
const APART: f32 = 0.4;
/// No animal lives this close to where the player starts, or to a police check.
const CLEAR: f32 = 25.0;
const FROM_A_CHECK: f32 = 100.0;
/// The least grass that is worth a visit, from 0 to 1.
const GRASS: f32 = 0.5;
/// How many places are tried for one animal, and how many it keeps to stroll between.
const TRIES: usize = 24;
const PLACES: usize = 4;

/// Where an animal lives.
#[derive(Debug, Clone, PartialEq)]
pub struct Home {
    /// Which animal.
    pub kind: Kind,
    /// Its places. Nothing stands on the straight way from one to any other, and no road is there.
    /// An animal with only one place is tied there.
    pub places: Vec<Place>,
    /// Where it looks at first, when that matters.
    pub towards: Option<Place>,
    /// How high its floor is above the ground.
    pub floor: f32,
}

impl Home {
    /// A home on the ground.
    #[must_use]
    pub fn new(kind: Kind, places: Vec<Place>) -> Self {
        Self { kind, places, towards: None, floor: 0.0 }
    }
}

/// Where the animals of a map live, away from these `others`. The same seed always gives the same
/// homes.
#[must_use]
pub fn homes(map: &Map, seed: u64, others: impl IntoIterator<Item = Area>) -> Vec<Home> {
    let mut taken = taken(map);
    taken.extend(map.quiet_ground());
    taken.extend(others.into_iter().map(Lot::from));
    taken.extend(clutter(map).into_iter().map(|it| it.area));
    let (verge, buildings) = (Verge::of(map), map.buildings());
    let mut rng = Rng::with_seed(seed);
    let mut homes = Vec::new();
    for kind in Kind::FREE {
        let mut middles: Vec<Place> = Vec::new();
        for near in wanted(kind, map, &buildings, &verge, &mut rng) {
            let is_alone = middles.iter().all(|&other| distance(other, near) > kind.spacing());
            let is_away = |place: &crate::map::Place| {
                place.kind != PlaceKind::PoliceCheck || distance(place.at, near) > FROM_A_CHECK
            };
            if !is_alone || length(near) < CLEAR || !map.places.iter().all(is_away) {
                continue;
            }
            let ground = Ground::around(map, &taken, kind, near);
            let mut both: Vec<Home> = Vec::new();
            for _ in 0..kind.together() {
                both.extend(ground.home(&both, &mut rng));
            }
            if !both.is_empty() {
                middles.push(near);
                homes.extend(both);
                if kind == Kind::Camel {
                    // One came a long way, and no other.
                    break;
                }
            }
        }
    }
    homes.extend(market::homes(&buildings));
    homes
}

/// The places where an animal of this kind would like to live, the best first.
fn wanted(
    kind: Kind,
    map: &Map,
    buildings: &[Building],
    verge: &Verge,
    rng: &mut Rng,
) -> Vec<Place> {
    let fronts = |kinds: &[BuildingKind]| {
        let here = buildings.iter().filter(|it| kinds.contains(&it.kind));
        here.map(front).collect()
    };
    let mut in_the_grass = |lives: &[Life]| {
        let streets = map.streets.iter().filter(|street| lives.contains(&street.life));
        streets.filter_map(|street| grass(street, map, verge, rng)).collect()
    };
    match kind {
        Kind::Cat => fronts(&[BuildingKind::Kitchen, BuildingKind::Stall, BuildingKind::Bar]),
        Kind::Duck => fronts(&[BuildingKind::House, BuildingKind::EarthHouse, BuildingKind::Rooms]),
        Kind::Egret => in_the_grass(&[Life::Homes, Life::NewHomes, Life::Quiet]),
        Kind::Donkey => in_the_grass(&[Life::Quiet, Life::OldHomes]),
        Kind::Camel => in_the_grass(&[Life::OpenRoad]),
        // `market` places them.
        Kind::Zebu | Kind::Goat => Vec::new(),
    }
}

/// At a corner of the front of a building.
fn front(building: &Building) -> Place {
    let (width, depth, _) = building.kind.size();
    let ahead = building.towards;
    let aside = (ahead.1, -ahead.0);
    plus(
        building.area.middle(),
        plus(times(ahead, depth / 2.0 + 0.6), times(aside, width / 2.0 + 0.6)),
    )
}

/// A place with thick grass beside a street.
fn grass(street: &Street, map: &Map, verge: &Verge, rng: &mut Rng) -> Option<Place> {
    let (from, to) = BESIDE_THE_ROAD;
    (0..TRIES).find_map(|_| {
        let across = HALF_WIDTH + from + (to - from) * rng.f32();
        let side = if rng.bool() { 1.0 } else { -1.0 };
        let at = street.point(street.length() * rng.f32(), side * across);
        (map.has_ground(at.0, at.1) && verge.grass(at.0, at.1) > GRASS).then_some(at)
    })
}

/// The ground around one place, with all that stands there.
struct Ground<'a> {
    map: &'a Map,
    kind: Kind,
    middle: Place,
    taken: Vec<Lot>,
}

impl<'a> Ground<'a> {
    fn around(map: &'a Map, taken: &[Lot], kind: Kind, middle: Place) -> Self {
        // Its places can be in the corners of a square.
        let reach = kind.strolls() * SQRT_2 + kind.size()[0] + ROOM;
        let taken =
            taken.iter().filter(|it| it.distance(middle.0, middle.1) < reach).copied().collect();
        Self { map, kind, middle, taken }
    }

    /// A home here for one animal, if there is one. The `others` live here too, and have their own
    /// places.
    fn home(&self, others: &[Home], rng: &mut Rng) -> Option<Home> {
        let [long, _, wide] = self.kind.size();
        let reach = self.kind.strolls();
        let mut places: Vec<Place> = Vec::new();
        for _ in 0..TRIES {
            let mut far = || (2.0 * rng.f32() - 1.0) * reach;
            let at = plus(self.middle, (far(), far()));
            let is_own = others.iter().all(|other| {
                let ways =
                    other.places.iter().flat_map(|&a| other.places.iter().map(move |&b| (a, b)));
                ways.into_iter().all(|(a, b)| {
                    let apart = |to: Place| {
                        !way(a, b, long, wide + APART).overlaps(way(at, to, long, wide + APART))
                    };
                    apart(at) && places.iter().all(|&to| apart(to))
                })
            });
            let is_new = places.iter().all(|&other| distance(other, at) > long);
            let is_free = self.is_free(at, at) && places.iter().all(|&to| self.is_free(at, to));
            if is_own && is_new && is_free {
                places.push(at);
            }
            if places.len() == PLACES {
                break;
            }
        }
        (places.len() > 1).then_some(Home::new(self.kind, places))
    }

    /// Whether an animal can go straight from one place to another.
    fn is_free(&self, from: Place, to: Place) -> bool {
        let [long, _, wide] = self.kind.size();
        let ground = way(from, to, long, wide).grown(ROOM);
        let is_on_the_map = |(x, z): Place| self.map.has_ground(x, z);
        ground.corners().into_iter().all(is_on_the_map)
            && !self.taken.iter().any(|lot| lot.overlaps(ground))
            && !self.map.streets.iter().any(|street| {
                street.area(0.0).grown(street.half_width + OFF_THE_ROAD).overlaps(ground)
            })
    }
}

/// The ground that an animal of this size uses between two places. Where it only stands, it may look
/// any way.
fn way(from: Place, to: Place, long: f32, wide: f32) -> Lot {
    let middle = times(plus(from, to), 0.5);
    let towards = minus(to, from);
    match unit(towards) {
        Some(ahead) => Lot::around(middle, ((length(towards) + long) / 2.0, wide / 2.0), ahead),
        None => Lot::around(middle, (long / 2.0, long / 2.0), (1.0, 0.0)),
    }
}
