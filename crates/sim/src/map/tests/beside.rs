//! What stands beside the streets.

use super::*;
use crate::arena::Arena;
use crate::destination::has_a_door;
use crate::layout::{self, Standing};
use crate::scrapyards;

#[test]
fn buildings_leave_the_streets_and_each_other_free() {
    let map = map();
    let buildings = map.buildings();
    for (at, building) in buildings.iter().enumerate() {
        // Goods stand on the road, and a bike still passes between them.
        let goods = building.kind == BuildingKind::Goods;
        for street in map.streets.iter() {
            let free = if goods { 2.5 } else { HALF_WIDTH + 3.0 };
            assert!(!street.area(free).overlaps(building.area), "{building:?}");
        }
        for other in &buildings[at + 1..] {
            // The last piece of a wall lies partly in the piece before it.
            if building.kind == BuildingKind::YardWall && other.kind == building.kind {
                continue;
            }
            // The belt of the crusher ends high above the tower: the game checks the models.
            if [building.kind, other.kind]
                == [BuildingKind::StoneCrusher, BuildingKind::StoneScreen]
            {
                continue;
            }
            assert!(!building.area.overlaps(other.area), "{building:?} in {other:?}");
        }
    }
    let landmarks = |kind| buildings.iter().filter(|it| it.kind == kind).count();
    assert_eq!(landmarks(BuildingKind::PoliceHut), 1);
    assert_eq!(landmarks(BuildingKind::Monument), 1);
}

#[test]
fn a_bike_reaches_the_kiosk_and_the_workshop_from_the_main_street() {
    let map = map();
    for (x, z) in [KIOSK, WORKSHOP] {
        assert!(map.has_ground(x, z));
        for street in &map.streets {
            assert!(!street.area(HALF_WIDTH + 3.0).contains(x, z), "on the road at {x}, {z}");
        }
        let way = Area::around((x / 2.0, z), (x.abs() / 2.0, 3.0));
        let in_the_way = map.buildings().into_iter().find(|it| it.area.overlaps(way));
        assert_eq!(in_the_way, None);
    }
}

#[test]
fn houses_stand_close_in_the_quarters_and_are_rare_on_the_open_roads() {
    let map = map();
    let buildings = map.buildings();
    let houses = |of: Life| {
        let streets: Vec<_> = map.streets.iter().filter(|it| it.life == of).collect();
        let beside = |it: &&Building| {
            let (x, z) = it.area.middle();
            let far = |street: &Street| {
                let place = street.locate(x, z);
                place.across.abs().max(place.beyond)
            };
            let nearest = map.streets.iter().min_by(|one, other| far(one).total_cmp(&far(other)));
            nearest.is_some_and(|it| it.life == of)
        };
        let long: f32 = streets.iter().map(|it| it.length()).sum();
        buildings.iter().filter(beside).count() as f32 / long * 100.0
    };
    let (old, open) = (houses(Life::OldHomes), houses(Life::OpenRoad));
    assert!(old > 8.0 && open < old / 2.0, "{old} houses on 100 m, and {open} on an open road");
}

#[test]
fn lamps_stand_beside_the_roads_and_leave_dark_streets() {
    let map = map();
    let lamps = map.lamps();
    for lamp in &lamps {
        let (x, z) = lamp.at;
        for street in &map.streets {
            let place = street.locate(x, z);
            let on_the_road = place.beyond == 0.0 && place.across.abs() < HALF_WIDTH + 1.0;
            assert!(!on_the_road, "a lamp stands on the road at {x}, {z}");
        }
        let inside = |it: &Building| it.area.contains(x, z);
        assert!(!map.buildings().iter().any(inside), "a lamp stands in a house at {x}, {z}");
    }
    let near = |x: f32, z: f32, reach: f32| {
        lamps.iter().filter(|it| (it.at.0 - x).hypot(it.at.1 - z) < reach).count()
    };
    assert!(near(0.0, -150.0, 15.0) >= 2 && near(74.0, -136.0, 60.0) >= 1);
    // The old quarter is dark.
    assert_eq!((near(-330.0, 34.0, 60.0), near(-268.0, -392.0, 60.0)), (0, 0));
}

