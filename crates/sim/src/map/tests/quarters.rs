//! What each quarter puts where it wants.

use super::*;
use crate::layout::{self, Standing};

#[test]
fn each_neighbourhood_around_the_centre_has_its_landmark() {
    let map = map();
    let buildings = map.buildings();
    use BuildingKind::{
        ChiefHall, Faculty, HillMast, Lighthouse, MarketHall, PowerStation, StationGate, WaterTower,
    };
    for (place, landmark) in [
        (PlaceKind::Market, MarketHall),
        (PlaceKind::BusStation, StationGate),
        (PlaceKind::HousingEstate, WaterTower),
        (PlaceKind::Lowland, ChiefHall),
        (PlaceKind::Factories, PowerStation),
        (PlaceKind::Hill, HillMast),
        (PlaceKind::FishingVillage, Lighthouse),
        (PlaceKind::University, Faculty),
    ] {
        let place = map.places.iter().find(|it| it.kind == place).unwrap();
        let mut found = buildings.iter().filter(|it| it.kind == landmark);
        let (at, height) = found.next().map(|it| (it.area.middle(), it.height)).unwrap();
        assert!(found.next().is_none(), "two of {landmark:?}");
        assert!(apart(place.at, at) < 35.0 && height > 14.0, "{landmark:?} at {at:?}");
    }
}

#[test]
fn a_quarter_puts_its_own_buildings_and_fields_where_it_wants() {
    let map = map();
    let buildings = map.buildings();
    for Standing { kind, at, .. } in layout::standing(map.region) {
        assert!(buildings.iter().any(|it| it.kind == kind && it.area.middle() == at), "{kind:?}");
    }
    let objects = map.objects();
    let (grown, planted) = (
        layout::plants(map.region).filter(|plant| objects.contains(plant)).count(),
        layout::plants(map.region).count(),
    );
    assert!(planted > 0 && grown * 2 > planted, "{grown} of {planted} plants have room");
}

#[test]
fn the_belt_of_the_crusher_ends_above_the_tower_that_sorts() {
    let buildings = map().buildings();
    // Other tests leave this one pair out, so there is no second one.
    let find = |kind| {
        let mut all = buildings.iter().filter(|it| it.kind == kind);
        let first = all.next().unwrap();
        assert!(all.next().is_none(), "a second {kind:?}");
        first
    };
    let (crusher, tower) = (find(BuildingKind::StoneCrusher), find(BuildingKind::StoneScreen));
    assert_eq!(crusher.towards, tower.towards);
    let ((x, z), (ahead_x, ahead_z)) = (crusher.area.middle(), crusher.towards);
    let (dx, dz) = (tower.area.middle().0 - x, tower.area.middle().1 - z);
    let (aside, ahead) = (dx * ahead_z - dz * ahead_x, dx * ahead_x + dz * ahead_z);
    // Where the two models meet in `benskin-assets`.
    assert!((aside - 15.1).abs() < 0.05 && (ahead - 11.96).abs() < 0.05, "{aside}, {ahead}");
}

#[test]
fn each_map_has_its_own_buildings_and_no_quarter_of_the_large_town() {
    let quarters: Vec<_> = layout::standing(Region::LargeTown).map(|it| (it.kind, it.at)).collect();
    for region in Region::ALL.into_iter().filter(|it| *it != Region::LargeTown) {
        let map = Map::of(region, 21);
        let buildings = map.buildings();
        for Standing { kind, at, .. } in layout::standing(region) {
            let stands = |it: &Building| it.kind == kind && it.area.middle() == at;
            let built = buildings.iter().find(|it| stands(it)).map(|it| it.area);
            let Some(area) = built else { panic!("{region:?}: {kind:?} has no room at {at:?}") };
            let on_a_road = map.streets.iter().find(|it| it.area(HALF_WIDTH + 2.0).overlaps(area));
            assert!(on_a_road.is_none(), "{region:?}: {kind:?} at {at:?} on {on_a_road:?}");
            let is_near = |it: &Street| it.area(20.0).contains(at.0, at.1);
            assert!(map.streets.iter().any(is_near), "{region:?}: {kind:?} is far from a street");
            assert!(!quarters.contains(&(kind, at)), "{region:?}: {kind:?}");
        }
        // The round hall belongs to the market of the large town.
        assert!(buildings.iter().all(|it| it.kind != BuildingKind::MarketHall), "{region:?}");
    }
}

#[test]
fn the_covered_way_of_the_hospital_joins_its_wards_and_the_yard_behind_the_gate_is_free() {
    let buildings = map().buildings();
    let of = |kind| buildings.iter().filter(move |it| it.kind == kind);
    let way = of(BuildingKind::Walkway).next().unwrap().area.grown(0.3);
    assert_eq!(of(BuildingKind::Ward).filter(|it| it.area.overlaps(way)).count(), 2);
    let gate = of(BuildingKind::HospitalGate).next().unwrap();
    let ((x, z), (out_x, out_z)) = (gate.area.middle(), gate.towards);
    let yard = Lot::around((x - 11.0 * out_x, z - 11.0 * out_z), (9.0, 8.0), (-out_z, out_x));
    assert!(buildings.iter().all(|it| !it.area.overlaps(yard)));
}

#[test]
fn nobody_parks_in_the_way_of_an_ambulance_or_of_the_pupils() {
    let map = map();
    use BuildingKind::{Classrooms, Emergency, Hospital, HospitalGate, Lycee, LyceeGate};
    for kind in [Classrooms, Emergency, Hospital, HospitalGate, Lycee, LyceeGate] {
        let house = map.buildings().into_iter().find(|it| it.kind == kind);
        let around = house.unwrap().area.grown(12.0);
        assert!(map.vehicles().iter().all(|it| !it.area.overlaps(around)), "{kind:?}");
    }
}

#[test]
fn the_port_is_dense_and_a_truck_gets_from_its_gate_through_the_yard() {
    let map = map();
    let buildings = map.buildings();
    let port = map.places.iter().find(|it| it.kind == PlaceKind::Port).unwrap();
    let kinds = |kind| buildings.iter().filter(|it| it.kind == kind).count();
    assert!(kinds(BuildingKind::Containers) >= 50, "{}", kinds(BuildingKind::Containers));
    let near_the_gate = |it: &&Building| apart(port.at, it.area.middle()) < 100.0;
    let trucks = buildings.iter().filter(|it| it.kind == BuildingKind::PortTruck);
    assert!(trucks.filter(near_the_gate).count() >= 5);
    assert!(kinds(BuildingKind::DockerBar) >= 4);
    // The open lane is on the right of those who look out of the gate.
    let gate = buildings.iter().find(|it| it.kind == BuildingKind::PortGate).unwrap();
    let ((x, z), (out_x, out_z)) = (gate.area.middle(), gate.towards);
    let (right, back) = ((-out_z, out_x), gate.area.size().1 / 2.0 + 40.0);
    let middle = (x - back * out_x + 4.2 * right.0, z - back * out_z + 4.2 * right.1);
    let lane = Lot::around(middle, (2.6, 40.0), right);
    let in_the_way = buildings.iter().find(|it| it.area.overlaps(lane));
    assert_eq!(in_the_way, None);
}
