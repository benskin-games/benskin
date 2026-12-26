use super::*;
use crate::region::{Region, RegionKind};

/// The seeds of three games: the houses around a shop are others in each.
const SEEDS: [u32; 3] = [21, 1, 7];

/// The large town, the other towns, and the roads.
fn maps(seed: u32) -> impl Iterator<Item = Map> {
    let with_a_shop = Region::ALL.into_iter().filter(|it| it.kind() != RegionKind::Village);
    with_a_shop.map(move |region| Map::of(region, seed))
}

fn shops(map: &Map) -> Vec<Building> {
    let mut buildings = map.buildings();
    buildings.retain(|it| it.kind == BuildingKind::RepairShop);
    buildings
}

/// How far the nearest shop is from points all along the streets of a map, in metres.
fn ways(map: &Map) -> Vec<f32> {
    let along = |street: &Street| street.each(20.0).map(|(_, along)| along).collect::<Vec<_>>();
    let points =
        map.streets.iter().flat_map(|it| along(it).into_iter().map(|at| it.point(at, 0.0)));
    points
        .map(|(x, z)| {
            let (to_x, to_z) = map.nearest_repair_shop(x, z).unwrap();
            (to_x - x).hypot(to_z - z)
        })
        .collect()
}

#[test]
fn a_repair_shop_is_never_far_in_the_large_town() {
    let ways = ways(&map());
    let farthest = ways.iter().copied().fold(0.0, f32::max);
    let mean = ways.iter().sum::<f32>() / ways.len() as f32;
    assert!(farthest < 550.0 && mean < 250.0, "{farthest} m at most, {mean} m on average");
}

#[test]
fn every_town_and_every_road_has_several_repair_shops() {
    for map in maps(21) {
        let far = ways(&map).into_iter().fold(0.0, f32::max);
        assert!(map.repair_shops().count() >= 3, "{:?}", map.region);
        assert!(far < 1_100.0, "{:?}: {far} m to a shop", map.region);
    }
    assert_eq!(Map::of(Region::ForestVillage, 21).repair_shops().count(), 0);
}

#[test]
fn every_repair_shop_stands_beside_a_street_with_a_free_way_to_its_counter() {
    let mut closed = Vec::new();
    for map in SEEDS.into_iter().flat_map(maps) {
        let region = map.region;
        let (shops, buildings, vehicles) = (shops(&map), map.buildings(), map.vehicles());
        let (objects, lamps) = (map.objects(), map.lamps());
        let on_the_main_street = usize::from(map.workshop.is_some());
        assert!(shops.len() >= map.repair_shops().count() - on_the_main_street, "{region:?}");
        for shop in shops {
            let (x, z) = shop.area.middle();
            assert!(shop.area.corners().iter().all(|&(x, z)| map.has_ground(x, z)), "{region:?}");
            assert!(map.waters.leaves(&shop.area), "{region:?}: {x}, {z} on a bank");
            let is_on = |street: &Street| street.area(street.half_width + 2.0).overlaps(shop.area);
            assert!(!map.streets.iter().any(is_on), "{region:?}: {x}, {z} on a street");
            // From the counter to the edge of the road.
            let point = |ahead: f32| (x + shop.towards.0 * ahead, z + shop.towards.1 * ahead);
            let is_asphalt = |at: (f32, f32)| {
                map.streets.iter().any(|it| it.area(it.half_width).contains(at.0, at.1))
            };
            let road = (4..20u8).map(f32::from).find(|&it| is_asphalt(point(it)));
            let road = road.unwrap_or_else(|| panic!("{region:?}: no road before {x}, {z}"));
            let front = shop.area.size().1 / 2.0 + 0.1;
            let way = Lot::around(
                point(f32::midpoint(front, road)),
                (1.5, (road - front) / 2.0),
                (shop.towards.1, -shop.towards.0),
            );
            let house = buildings.iter().find(|it| it.area.overlaps(way)).map(|it| it.kind);
            let parked = vehicles.iter().any(|it| it.area.overlaps(way));
            let solid = objects.iter().find(|it| it.solid().is_some_and(|it| it.overlaps(way)));
            let lamp = lamps.iter().any(|it| way.contains(it.at.0, it.at.1));
            if house.is_some() || parked || solid.is_some() || lamp {
                closed.push(format!(
                    "{region:?} {x:.1}, {z:.1}: {house:?}, vehicle {parked}, {solid:?}, lamp {lamp}"
                ));
            }
        }
    }
    assert!(closed.is_empty(), "{closed:#?}");
}
