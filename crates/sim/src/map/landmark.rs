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
        // Its arm reaches over the ships. It stands on the quay, away from the gate.
        PlaceKind::Port => (BuildingKind::QuayCrane, (-180.0, 299.0), (0.0, 1.0)),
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

/// Puts what the quarters have at one spot each. Those of one kind take turns with its looks.
pub(super) fn raise_the_standing(region: Region, buildings: &mut Vec<Building>) {
    let mut put_before: Vec<BuildingKind> = Vec::new();
    for Standing { kind, at, towards } in layout::standing(region) {
        put(kind, at, towards, buildings);
        if let Some(new) = buildings.last_mut() {
            new.variant = put_before.iter().filter(|it| **it == kind).count() as u8;
        }
        put_before.push(kind);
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
