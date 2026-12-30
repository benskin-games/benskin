use benskin_sim::{
    clutter::{self, Clutter, Kept},
    map::{Building, BuildingKind, Map, PlaceKind, Street},
    region::Region,
};
use bevy::prelude::*;

use super::{Scene, Unit, unit};
use crate::street;

/// The bike starts this far before a place, in metres.
const BEFORE: f32 = 15.0;
/// Below the tower that sorts the stones, on the track through the quarry.
const PIT: (f32, f32) = (1146.5, -868.0);
/// How far in front of the tables of a bar the bike stands, and how far aside, in metres.
const BEFORE_A_BAR: (f32, f32) = (3.0, 4.0);
/// How far from the middle of the road a rider keeps to the right, in metres.
const KEEPS_RIGHT: f32 = 1.6;

/// On the street whose view the large mosque closes, and in the lanes behind it.
const MOSQUE: (f32, f32) = (815.0, 142.2);
const TAILORS: (f32, f32) = (935.0, 213.9);

pub(super) const UNITS: &[Unit] = &[
    unit("start", "Where a normal game starts", |_, _| {}),
    unit("kiosk", "The counter for mobile money", |_, scene| {
        scene.start = before(scene.region, |map| map.kiosk);
    }),
    unit("workshop", "The repair shop", |_, scene| {
        scene.start = before(scene.region, |map| map.workshop);
    }),
    unit("garage", "A repair shop away from the main street", |_, scene| {
        scene.start =
            before(scene.region, |map| map.repair_shops().find(|it| map.workshop != Some(*it)));
    }),
    unit("washer", "Someone who washes bikes beside the road", |_, scene| {
        scene.start = beside_a_washer(scene.region);
    }),
    unit("crossroads", "The middle of the map", |_, scene| {
        scene.start = named(scene.region, PlaceKind::Crossroads);
    }),
    unit("market", "The market", |_, scene| scene.start = named(scene.region, PlaceKind::Market)),
    unit("traders", "The street of the traders", |_, scene| {
        scene.start = before(scene.region, |_| Some((-60.0, 90.0)));
    }),
    unit("bar", "The tables in front of a bar", |_, scene| {
        scene.start = before_a_bar(scene.region);
    }),
    unit("bus-station", "The buses from other towns", |_, scene| {
        scene.start = named(scene.region, PlaceKind::BusStation);
    }),
    unit("police-check", "The road between two quarters", |_, scene| {
        scene.start = named(scene.region, PlaceKind::PoliceCheck);
    }),
    unit("dam", "The unfinished dam at the end of the lake", |_, scene| {
        scene.region = Region::FirstRoad;
        scene.start = before(scene.region, |_| Some((-600.0, 950.0)));
    }),
    unit("estate", "Villas along smooth streets", |_, scene| {
        scene.start = named(scene.region, PlaceKind::HousingEstate);
    }),
    unit("hospital", "The large hospital, its gate and its pharmacies", |_, scene| {
        scene.start = before(scene.region, |_| Some((1005.0, -271.4)));
    }),
    unit("lycee", "The lycée and its yard", |_, scene| {
        scene.start = at_the_lycee(scene.region);
    }),
    unit("scrapyard", "A yard with an open gate, to ride into", |_, scene| {
        scene.start = at_the_gate(scene.region, BuildingKind::Scrapyard);
    }),
    unit("building-site", "A house without a front, to ride into", |_, scene| {
        scene.start = at_the_gate(scene.region, BuildingKind::Unfinished);
    }),
    unit("lowland", "Houses on posts", |_, scene| {
        scene.start = named(scene.region, PlaceKind::Lowland);
    }),
    unit("cattle-market", "Pens and a statue, between the fields", |_, scene| {
        scene.start = named(scene.region, PlaceKind::CattleMarket);
    }),
    unit("mosque", "The large mosque, from the road to the port", |_, scene| {
        scene.start = before(scene.region, |_| Some(MOSQUE));
    }),
    unit("tailors", "The lanes behind the mosque: tailors and grilled meat", |_, scene| {
        scene.start = before(scene.region, |_| Some(TAILORS));
    }),
    unit("quarry", "The track between the rock and the machines", |_, scene| {
        scene.start = before(scene.region, |_| Some(PIT));
    }),
    unit("port", "Containers, and trucks that wait at the gate", |_, scene| {
        scene.start = named(scene.region, PlaceKind::Port);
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

/// The same place, or a road where this map has no ground there: the bike would fall for ever. A demo that
/// chose no place starts where a rider comes to such a map: at its first gate.
pub(super) fn on_the_ground(region: Region, start: Start) -> Start {
    let map = Map::of(region, street::SEED);
    if map.has_ground(start.at.x, start.at.y) {
        return start;
    }
    match map.gates.first().filter(|_| start == Start::default()) {
        Some(gate) => Start { at: gate.comes_in().into(), towards: gate.inwards.into() },
        None => on_the_street(&map, start.at),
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

/// On the road, before the one who washes bikes nearest to the middle of the map.
pub(super) fn beside_a_washer(region: Region) -> Start {
    /// From the middle of the drum to the bike, in metres.
    const AWAY: f32 = 5.0;
    let kept = clutter::clutter(&Map::of(region, street::SEED)).into_iter();
    let far = |it: &Kept| Vec2::from(it.area.middle()).length();
    let washers = kept.filter(|it| it.kind == Clutter::Wash);
    let nearest = washers.min_by(|one, other| far(one).total_cmp(&far(other)));
    nearest.map_or_else(Start::default, |it| {
        let front = Vec2::from(it.towards);
        Start { at: Vec2::from(it.area.middle()) + front * AWAY, towards: -front.perp() }
    })
}

/// Beside the tables of the bar that is nearest to the middle of the map.
fn before_a_bar(region: Region) -> Start {
    let bars = Map::of(region, street::SEED)
        .buildings()
        .into_iter()
        .filter(|it| it.kind == BuildingKind::Terrace);
    let away = |bar: &Building| Vec2::from(bar.area.middle()).length();
    let nearest = bars.min_by(|one, other| away(one).total_cmp(&away(other)));
    nearest.map_or_else(Start::default, |bar| {
        let front = Vec2::from(bar.towards);
        let from = front * BEFORE_A_BAR.0 + front.perp() * BEFORE_A_BAR.1;
        Start { at: Vec2::from(bar.area.middle()) + from, towards: -from.normalize() }
    })
}

/// On the avenue before the gate of the lycée.
pub(super) fn at_the_lycee(region: Region) -> Start {
    before(region, |_| Some((892.0, -71.9)))
}

/// In front of the first building of this kind with the first look, with its door ahead.
fn at_the_gate(region: Region, kind: BuildingKind) -> Start {
    /// How far from its front, in metres.
    const AWAY: f32 = 4.0;
    let buildings = Map::of(region, street::SEED).buildings();
    let building = buildings.iter().find(|it| it.kind == kind && it.variant.is_multiple_of(3));
    building.map_or_else(Start::default, |it| {
        let front = Vec2::from(it.towards).normalize_or(Vec2::Y);
        let at = Vec2::from(it.area.middle()) + front * (kind.size().1 / 2.0 + AWAY);
        Start { at, towards: -front }
    })
}

pub(super) fn before(region: Region, place: fn(&Map) -> Option<(f32, f32)>) -> Start {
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
