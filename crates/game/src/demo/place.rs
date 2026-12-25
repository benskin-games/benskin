use benskin_sim::map::{Building, BuildingKind, Map, PlaceKind, Street};
use bevy::prelude::*;

use super::{Scene, Unit, unit};
use crate::{parts::WORKSHOP, purse::KIOSK, street};

/// The bike starts this far before a place, in metres.
const BEFORE: f32 = 15.0;
/// How far in front of the tables of a bar the bike stands, and how far aside, in metres.
const BEFORE_A_BAR: (f32, f32) = (3.0, 4.0);
/// How far from the middle of the road a rider keeps to the right, in metres.
const KEEPS_RIGHT: f32 = 1.6;

pub(super) const UNITS: &[Unit] = &[
    unit("start", "Where a normal game starts", |_, _| {}),
    unit("kiosk", "The counter for mobile money", |_, scene| scene.start = before(KIOSK)),
    unit("workshop", "The repair shop", |_, scene| scene.start = before(WORKSHOP)),
    unit("crossroads", "The middle of the map", |_, scene| {
        scene.start = named(PlaceKind::Crossroads);
    }),
    unit("market", "The market", |_, scene| scene.start = named(PlaceKind::Market)),
    unit("bar", "The tables in front of a bar", |_, scene| scene.start = before_a_bar()),
    unit("bus-station", "The buses from other towns", |_, scene| {
        scene.start = named(PlaceKind::BusStation);
    }),
    unit("police-check", "The road between two quarters", |_, scene| {
        scene.start = named(PlaceKind::PoliceCheck);
    }),
    unit("estate", "Villas along smooth streets", |_, scene| {
        scene.start = named(PlaceKind::HousingEstate);
    }),
    unit("lowland", "Houses on posts", |_, scene| scene.start = named(PlaceKind::Lowland)),
];

/// Where the bike starts, and which way it looks, both as `x` and `z`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Start {
    pub(super) at: Vec2,
    pub(super) towards: Vec2,
}

impl Default for Start {
    fn default() -> Self {
        Self { at: Vec2::ZERO, towards: Vec2::NEG_Y }
    }
}

/// Where the unit of this name starts.
pub(super) fn start(name: &str) -> Option<Start> {
    let unit = UNITS.iter().find(|unit| unit.name == name)?;
    let mut scene = Scene::default();
    // No unit of this module changes the app.
    (unit.stage)(&mut App::empty(), &mut scene);
    Some(scene.start)
}

fn named(kind: PlaceKind) -> Start {
    let map = street::map();
    let place = map.places.iter().find(|place| place.kind == kind);
    place.map_or_else(Start::default, |place| on_the_street(&map, place.at.into()))
}

/// Beside the tables of the bar that is nearest to the middle of the map.
fn before_a_bar() -> Start {
    let bars = street::map().buildings().into_iter().filter(|it| it.kind == BuildingKind::Terrace);
    let away = |bar: &Building| Vec2::from(bar.area.middle()).length();
    let nearest = bars.min_by(|one, other| away(one).total_cmp(&away(other)));
    nearest.map_or_else(Start::default, |bar| {
        let front = Vec2::from(bar.towards);
        let from = front * BEFORE_A_BAR.0 + front.perp() * BEFORE_A_BAR.1;
        Start { at: Vec2::from(bar.area.middle()) + from, towards: -from.normalize() }
    })
}

fn before(place: Vec2) -> Start {
    on_the_street(&street::map(), place)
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
