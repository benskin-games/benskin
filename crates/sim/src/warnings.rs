//! What warns a driver of the road ahead: the road works, a bus that broke down, and signs.

use crate::{
    layout,
    map::{Object, ObjectKind, PARKED, Street, Vehicle, VehicleKind},
    region::Region,
};

/// From the start of the good road out to the middle of the bus that broke down there, in metres.
const BROKEN_BUS: f32 = 75.0;
/// From the middle of that bus to the branch that warns of it, in metres.
const WARNS_BEFORE: f32 = 13.0;
/// How far the sign of the road works is from the end of the street, in metres.
const SIGN_BEFORE_WORKS: f32 = 48.0;
/// The road works beside the heavy axis: how far each thing is from the end of the street and from
/// the middle of the road, in metres.
const WORKS: [(ObjectKind, f32, f32); 8] = [
    (ObjectKind::Barrier, 43.5, 6.6),
    (ObjectKind::TrafficCone, 40.0, 6.2),
    (ObjectKind::RoadDivider, 37.0, 6.4),
    (ObjectKind::RoadDivider, 34.0, 6.4),
    (ObjectKind::Drum, 32.2, 7.0),
    (ObjectKind::TrafficCone, 31.0, 6.2),
    (ObjectKind::Drum, 29.6, 6.4),
    (ObjectKind::Barrier, 27.5, 6.6),
];

/// The streets of a map where something warns the drivers, each one by one of its ends.
pub(crate) struct Warned {
    /// The end of the street with the road works. They need 50 metres of it.
    pub(crate) works: (f32, f32),
    /// The start of the good road where a bus broke down, behind a large sign.
    pub(crate) bus: (f32, f32),
    /// The start of a large road in a bad state.
    pub(crate) bad_road: (f32, f32),
}

impl Warned {
    fn has_the_bus(&self, street: &Street) -> bool {
        street.from == self.bus && street.quality > 0.5 && street.length() > BROKEN_BUS
    }
}

/// The bus that stands beside this street with a broken engine, on the good road out.
pub(crate) fn broken_bus(region: Region, street: &Street) -> Option<Vehicle> {
    let is_there = layout::warned(region)?.has_the_bus(street);
    is_there.then(|| street.vehicle(VehicleKind::Bus, 1.0, BROKEN_BUS, true))
}

/// What warns beside this street, on the right of those who come from its start: they see the front
/// of the signs.
pub(crate) fn beside(region: Region, street: &Street) -> Vec<Object> {
    let mut objects = Vec::new();
    let Some(warned) = layout::warned(region) else { return objects };
    let facing_the_road = street.towards(1.0);
    let facing_the_drivers = (-street.ahead().0, -street.ahead().1);
    let mut add = |kind, along, across, towards| {
        objects.push(Object { kind, at: street.place(1.0, along, across), towards });
    };
    if street.to == warned.works {
        for (kind, before, across) in WORKS {
            let is_across = kind == ObjectKind::Barrier;
            let towards = if is_across { facing_the_drivers } else { facing_the_road };
            add(kind, street.length() - before, across, towards);
        }
        let sign = street.length() - SIGN_BEFORE_WORKS;
        add(ObjectKind::RoadSign, sign, 6.6, facing_the_drivers);
    }
    if warned.has_the_bus(street) {
        add(ObjectKind::Billboard, 30.0, 14.0, facing_the_drivers);
        add(ObjectKind::Branch, BROKEN_BUS - WARNS_BEFORE, PARKED.0, facing_the_road);
    }
    if street.from == warned.bad_road && street.quality < 0.5 {
        add(ObjectKind::RoadSign, 4.0, 6.6, facing_the_drivers);
    }
    objects
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Map;

    fn map() -> Map {
        Map::first(21)
    }

    #[test]
    fn a_branch_warns_those_who_drive_up_to_the_broken_bus() {
        let map = map();
        let vehicles = map.vehicles();
        let mut buses = vehicles.iter().filter(|it| it.kind == VehicleKind::Bus);
        let bus = buses.next().expect("a bus");
        assert!(buses.next().is_none());
        let objects = map.objects();
        let branch = objects.iter().find(|it| it.kind == ObjectKind::Branch).expect("a branch");
        let (x, z) = bus.area.middle();
        let ahead = (branch.at.0 - x) * bus.towards.0 + (branch.at.1 - z) * bus.towards.1;
        assert!((-20.0..-8.0).contains(&ahead), "the branch is {ahead} m ahead");
    }

    #[test]
    fn the_road_works_are_whole() {
        let map = map();
        let objects = map.objects();
        for (kind, least) in
            WORKS.map(|(kind, ..)| (kind, WORKS.iter().filter(move |it| it.0 == kind)))
        {
            let found: Vec<_> = objects.iter().filter(|it| it.kind == kind).collect();
            assert_eq!(found.len(), least.count(), "{kind:?}");
            let far = |it: &&Object| (it.at.0 - found[0].at.0).abs() > 40.0;
            assert!(!found.iter().any(far), "{kind:?} stands alone");
        }
    }
}
