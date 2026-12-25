use benskin_sim::{
    map::{Map, PlaceKind, Street},
    region::Region,
};
use bevy::prelude::*;

use super::{Scene, Unit, unit};
use crate::street;

/// The bike starts this far before a place, in metres.
const BEFORE: f32 = 15.0;
/// How far from the middle of the road a rider keeps to the right, in metres.
const KEEPS_RIGHT: f32 = 1.6;

pub(super) const UNITS: &[Unit] = &[
    unit("start", "Where a normal game starts", |_, _| {}),
    unit("kiosk", "The counter for mobile money", |_, scene| {
        scene.start = before(scene.region, |map| map.kiosk)
    }),
    unit("workshop", "The repair shop", |_, scene| {
        scene.start = before(scene.region, |map| map.workshop)
    }),
    unit("crossroads", "The middle of the map", |_, scene| {
        scene.start = named(scene.region, PlaceKind::Crossroads);
    }),
    unit("market", "The market", |_, scene| scene.start = named(scene.region, PlaceKind::Market)),
    unit("bus-station", "The buses from other towns", |_, scene| {
        scene.start = named(scene.region, PlaceKind::BusStation);
    }),
    unit("police-check", "The road between two quarters", |_, scene| {
        scene.start = named(scene.region, PlaceKind::PoliceCheck);
    }),
    unit("estate", "Villas along smooth streets", |_, scene| {
        scene.start = named(scene.region, PlaceKind::HousingEstate);
    }),
    unit("lowland", "Houses on posts", |_, scene| {
        scene.start = named(scene.region, PlaceKind::Lowland)
    }),
];

/// Where the bike starts, and which way it looks, both as `x` and `z`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Start {
    pub(super) at: Vec2,
    pub(super) towards: Vec2,
}

impl Start {
    /// In front of the first puddle that never dries out, at `z = -48`.
    pub(super) const PUDDLE: Self = Self { at: Vec2::new(1.0, -40.0), towards: Vec2::NEG_Y };
}

impl Default for Start {
    fn default() -> Self {
        Self { at: Vec2::ZERO, towards: Vec2::NEG_Y }
    }
}

/// Where the unit of this name starts on this map, or the place that four numbers name: `x` and `z`,
/// then those of a spot to look at, as in `0,160,0,20`.
pub(super) fn start(name: &str, region: Region) -> Option<Start> {
    let numbers: Option<Vec<f32>> = name.split(',').map(|it| it.parse().ok()).collect();
    if let Some([x, z, to_x, to_z]) = numbers.as_deref() {
        let (at, spot) = (Vec2::new(*x, *z), Vec2::new(*to_x, *to_z));
        return Some(Start { at, towards: (spot - at).try_normalize()? });
    }
    let unit = UNITS.iter().find(|unit| unit.name == name)?;
    let mut scene = Scene { region, ..default() };
    // No unit of this module changes the app.
    (unit.stage)(&mut App::empty(), &mut scene);
    Some(scene.start)
}

fn named(region: Region, kind: PlaceKind) -> Start {
    let map = Map::of(region, street::SEED);
    let place = map.places.iter().find(|place| place.kind == kind);
    place.map_or_else(Start::default, |place| on_the_street(&map, place.at.into()))
}

fn before(region: Region, place: fn(&Map) -> Option<(f32, f32)>) -> Start {
    let map = Map::of(region, street::SEED);
    place(&map).map_or_else(Start::default, |at| on_the_street(&map, at.into()))
}

/// On the nearest street, a little before `place`, on the right side of the road.
pub(super) fn on_the_street(map: &Map, place: Vec2) -> Start {
    let away = |street: &&Street| Vec2::from(street.nearest(place.x, place.y)).distance(place);
    let nearest = map.streets.iter().min_by(|one, other| away(one).total_cmp(&away(other)));
    let Some(street) = nearest else { return Start::default() };
    let along = street.locate(place.x, place.y).along.clamp(0.0, street.length());
    // From the side with enough road before the place.
    let sign = if along >= BEFORE { 1.0 } else { -1.0 };
    let from = (along - sign * BEFORE).clamp(0.0, street.length());
    Start {
        at: street.point(from, KEEPS_RIGHT * sign).into(),
        towards: Vec2::from(street.ahead()) * sign,
    }
}
