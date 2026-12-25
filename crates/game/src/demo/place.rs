use benskin_sim::map::{BuildingKind, Map, PlaceKind, Street};
use bevy::prelude::*;

use super::{Scene, Unit, unit};
use crate::{parts::WORKSHOP, purse::KIOSK, street};

/// The bike starts this far before a place, in metres.
const BEFORE: f32 = 15.0;
/// How far from the middle of the road a rider keeps to the right, in metres.
const KEEPS_RIGHT: f32 = 1.6;

/// Near the end of the street that the mosque closes.
const MOSQUE_STREET: Vec2 = Vec2::new(1100.0, 40.0);

pub(super) const UNITS: &[Unit] = &[
    unit("start", "Where a normal game starts", |_, _| {}),
    unit("kiosk", "The counter for mobile money", |_, scene| scene.start = before(KIOSK)),
    unit("workshop", "The repair shop", |_, scene| scene.start = before(WORKSHOP)),
    unit("crossroads", "The middle of the map", |_, scene| {
        scene.start = named(PlaceKind::Crossroads);
    }),
    unit("market", "The market", |_, scene| scene.start = named(PlaceKind::Market)),
    unit("traders", "The street of the traders", |_, scene| {
        scene.start = before(Vec2::new(-60.0, 90.0));
    }),
    unit("bus-station", "The buses from other towns", |_, scene| {
        scene.start = named(PlaceKind::BusStation);
    }),
    unit("police-check", "The road between two quarters", |_, scene| {
        scene.start = named(PlaceKind::PoliceCheck);
    }),
    unit("estate", "Villas along smooth streets", |_, scene| {
        scene.start = named(PlaceKind::HousingEstate);
    }),
    unit("scrapyard", "A yard with an open gate, to ride into", |_, scene| {
        scene.start = at_the_gate(BuildingKind::Scrapyard);
    }),
    unit("building-site", "A house without a front, to ride into", |_, scene| {
        scene.start = at_the_gate(BuildingKind::Unfinished);
    }),
    unit("lowland", "Houses on posts", |_, scene| scene.start = named(PlaceKind::Lowland)),
    unit("mosque", "The large mosque, from its street", |_, scene| {
        scene.start = before(MOSQUE_STREET);
    }),
    unit("tailors", "The lanes behind the mosque: tailors and grilled meat", |_, scene| {
        scene.start = named(PlaceKind::MosqueQuarter);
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

/// In front of the first building of this kind with the first look, with its door ahead.
fn at_the_gate(kind: BuildingKind) -> Start {
    /// How far from its front, in metres.
    const AWAY: f32 = 4.0;
    let buildings = street::map().buildings();
    let building = buildings.iter().find(|it| it.kind == kind && it.variant.is_multiple_of(3));
    building.map_or_else(Start::default, |it| {
        let front = Vec2::from(it.towards).normalize_or(Vec2::Y);
        let at = Vec2::from(it.area.middle()) + front * (kind.size().1 / 2.0 + AWAY);
        Start { at, towards: -front }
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
