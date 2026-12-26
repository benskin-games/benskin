//! The landmarks of the neighbourhoods around the centre: each one shows from far away, so that a
//! rider finds the way without the map.

use crate::{
    arena::Arena,
    layout::{self, Standing},
    region::Region,
};

use super::{Building, BuildingKind, Lot, Map, PASSAGE, Place, PlaceKind};

/// What stands at a place.
struct Landmark {
    kind: BuildingKind,
    /// How far from the middle of the place it is.
    beside: (f32, f32),
    /// Which way it looks.
    towards: (f32, f32),
}

fn landmark(region: Region, place: PlaceKind) -> Option<Landmark> {
    let (kind, beside, towards) = match place {
        // The round hall is in the large town only.
        PlaceKind::Market if region == Region::LargeTown => {
            (BuildingKind::MarketHall, (26.0, -18.0), (0.0, 1.0))
        }
        PlaceKind::BusStation => (BuildingKind::StationGate, (-22.0, -11.5), (0.0, 1.0)),
        PlaceKind::HousingEstate => (BuildingKind::WaterTower, (16.0, 16.0), (0.0, -1.0)),
        PlaceKind::Lowland => (BuildingKind::ChiefHall, (20.0, -22.0), (-1.0, 0.0)),
        PlaceKind::Hill => (BuildingKind::HillMast, (-15.0, 13.0), (0.371_390_7, -0.928_476_7)),
        PlaceKind::Ministries => (BuildingKind::MinistryTower, (19.0, 0.0), (-1.0, 0.0)),
        // A place without a landmark yet.
        _ => return None,
    };
    Some(Landmark { kind, beside, towards })
}

/// Puts each landmark at its place. It takes the place of the houses there, so that all others stay
/// where they are.
pub(super) fn raise(region: Region, places: &[Place], buildings: &mut Vec<Building>) {
    for place in places {
        let Some(Landmark { kind, beside, towards }) = landmark(region, place.kind) else {
            continue;
        };
        let middle = (place.at.0 + beside.0, place.at.1 + beside.1);
        put(kind, middle, towards, buildings);
    }
    // The stadium has many parts.
    if let Some(arena) = Arena::of(places) {
        arena.raise(buildings);
    }
}

/// Puts what the quarters have at one spot each.
pub(super) fn raise_the_standing(region: Region, buildings: &mut Vec<Building>) {
    for (number, Standing { kind, at, towards }) in layout::standing(region).enumerate() {
        put(kind, at, towards, buildings);
        // Small stands side by side sell different things.
        if let Some(new) = buildings.last_mut().filter(|it| it.kind == BuildingKind::Stall) {
            new.variant = u8::from(number % 3 == 1);
        }
    }
}

/// How far the open place before a church goes, in metres.
const BEFORE_A_CHURCH: f32 = 16.0;

/// The open places before the churches, where people meet. Nobody builds there.
pub(super) fn forecourts(region: Region) -> impl Iterator<Item = Lot> {
    let is_a_church =
        |it: &Standing| matches!(it.kind, BuildingKind::Cathedral | BuildingKind::RoundChurch);
    layout::standing(region).filter(is_a_church).map(|Standing { kind, at, towards }| {
        let (width, depth, _) = kind.size();
        let ahead = (depth + BEFORE_A_CHURCH) / 2.0;
        let middle = (at.0 + towards.0 * ahead, at.1 + towards.1 * ahead);
        Lot::around(middle, (width / 2.0, BEFORE_A_CHURCH / 2.0), (towards.1, -towards.0))
    })
}

/// In the forest, the house nearest to the middle of each group is the open hut where the men sit.
pub(super) fn open_the_huts(region: Region, buildings: &mut [Building]) {
    let kind = BuildingKind::OpenHut;
    let (width, depth, height) = kind.size();
    for &(x, z) in layout::hamlets(region) {
        let away = |it: &Building| it.area.distance(x, z);
        let houses = buildings.iter_mut().filter(|it| it.kind == BuildingKind::EarthHouse);
        let Some(house) = houses.min_by(|a, b| away(a).total_cmp(&away(b))) else { continue };
        let (ahead_x, ahead_z) = house.towards;
        let half = (width / 2.0, depth / 2.0);
        let area = Lot::around(house.area.middle(), half, (ahead_z, -ahead_x));
        *house = Building { kind, area, height, variant: 0, ..*house };
    }
}

fn put(kind: BuildingKind, middle: (f32, f32), towards: (f32, f32), buildings: &mut Vec<Building>) {
    let (width, depth, height) = kind.size();
    let area = Lot::around(middle, (width / 2.0, depth / 2.0), (towards.1, -towards.0));
    let around = area.grown(PASSAGE);
    buildings.retain(|it| !it.area.overlaps(around));
    buildings.push(Building { kind, area, height, towards, variant: 0 });
}

impl Map {
    /// The buildings that are always there.
    pub(super) fn landmarks(&self) -> Vec<Building> {
        let mut landmarks = Vec::new();
        for place in &self.places {
            if place.kind == PlaceKind::PoliceCheck {
                let kind = BuildingKind::PoliceHut;
                let (width, depth, height) = kind.size();
                // The players see its porch, and the bikes have room beside the road.
                let middle = (place.at.0 + 7.4 + depth / 2.0, place.at.1);
                let area = Lot::around(middle, (width / 2.0, depth / 2.0), (0.0, 1.0));
                landmarks.push(Building { kind, area, height, towards: (-1.0, 0.0), variant: 0 });
            }
        }
        landmarks
    }
}