#[test]
fn packed_streets_are_next_to_almost_empty_ones() {
    let map = map();
    let buildings = map.buildings();
    // Houses on each street that is long enough to have some, for each 100 metres.
    let beside = |street: &Street| {
        let area = street.area(18.0);
        let near = buildings.iter().filter(|it| it.area.overlaps(area));
        let houses = near.filter(|it| it.kind != BuildingKind::Goods).count();
        houses as f32 / street.length() * 100.0
    };
    let long = map.streets.iter().filter(|it| it.length() > 50.0);
    let each: Vec<f32> = long.map(beside).collect();
    let (packed, empty) =
        (each.iter().filter(|it| **it > 14.0), each.iter().filter(|it| **it < 4.0));
    let (packed, empty) = (packed.count(), empty.count());
    assert!(packed > 30 && empty > 10, "{packed} packed streets and {empty} empty ones");
    let kinds = |kind| buildings.iter().filter(|it| it.kind == kind).count();
    assert!(kinds(BuildingKind::TallBuilding) >= 3 && kinds(BuildingKind::Bank) >= 3);
    assert!(kinds(BuildingKind::Shop) >= 10 && kinds(BuildingKind::Bar) >= 5);
}

#[test]
fn every_kind_of_building_stands_on_some_map() {
    let all: Vec<_> =
        Region::ALL.into_iter().flat_map(|region| Map::of(region, 21).buildings()).collect();
    for kind in BuildingKind::ALL {
        assert!(all.iter().any(|it| it.kind == kind), "no {kind:?}");
    }
}

#[test]
fn every_building_looks_at_its_street() {
    let map = map();
    let arena = Arena::of(&map.places).unwrap().ground();
    let yards = scrapyards::yards(&map.places);
    for Building { kind, area, towards, .. } in map.buildings() {
        let (x, z) = area.middle();
        let (width, depth, _) = kind.size();
        assert_eq!(area.size(), (width, depth));
        let (ahead_x, ahead_z) = area.ahead();
        assert!((ahead_x * towards.0 + ahead_z * towards.1).abs() < 1e-5, "{kind:?} is turned");
        let near = (0..=20u8).any(|step| {
            let ahead = f32::from(step);
            let ahead = (x + ahead * towards.0, z + ahead * towards.1);
            map.streets.iter().any(|street| {
                let place = street.locate(ahead.0, ahead.1);
                // The last house of a lane reaches a little over its end.
                place.across.abs() < 1.0 && place.beyond < 7.0
            })
        });
        // What stands inside the stadium looks at the pitch, and its wall looks out.
        if arena.grown(1.0).contains(x, z) && kind != BuildingKind::StadiumGate {
            continue;
        }
        // The only crusher feeds the tower between it and the track, and looks the same way. The
        // test of its belt checks both.
        if kind == BuildingKind::StoneCrusher {
            continue;
        }
        // So it is in a scrapyard: only its gate and the fence beside that look at the lane.
        let is_in_a_yard = yards.iter().any(|it| it.ground().grown(1.5).overlaps(area));
        if is_in_a_yard && kind != BuildingKind::ScrapGate {
            continue;
        }
        // Nor do the rows of the port look at any: they stand square to its yard or its quay.
        let port = layout::quarters::inside_the_port();
        if let Some(inside) = port.iter().find(|it| !near && it.contains(x, z)) {
            let ahead = inside.ahead();
            let along = (ahead.0 * towards.0 + ahead.1 * towards.1).abs();
            assert!(!(1e-3..=0.999).contains(&along), "{kind:?} at {x}, {z} stands askew");
            assert!(!has_a_door(kind), "{kind:?} at {x}, {z} is behind the gate of the port");
            continue;
        }
        // A house with a veranda looks at the shortcut that goes through it.
        let looks_at_a_shortcut = kind == BuildingKind::Veranda
            && map.shortcuts.iter().any(|it| it.yard().contains(x, z) || it.yard().overlaps(area));
        assert!(near || looks_at_a_shortcut, "{kind:?} at {x}, {z} looks away");
    }
}

#[test]
fn objects_stand_beside_the_roads_and_not_in_each_other() {
    let map = map();
    let (objects, buildings, lamps) = (map.objects(), map.buildings(), map.lamps());
    for (at, object) in objects.iter().enumerate() {
        let (x, z) = object.at;
        assert!(map.has_ground(x, z));
        for street in &map.streets {
            assert!(!street.area(HALF_WIDTH + 1.0).contains(x, z), "{object:?} on a road");
        }
        let solid = object.solid().unwrap_or(Area::around(object.at, (0.1, 0.1)).into());
        assert!(buildings.iter().all(|it| !it.area.overlaps(solid)), "{object:?} in a house");
        // A soak ride got stuck between goods, a pole and a house.
        let mut goods = buildings.iter().filter(|it| it.kind == BuildingKind::Goods);
        assert!(
            object.solid().is_none() || goods.all(|it| it.area.distance(x, z) > 2.9),
            "{object:?} closes the way behind the goods"
        );
        let away = |other: (f32, f32)| (other.0 - x).hypot(other.1 - z);
        assert!(lamps.iter().all(|it| away(it.at) > 0.5));
        assert!(objects[at + 1..].iter().all(|it| away(it.at) > 0.5));
        for stop in [KIOSK, WORKSHOP] {
            assert!(Area::around(stop, AROUND_A_STOP).distance(x, z) > 0.0, "{object:?}");
        }
    }
    for kind in ObjectKind::ALL {
        assert!(objects.iter().any(|it| it.kind == kind), "no {kind:?}");
    }
}

