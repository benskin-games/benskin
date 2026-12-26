//! What stands around the houses, wherever those stand: the washing, the pots, and the monument at
//! the crossroads.

use crate::map::{Building, BuildingKind, Lot, Object, ObjectKind, PASSAGE, Place, PlaceKind};

/// From the middle of the crossroads to the monument: on the corner across from the kiosk.
const MONUMENT: (f32, f32) = (-16.5, 15.0);
/// One house in so many has washing on a line, this far from its side wall, in metres.
const WASHING: (usize, f32) = (3, 0.7);
/// One kitchen, or one house of the forest, in so many cooks outside, this far in front of it, in metres.
const POTS: (usize, f32) = (2, 0.75);

/// The washing beside some houses, and the pots in front of some kitchens and houses. They follow the
/// buildings, wherever those stand.
pub(crate) fn chores(buildings: &[Building]) -> impl Iterator<Item = Object> {
    let every =
        |kind, number: usize| buildings.iter().filter(move |it| it.kind == kind).step_by(number);
    let beside = |it: &Building, along: f32, ahead: f32| {
        let ((x, z), (ahead_x, ahead_z)) = (it.area.middle(), it.towards);
        (x + ahead_x * ahead + ahead_z * along, z + ahead_z * ahead - ahead_x * along)
    };
    let homes = [BuildingKind::House, BuildingKind::EarthHouse];
    let lines = homes.into_iter().flat_map(move |kind| every(kind, WASHING.0)).map(move |it| {
        let (width, depth, _) = it.kind.size();
        // It hangs along the side wall, so that a rider sees the clothes from the street.
        let at = beside(it, width / 2.0 + WASHING.1, depth / 2.0 - ObjectKind::WashingLine.room());
        let towards = (it.towards.1, -it.towards.0);
        Object { kind: ObjectKind::WashingLine, at, towards }
    });
    // How far along the front, so that nobody cooks before a door.
    let cooks = [(BuildingKind::Kitchen, 1.0), (BuildingKind::EarthHouse, -2.2)];
    let pots = cooks
        .into_iter()
        .flat_map(move |(kind, along)| every(kind, POTS.0).map(move |it| (it, along)));
    let pots = pots.map(move |(it, along)| {
        let at = beside(it, along, it.kind.size().1 / 2.0 + POTS.1);
        Object { kind: ObjectKind::CookingPot, at, towards: it.towards }
    });
    lines.chain(pots)
}

/// Puts the monument on its corner. It takes the place of the houses there, so that all others stay
/// where they are.
pub(crate) fn raise_the_monuments(places: &[Place], buildings: &mut Vec<Building>) {
    let kind = BuildingKind::Monument;
    let (width, depth, height) = kind.size();
    for place in places.iter().filter(|it| it.kind == PlaceKind::Crossroads) {
        let (x, z) = MONUMENT;
        let middle = (place.at.0 + x, place.at.1 + z);
        // It looks at the main street.
        let area = Lot::around(middle, (width / 2.0, depth / 2.0), (0.0, 1.0));
        let around = area.grown(PASSAGE);
        buildings.retain(|it| !it.area.overlaps(around));
        buildings.push(Building { kind, area, height, towards: (-x.signum(), 0.0), variant: 0 });
    }
}
