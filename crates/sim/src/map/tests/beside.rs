//! What stands beside the streets.

use super::*;
use crate::arena::Arena;
use crate::layout::{self, Standing};
use crate::region::RegionKind;

#[test]
fn buildings_leave_the_streets_and_each_other_free() {
    let map = map();
    let buildings = map.buildings();
    for (at, building) in buildings.iter().enumerate() {
        // Goods stand on the road, and a bike still passes between them.
        let goods = building.kind == BuildingKind::Goods;
        for street in map.streets.iter() {
            let free = if goods { 2.5 } else { HALF_WIDTH + 3.0 };
            assert!(!street.area(free).overlaps(building.area), "{building:?} on {street:?}");
        }
        for other in &buildings[at + 1..] {
            // The last piece of a wall lies partly in the piece before it.
            if building.kind == BuildingKind::YardWall && other.kind == building.kind {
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
fn houses_fill_most_of_the_two_sides_of_a_lived_in_street() {
    for region in Region::ALL.into_iter().filter(|it| it.kind() == RegionKind::Town) {
        let map = Map::of(region, 21);
        let buildings = map.buildings();
        for (life, least) in [(Life::Homes, 0.65), (Life::OldHomes, 0.65), (Life::Trade, 0.6)] {
            let (mut built, mut free) = (0, 0);
            for street in map.streets.iter().filter(|it| it.life == life) {
                let near = |it: &&Building| it.area.overlaps(street.area(20.0));
                let near: Vec<_> = buildings.iter().filter(near).collect();
                for step in 0..(street.length() as u16) {
                    for side in [-1.0, 1.0] {
                        let at = |across| street.place(side, f32::from(step), across);
                        let (x, z) = at(street.setback() + 1.5);
                        let others = map.streets.iter().filter(|it| *it != street);
                        // What a builder put at one spot, such as the roof of a market, keeps
                        // houses away.
                        let keeps_away = |it: &&Building| {
                            !it.kind.has_neighbours()
                                && it.kind != BuildingKind::Goods
                                && it.area.distance(x, z) < 8.0
                        };
                        let is_a_lot = map.is_in_a_zone(x, z)
                            && !near.iter().any(keeps_away)
                            && !others.map(|it| it.area(it.setback())).any(|it| it.contains(x, z));
                        if is_a_lot && near.iter().any(|it| it.area.contains(x, z)) {
                            built += 1;
                        } else if is_a_lot {
                            free += 1;
                        }
                    }
                }
            }
            let share = built as f32 / (built + free).max(1) as f32;
            assert!(built + free == 0 || share > least, "{region:?}, {life:?}: {share}");
        }
    }
}

#[test]
fn no_way_between_two_houses_is_just_too_narrow_for_a_bike() {
    let map = map();
    let buildings: Vec<_> = map.buildings();
    // The builder of a quarter chose the places of the others.
    let is_in_a_row = |it: &Building| {
        use BuildingKind::{
            Bank, Bar, House, Kitchen, Rooms, Shop, TallBuilding, TwoStorey, Villa,
        };
        let kinds = [Bank, Bar, House, Kitchen, Rooms, Shop, TallBuilding, TwoStorey, Villa];
        kinds.contains(&it.kind)
    };
    let houses: Vec<_> = buildings.into_iter().filter(is_in_a_row).collect();
    let mut close = 0;
    for (at, house) in houses.iter().enumerate() {
        // Neither a wall that they share nor a passage: a bike would get caught there.
        let catches = |other: &&Building| {
            let is_close = house.area.grown(0.7).overlaps(other.area)
                || other.area.grown(0.7).overlaps(house.area);
            close += usize::from(is_close);
            let reach = PASSAGE - 0.1;
            !is_close
                && house.area.grown(reach).overlaps(other.area)
                && other.area.grown(reach).overlaps(house.area)
        };
        let caught: Vec<_> = houses[at + 1..].iter().filter(catches).collect();
        assert!(caught.is_empty(), "{house:?} and {caught:?}");
    }
    assert!(close > 100, "{close} pairs of houses stand against each other");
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
        // Neither goods nor the pieces of a wall are buildings.
        let is_a_part =
            |it: &Building| matches!(it.kind, BuildingKind::Goods | BuildingKind::YardWall);
        near.filter(|it| !is_a_part(it)).count() as f32 / street.length() * 100.0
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
    for Building { kind, area, towards, .. } in map.buildings() {
        let (x, z) = area.middle();
        let (width, depth, _) = kind.size();
        assert_eq!(area.size(), (width, depth));
        let (ahead_x, ahead_z) = area.ahead();
        assert!((ahead_x * towards.0 + ahead_z * towards.1).abs() < 1e-5, "{kind:?} is turned");
        let near = (0..=26u8).any(|step| {
            let ahead = f32::from(step);
            let ahead = (x + ahead * towards.0, z + ahead * towards.1);
            map.streets.iter().any(|street| {
                let place = street.locate(ahead.0, ahead.1);
                // The last house of a lane reaches a little over its end, and its yard further.
                let beyond = if kind == BuildingKind::YardWall { 14.0 } else { 7.0 };
                place.across.abs() < 1.0 && place.beyond < beyond
            })
        });
        // What stands inside the stadium looks at the pitch, and its wall looks out.
        if arena.grown(1.0).contains(x, z) && kind != BuildingKind::StadiumGate {
            continue;
        }
        // A house with a veranda looks at the shortcut that goes through it, and walls lead to it.
        let looks_at_a_shortcut = map.shortcuts.iter().any(|it| match kind {
            BuildingKind::Veranda => it.yard().contains(x, z) || it.yard().overlaps(area),
            BuildingKind::YardWall => it.way().area(18.0).contains(x, z),
            _ => false,
        });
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
    assert!((1.5..=3.5).contains(&each), "{each} vehicles on 100 m");
    for (at, vehicle) in vehicles.iter().enumerate() {
        let area = &vehicle.area;
        for street in &map.streets {
            assert!(!street.area(HALF_WIDTH).overlaps(area), "{vehicle:?} on a road");
        }
        let mut bumps = map.bumps.iter();
        assert!(bumps.all(|it| !area.overlaps(it.area(0.5))), "{vehicle:?} on a speed bump");
        let beside = area.grown(1.1);
        let close = buildings.iter().find(|it| it.area.overlaps(beside));
        assert_eq!(close, None, "beside {vehicle:?}");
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
    use BuildingKind::{ChiefHall, HillMast, Lighthouse, MarketHall, StationGate, WaterTower};
    for (place, landmark) in [
        (PlaceKind::Market, MarketHall),
        (PlaceKind::BusStation, StationGate),
        (PlaceKind::HousingEstate, WaterTower),
        (PlaceKind::Lowland, ChiefHall),
        (PlaceKind::Hill, HillMast),
        (PlaceKind::FishingVillage, Lighthouse),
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
