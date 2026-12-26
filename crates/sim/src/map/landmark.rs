//! What always stands at one spot: the hut of the police, the stadium, and what the parts of a town put
//! at a spot of their own.

use crate::{
    arena::Arena,
    layout::{self, Standing},
    region::Region,
};

use super::{Building, BuildingKind, Lot, Map, PASSAGE, Place, PlaceKind, Street};

/// Builds the stadium, on a map that has one. It has many parts.
pub(super) fn raise(places: &[Place], buildings: &mut Vec<Building>) {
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
    /// The direction of the street through a place, towards the highest `z`.
    fn ahead_at(&self, at: (f32, f32)) -> (f32, f32) {
        let street = self.streets.iter().find(|street| street.passes(at));
        let (x, z) = street.map_or((0.0, 1.0), Street::ahead);
        if z < 0.0 { (-x, -z) } else { (x, z) }
    }

    /// The buildings that are always there.
    pub(super) fn landmarks(&self) -> Vec<Building> {
        let mut landmarks = Vec::new();
        for place in &self.places {
            if place.kind == PlaceKind::PoliceCheck {
                let kind = BuildingKind::PoliceHut;
                let (width, depth, height) = kind.size();
                // The players see its porch, and the bikes have room beside the road.
                let (x, z) = self.ahead_at(place.at);
                let away = 7.4 + depth / 2.0;
                let middle = (place.at.0 + z * away, place.at.1 - x * away);
                let area = Lot::around(middle, (width / 2.0, depth / 2.0), (x, z));
                landmarks.push(Building { kind, area, height, towards: (-z, x), variant: 0 });
            }
        }
        landmarks
    }
}
