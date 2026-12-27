//! What always stands at one spot: the hut of the police, the stadium, and what the parts of a town put
//! at a spot of their own.

use crate::{
    arena::Arena,
    layout::{self, Standing},
    region::Region,
    scrapyards,
};

use super::{Building, BuildingKind, Lot, Map, PASSAGE, Place, PlaceKind, Street};

/// Builds the stadium and the scrapyards, on a map that has them. They have many parts.
pub(super) fn raise(places: &[Place], buildings: &mut Vec<Building>) {
    if let Some(arena) = Arena::of(places) {
        arena.raise(buildings);
    }
    for yard in scrapyards::yards(places) {
        yard.raise(buildings);
    }
}

/// Whether something here that needs this much room leaves the stadium, the scrapyards and the ways to
/// them free.
pub(super) fn leaves_a_way(places: &[Place], at: (f32, f32), room: f32) -> bool {
    Arena::of(places).is_none_or(|it| it.leaves_a_way(at, room))
        && scrapyards::yards(places).iter().all(|it| it.leaves_a_way(at, room))
}

/// Puts what the quarters have at one spot each. These may stand wall to wall, as a covered way does
/// between two houses. Those of one kind take turns with its looks.
pub(super) fn raise_the_standing(region: Region, buildings: &mut Vec<Building>) {
    let mut standing: Vec<Building> = Vec::new();
    for (number, Standing { kind, at, towards }) in layout::standing(region).enumerate() {
        let variant = if kind == BuildingKind::Stall {
            // Small stands side by side sell different things.
            u8::from(number % 3 == 1)
        } else {
            standing.iter().filter(|it| it.kind == kind).count() as u8
        };
        standing.push(Building { variant, ..building(kind, at, towards) });
    }
    let around = standing.iter().map(|it| it.area.grown(PASSAGE));
    // The goods of a trader would close the way to a counter.
    let around: Vec<_> = around.chain(forecourts(region)).collect();
    buildings.retain(|it| !around.iter().any(|&area| it.area.overlaps(area)));
    buildings.extend(standing);
}

/// How far the open place before a church goes, and that before a repair shop, in metres.
const BEFORE_A_CHURCH: f32 = 16.0;
const BEFORE_A_REPAIR_SHOP: f32 = 4.0;

/// The open places before the churches, where people meet, and those before the repair shops, where the
/// bikes stand. Nobody builds there.
pub(super) fn forecourts(region: Region) -> impl Iterator<Item = Lot> {
    layout::standing(region).filter_map(|Standing { kind, at, towards }| {
        let deep = match kind {
            BuildingKind::Cathedral | BuildingKind::RoundChurch => BEFORE_A_CHURCH,
            BuildingKind::RepairShop => BEFORE_A_REPAIR_SHOP,
            _ => return None,
        };
        let (width, depth, _) = kind.size();
        let ahead = (depth + deep) / 2.0;
        let middle = (at.0 + towards.0 * ahead, at.1 + towards.1 * ahead);
        Some(Lot::around(middle, (width / 2.0, deep / 2.0), (towards.1, -towards.0)))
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

fn building(kind: BuildingKind, middle: (f32, f32), towards: (f32, f32)) -> Building {
    let (width, depth, height) = kind.size();
    let area = Lot::around(middle, (width / 2.0, depth / 2.0), (towards.1, -towards.0));
    Building { kind, area, height, towards, variant: 0 }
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
