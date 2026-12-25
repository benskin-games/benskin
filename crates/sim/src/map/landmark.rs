//! The landmarks of the neighbourhoods around the centre: each one shows from far away, so that a
//! rider finds the way without the map.

use super::{Building, BuildingKind, Lot, PASSAGE, Place, PlaceKind};

/// Something that stands at a place.
struct Landmark {
    kind: BuildingKind,
    /// How far from the middle of the place it is.
    beside: (f32, f32),
    /// Which way it looks.
    towards: (f32, f32),
}

const fn at(kind: BuildingKind, beside: (f32, f32), towards: (f32, f32)) -> Landmark {
    Landmark { kind, beside, towards }
}

/// What stands at a place: its landmark first.
fn landmarks(place: PlaceKind) -> &'static [Landmark] {
    match place {
        PlaceKind::Market => const { &[at(BuildingKind::MarketHall, (26.0, -18.0), (0.0, 1.0))] },
        PlaceKind::BusStation => {
            const { &[at(BuildingKind::StationGate, (-22.0, -11.5), (0.0, 1.0))] }
        }
        PlaceKind::HousingEstate => {
            const { &[at(BuildingKind::WaterTower, (16.0, 16.0), (0.0, -1.0))] }
        }
        PlaceKind::Lowland => const { &[at(BuildingKind::ChiefHall, (20.0, -22.0), (-1.0, 0.0))] },
        // Along the road on the shore, with their backs to the sea.
        PlaceKind::FishingVillage => {
            const {
                &[
                    at(BuildingKind::Lighthouse, (-1.0, 11.5), (0.0, -1.0)),
                    at(BuildingKind::FishShelter, (11.0, 11.5), (0.0, -1.0)),
                    at(BuildingKind::BeachBar, (-13.5, 11.0), (0.0, -1.0)),
                    at(BuildingKind::Smokehouse, (22.5, 10.0), (0.0, -1.0)),
                ]
            }
        }
        // A place without a landmark yet.
        _ => &[],
    }
}

/// Puts each landmark at its place. It takes the place of the houses there, so that all others stay
/// where they are.
pub(super) fn raise(places: &[Place], buildings: &mut Vec<Building>) {
    for place in places {
        for &Landmark { kind, beside, towards } in landmarks(place.kind) {
            let (width, depth, height) = kind.size();
            let middle = (place.at.0 + beside.0, place.at.1 + beside.1);
            let area = Lot::around(middle, (width / 2.0, depth / 2.0), (towards.1, -towards.0));
            let around = area.grown(PASSAGE);
            buildings.retain(|it| !it.area.overlaps(around));
            buildings.push(Building { kind, area, height, towards, variant: 0 });
        }
    }
}
