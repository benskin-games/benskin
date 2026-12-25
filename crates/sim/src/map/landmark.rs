//! The landmarks of the neighbourhoods around the centre: each one shows from far away, so that a
//! rider finds the way without the map.

use super::{Building, BuildingKind, Lot, PASSAGE, Place, PlaceKind};

/// What stands at a place.
struct Landmark {
    kind: BuildingKind,
    /// How far from the middle of the place it is.
    beside: (f32, f32),
    /// Which way it looks.
    towards: (f32, f32),
}

fn landmarks(place: PlaceKind) -> Vec<Landmark> {
    let all: &[(BuildingKind, (f32, f32), (f32, f32))] = match place {
        PlaceKind::Market => &[(BuildingKind::MarketHall, (26.0, -18.0), (0.0, 1.0))],
        PlaceKind::BusStation => &[(BuildingKind::StationGate, (-22.0, -11.5), (0.0, 1.0))],
        PlaceKind::HousingEstate => &[(BuildingKind::WaterTower, (16.0, 16.0), (0.0, -1.0))],
        PlaceKind::Lowland => &[(BuildingKind::ChiefHall, (20.0, -22.0), (-1.0, 0.0))],
        PlaceKind::University => &[
            (BuildingKind::Faculty, (-28.0, -17.5), (0.0, 1.0)),
            // Beside the boulevard. Behind it, a lawn leads to the faculty.
            (BuildingKind::CampusGate, (-39.0, 139.0), (0.0, 1.0)),
        ],
        // A place without a landmark yet.
        _ => &[],
    };
    all.iter().map(|&(kind, beside, towards)| Landmark { kind, beside, towards }).collect()
}

/// Puts each landmark at its place. It takes the place of the houses there, so that all others stay
/// where they are.
pub(super) fn raise(places: &[Place], buildings: &mut Vec<Building>) {
    let all = places
        .iter()
        .flat_map(|place| landmarks(place.kind).into_iter().map(move |it| (place, it)));
    for (place, Landmark { kind, beside, towards }) in all {
        let (width, depth, height) = kind.size();
        let middle = (place.at.0 + beside.0, place.at.1 + beside.1);
        let area = Lot::around(middle, (width / 2.0, depth / 2.0), (towards.1, -towards.0));
        let around = area.grown(PASSAGE);
        buildings.retain(|it| !it.area.overlaps(around));
        buildings.push(Building { kind, area, height, towards, variant: 0 });
    }
}
