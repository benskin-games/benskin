use super::*;
use crate::{
    map::{Building, BuildingKind, Map},
    relief::Relief,
    soil::Soil,
};

#[test]
fn the_back_of_a_quay_is_on_land_and_its_ship_is_afloat() {
    let map = Map::first(21);
    let waters = &map.waters;
    let ground = Relief::of(&map);
    assert_eq!(waters.quays.len(), 1);
    for quay in &waters.quays {
        let ((west, back), (east, front)) = (quay.area.low, quay.area.high);
        for step in 0..=10_u8 {
            let x = west + (east - west) * f32::from(step) / 10.0;
            assert_eq!(waters.bed(x, back - 0.6), 0.0, "water behind the quay at {x}");
            assert!(waters.depth(x, front) > 0.5, "no water in front of the quay at {x}");
            assert_eq!(ground.height(x, front - 1.0), Quay::HEIGHT);
        }
        assert!(waters.is_worked_on(west, back - 30.0) && !waters.is_worked_on(west, back - 50.0));
        let ship = quay.ship();
        for (x, z) in ship.corners() {
            assert!(waters.depth(x, z) > 0.6 && !waters.has_a_quay_at(x, z), "{x}, {z}");
        }
    }
}

#[test]
fn the_crane_stands_on_the_quay_beside_the_ship() {
    let map = Map::first(21);
    let is_crane = |it: &&Building| it.kind == BuildingKind::QuayCrane;
    let buildings = map.buildings();
    let crane = buildings.iter().find(is_crane).expect("the port has a crane");
    let (x, z) = crane.area.middle();
    assert!(map.waters.has_a_quay_at(x, z));
    let quay = map.waters.quays[0];
    assert!(crane.area.overlaps(quay.ship()), "its arm does not reach the ship");
    let bars = buildings.iter().filter(|it| it.kind == BuildingKind::BeachTerrace);
    assert_eq!(bars.count(), 2);
}

#[test]
fn the_beach_of_the_port_is_pale_sand() {
    let map = Map::first(21);
    let soils = map.soils();
    let sand = soils.kinds().into_iter().position(|it| it == Soil::PaleSand).unwrap();
    for &(x, z) in map.waters.shore().iter().filter(|it| it.0 > 800.0 && map.has_ground(it.0, it.1))
    {
        let shares = soils.shares(x, z);
        assert!(shares[sand] > 0.9, "{shares:?} at {x}, {z}");
    }
}