#[test]
fn vehicles_stand_beside_the_roads_and_leave_a_way() {
    let map = map();
    let (vehicles, buildings) = (map.vehicles(), map.buildings());
    let (lamps, objects) = (map.lamps(), map.objects());
    let hundreds = map.streets.iter().map(Street::length).sum::<f32>() / 100.0;
    let each = vehicles.len() as f32 / hundreds;
    assert!((0.5..=1.5).contains(&each), "{each} vehicles on 100 m");
    for (at, vehicle) in vehicles.iter().enumerate() {
        let area = &vehicle.area;
        for street in &map.streets {
            assert!(!street.area(HALF_WIDTH).overlaps(area), "{vehicle:?} on a road");
        }
        let mut bumps = map.bumps.iter();
        assert!(bumps.all(|it| !area.overlaps(it.area(0.5))), "{vehicle:?} on a speed bump");
        let beside = area.grown(1.1);
        assert!(buildings.iter().all(|it| !it.area.overlaps(beside)), "{vehicle:?}");
        assert!(vehicles[at + 1..].iter().all(|it| !it.area.overlaps(beside)), "{vehicle:?}");
        assert!(lamps.iter().all(|it| !area.contains(it.at.0, it.at.1)), "{vehicle:?}");
        let mut solids = objects.iter().filter_map(Object::solid);
        assert!(solids.all(|it| !area.overlaps(it)), "{vehicle:?} against a pole");
        for stop in [KIOSK, WORKSHOP] {
            assert!(!area.overlaps(Area::around(stop, AROUND_A_STOP)), "{vehicle:?}");
        }
        // Its length lies along the way that it looks.
        let (length, width, _) = vehicle.kind.size();
        let ((along, across), (x, z)) = (area.size(), area.ahead());
        assert!((along - length).abs() < 1e-3 && (across - width).abs() < 1e-3);
        let turned = (vehicle.towards.0 * x + vehicle.towards.1 * z).abs();
        assert!((turned - 1.0).abs() < 1e-3, "{vehicle:?}");
    }
    for kind in VehicleKind::ALL {
        assert!(vehicles.iter().any(|it| it.kind == kind), "no {kind:?}");
    }
}

#[test]
fn most_drivers_park_with_the_traffic_on_the_right() {
    let map = map();
    let vehicles = map.vehicles();
    let keeps_right = |it: &&Vehicle| {
        let ((x, z), (ahead_x, ahead_z)) = (it.area.middle(), it.towards);
        // The point 4 to 10 metres to its left is on its road.
        map.streets.iter().any(|street| {
            (4..=10u8)
                .map(f32::from)
                .any(|left| street.area(1.0).contains(x + ahead_z * left, z - ahead_x * left))
        })
    };
    let right = vehicles.iter().filter(keeps_right).count();
    assert!(right * 10 >= vehicles.len() * 6 && right < vehicles.len(), "{right}");
}

#[test]
fn traders_make_only_their_own_streets_narrow() {
    let map = map();
    let goods: Vec<_> = map.buildings();
    let goods: Vec<_> = goods.iter().filter(|it| it.kind == BuildingKind::Goods).collect();
    assert!(goods.len() > 10, "{}", goods.len());
    for street in &map.streets {
        let road = street.area(HALF_WIDTH);
        if street.life == Life::Trade && street.length() > 60.0 {
            assert!(goods.iter().any(|it| road.overlaps(it.area)), "{street:?}");
        } else if street.life != Life::Trade {
            // Goods at a corner may reach into the next street, but never stand on it.
            let stands = |it: &&Building| road.contains(it.area.middle().0, it.area.middle().1);
            assert!(!goods.iter().any(stands), "{street:?}");
        }
    }
}

#[test]
fn each_neighbourhood_around_the_centre_has_its_landmark() {
    let map = map();
    let buildings = map.buildings();
    use BuildingKind::{ChiefHall, MarketHall, StationGate, WaterTower};
    for (place, landmark) in [
        (PlaceKind::Market, MarketHall),
        (PlaceKind::BusStation, StationGate),
        (PlaceKind::HousingEstate, WaterTower),
        (PlaceKind::Lowland, ChiefHall),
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
            assert!(buildings.iter().any(stands), "{region:?}: {kind:?}");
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
