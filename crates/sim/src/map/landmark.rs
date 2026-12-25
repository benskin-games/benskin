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

fn landmark(place: PlaceKind) -> Option<Landmark> {
    let (kind, beside, towards) = match place {
        PlaceKind::Market => (BuildingKind::MarketHall, (26.0, -18.0), (0.0, 1.0)),
        PlaceKind::BusStation => (BuildingKind::StationGate, (-22.0, -11.5), (0.0, 1.0)),
        PlaceKind::HousingEstate => (BuildingKind::WaterTower, (16.0, 16.0), (0.0, -1.0)),
        PlaceKind::Lowland => (BuildingKind::ChiefHall, (20.0, -22.0), (-1.0, 0.0)),
        PlaceKind::Ministries => (BuildingKind::MinistryTower, (19.0, 0.0), (-1.0, 0.0)),
        // A place without a landmark yet.
        _ => return None,
    };
    Some(Landmark { kind, beside, towards })
}

/// What else stands at a place, around its landmark.
fn around(place: PlaceKind) -> Vec<Landmark> {
    match place {
        // Its place is on the east side of the roundabout, where the tower stands.
        PlaceKind::Ministries => vec![
            Landmark { kind: BuildingKind::CarvedPoles, beside: (-20.0, 0.0), towards: (0.0, 1.0) },
            Landmark {
                kind: BuildingKind::CouncilHall,
                beside: (-20.0, 40.0),
                towards: (0.0, -1.0),
            },
            // A ministry that stands alone, among the houses in the west of the quarter. Nobody
            // cleans around it.
            Landmark {
                kind: BuildingKind::MinistryOffice,
                beside: (-281.0, -90.0),
                towards: (-1.0, 0.0),
            },
        ],
        _ => Vec::new(),
    }
}

/// Puts each landmark at its place. It takes the place of the houses there, so that all others stay
/// where they are.
pub(super) fn raise(places: &[Place], buildings: &mut Vec<Building>) {
    let all = places
        .iter()
        .flat_map(|it| landmark(it.kind).into_iter().chain(around(it.kind)).map(move |l| (it, l)));
    for (place, Landmark { kind, beside, towards }) in all {
        let (width, depth, height) = kind.size();
        let middle = (place.at.0 + beside.0, place.at.1 + beside.1);
        let area = Lot::around(middle, (width / 2.0, depth / 2.0), (towards.1, -towards.0));
        let taken = area.grown(PASSAGE);
        buildings.retain(|it| !it.area.overlaps(taken));
        buildings.push(Building { kind, area, height, towards, variant: 0 });
    }
}
