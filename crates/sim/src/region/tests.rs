use super::*;
use crate::{
    clutter::{Clutter, clutter},
    destination::Destinations,
    map::{BuildingKind, Hill, Life, Lot, Place, PlaceKind, Street},
    spots::careful_speed,
    waiting::WaitingPlaces,
};

const SEED: u32 = 21;

/// The maps that `layout::regions` lays. The tests of `map` look at the large town.
fn others() -> impl Iterator<Item = (Region, Map)> {
    Region::ALL.into_iter().skip(1).map(|region| (region, Map::of(region, SEED)))
}

fn far(one: (f32, f32), other: (f32, f32)) -> f32 {
    (one.0 - other.0).hypot(one.1 - other.1)
}

#[test]
fn every_key_leads_back_to_its_map() {
    for region in Region::ALL {
        assert_eq!(Region::from_key(region.key()), Some(region));
    }
    assert_eq!(Region::from_key("the moon"), None);
}

#[test]
fn every_town_and_village_has_a_name_and_no_road_has_one() {
    for region in Region::ALL {
        assert_eq!(region.name().is_some(), region.kind() != RegionKind::Road, "{region:?}");
    }
}

#[test]
fn every_part_of_a_road_with_houses_is_a_village_with_a_name_of_its_own() {
    let mut names: Vec<_> = Region::ALL.into_iter().filter_map(Region::name).collect();
    for (region, map) in others().filter(|(region, _)| region.kind() == RegionKind::Road) {
        let villages = region.villages();
        let zones: Vec<_> = map.zones.iter().map(|zone| zone.area).collect();
        assert_eq!(villages.iter().map(|it| it.area).collect::<Vec<_>>(), zones, "{region:?}");
        for RoadVillage { name, area } in villages {
            assert!(!names.contains(name), "{name} twice");
            names.push(name);
            // Who comes through a gate reads the name of the town first, or none.
            for gate in &map.gates {
                assert!(area.distance(gate.at.0, gate.at.1) > 100.0, "{name} is at {gate:?}");
            }
        }
    }
    assert_eq!(names.len(), 10);
}

#[test]
fn every_gate_has_one_that_leads_back() {
    for region in Region::ALL {
        let map = Map::of(region, SEED);
        assert_eq!(map.region, region);
        for gate in map.gates {
            let there = Map::of(gate.to, SEED);
            assert!(there.gate_to(region).is_some(), "from {region:?} to {:?}", gate.to);
        }
    }
}

#[test]
fn a_rider_can_go_to_every_town() {
    let mut seen = vec![Region::LargeTown];
    let mut at = 0;
    while let Some(&here) = seen.get(at) {
        let gates = Map::of(here, SEED).gates;
        seen.extend(
            gates.iter().map(|gate| gate.to).filter(|to| !seen.contains(to)).collect::<Vec<_>>(),
        );
        at += 1;
    }
    assert_eq!(seen.len(), Region::ALL.len());
}

#[test]
fn a_gate_takes_whoever_rides_to_the_end_and_nobody_who_comes_in() {
    for region in Region::ALL {
        let map = Map::of(region, SEED);
        for gate in &map.gates {
            assert!(map.streets.iter().any(|street| street.passes(gate.at)), "{gate:?}");
            assert_eq!(map.leaves(gate.at.0, gate.at.1), Some(gate));
            let (x, z) = gate.comes_in();
            assert_eq!(map.leaves(x, z), None, "{region:?} sends riders back at once");
            assert!(map.streets.iter().any(|street| street.locate(x, z).across.abs() < 1.0));
            assert!(map.has_ground(x, z));
        }
    }
}

#[test]
fn each_road_leads_from_one_town_to_the_next() {
    use Region::{FirstRoad, LargeTown, MarketTown, MountainTown, SecondRoad};
    for (road, from, to) in [
        (FirstRoad, LargeTown, MountainTown),
        (FirstRoad, MountainTown, LargeTown),
        (SecondRoad, MountainTown, MarketTown),
        (SecondRoad, MarketTown, MountainTown),
    ] {
        assert_eq!(road.town_after(from), Some(to));
        let map = Map::of(road, SEED);
        assert!(map.gate_to(from).is_some() && map.gate_to(to).is_some());
    }
    assert_eq!(MountainTown.town_after(FirstRoad), None);
}

#[test]
fn a_road_between_two_towns_is_about_4_km_long() {
    for (region, map) in others().filter(|(region, _)| region.kind() == RegionKind::Road) {
        let [one, other, ..] = &map.gates[..] else { panic!("{region:?} needs two gates") };
        let metres = Destinations::of(&map).metres(one.at, other.at);
        assert!((3_500.0..4_600.0).contains(&metres), "{region:?} is {metres} m long");
    }
}

#[test]
fn every_street_of_a_map_is_in_reach_and_on_the_ground() {
    for (region, map) in others() {
        let stops = map.stops();
        let mut seen = vec![stops[0]];
        let mut at = 0;
        while let Some(&here) = seen.get(at) {
            let next = map.next_of(&stops, here);
            seen.extend(next.into_iter().filter(|it| !seen.contains(it)).collect::<Vec<_>>());
            at += 1;
        }
        assert_eq!(seen.len(), stops.len(), "{region:?}: a street hangs loose");
        for street in &map.streets {
            for step in 0..=10u8 {
                let along = street.length() * f32::from(step) / 10.0;
                for across in [-8.0, 8.0] {
                    let (x, z) = street.point(along, across);
                    // Nobody rides past the end of a road.
                    let is_end = map.gates.iter().any(|gate| far(gate.at, (x, z)) < 10.0);
                    assert!(is_end || map.has_ground(x, z), "{region:?}: no ground at {x}, {z}");
                }
            }
        }
    }
}

#[test]
fn the_ground_lies_on_whole_squares_without_overlap_and_fits_into_one_picture() {
    for (region, map) in others() {
        for (at, area) in map.ground.iter().enumerate() {
            for x in [area.low.0, area.high.0] {
                assert_eq!((x - 10.0).rem_euclid(20.0), 0.0, "{region:?}: {area:?}");
            }
            for z in [area.low.1, area.high.1] {
                assert_eq!(z.rem_euclid(20.0), 0.0, "{region:?}: {area:?}");
            }
            assert!(map.ground[..at].iter().all(|it| !it.overlaps(area)), "{region:?}: {area:?}");
        }
        let ends = |along: fn((f32, f32)) -> f32| {
            let low = map.ground.iter().map(|it| along(it.low)).fold(f32::MAX, f32::min);
            map.ground.iter().map(|it| along(it.high)).fold(f32::MIN, f32::max) - low
        };
        assert!(ends(|it| it.0) < 2_000.0 && ends(|it| it.1) < 2_000.0, "{region:?}");
    }
}

#[test]
fn a_tired_engine_climbs_every_hill() {
    for (region, map) in others() {
        assert!(map.hills.iter().all(|it| it.steepest() <= Hill::STEEPEST), "{region:?}");
    }
}

#[test]
fn no_two_hills_overlap_or_the_road_would_be_steeper_than_each_of_them_says() {
    for (region, map) in others() {
        for (at, hill) in map.hills.iter().enumerate() {
            let apart = |it: &Hill| far(it.middle, hill.middle) >= it.radius + hill.radius;
            assert!(map.hills[..at].iter().all(apart), "{region:?}: {hill:?}");
        }
    }
}

#[test]
fn the_market_of_mbouda_is_the_largest_of_all_and_sells_cattle_too() {
    let sheds =
        |map: &Map| map.buildings().iter().filter(|it| it.kind == BuildingKind::MarketShed).count();
    let mbouda = Map::of(Region::MarketTown, SEED);
    assert!(sheds(&mbouda) >= 30, "{}", sheds(&mbouda));
    for region in Region::ALL.into_iter().filter(|it| *it != Region::MarketTown) {
        assert!(sheds(&Map::of(region, SEED)) < sheds(&mbouda) / 2, "{region:?}");
    }
    let kinds: Vec<_> = mbouda.markets().map(|place| place.kind).collect();
    assert_eq!(kinds, [PlaceKind::Market, PlaceKind::CattleMarket]);
}

#[test]
fn the_old_tracks_of_the_second_road_are_short_but_slower_for_a_careful_driver() {
    let map = Map::of(Region::SecondRoad, SEED);
    let places = Destinations::of(&map);
    let road = map.streets[0];
    let before = |at| {
        let is_there = |it: &&Street| it.lane == road.lane && it.from == at;
        map.streets.iter().find(is_there).unwrap().before
    };
    for (from, to) in [((260.0, -670.0), (380.0, -190.0)), ((-220.0, -200.0), (-220.0, 310.0))] {
        let (track, around) = (places.metres(from, to), before(to) - before(from));
        assert!(around - track > 250.0, "{track} m, and {around} m around");
        let middle = map.streets.iter().find(|it| it.from == from && it.lane != road.lane).unwrap();
        let seconds = |metres: f32, quality| metres / careful_speed(quality);
        assert!(seconds(track, middle.quality) > 1.1 * seconds(around, road.quality));
    }
}

#[test]
fn the_main_street_of_a_town_lies_where_the_other_riders_look_for_it() {
    for (region, map) in others() {
        let main: Vec<_> = map.streets.iter().filter(|street| street.main).collect();
        assert_eq!(!main.is_empty(), region.kind() == RegionKind::Town, "{region:?}");
        assert!(main.iter().all(|street| street.from.0 == 0.0 && street.to.0 == 0.0));
        assert!(map.streets.iter().skip(main.len()).all(|street| !street.main), "{region:?}");
    }
}

#[test]
fn a_town_has_clients_work_for_a_driver_and_a_market() {
    for (region, map) in others().filter(|(region, _)| region.kind() == RegionKind::Town) {
        assert!(map.kiosk.is_some() && map.workshop.is_some(), "{region:?}");
        assert!(map.markets().count() > 0, "{region:?}");
        let places = Destinations::of(&map);
        assert!(places.choose((0.0, 0.0), [0.5, 0.5]).is_some(), "{region:?}");
        assert_ne!(WaitingPlaces::of(&map), WaitingPlaces::of(&Map { streets: Vec::new(), ..map }));
    }
}

#[test]
fn what_stands_in_the_mountain_town_leaves_its_counters_free() {
    let map = Map::of(Region::MountainTown, SEED);
    for (x, z) in map.counters() {
        assert!(map.buildings().iter().all(|it| it.area.distance(x, z) > 4.0));
        assert!(map.objects().iter().all(|it| far(it.at, (x, z)) > 4.0));
    }
    // Every landmark of a place is a line in `map/landmark.rs`.
    assert!(!map.places.iter().any(|Place { kind, .. }| *kind == PlaceKind::Toll));
}

#[test]
fn cars_stay_on_the_roads_of_every_map() {
    for region in Region::ALL {
        let map = Map::of(region, SEED);
        for lane in crate::cars::lanes(&map) {
            for along in
                (-2_000..2_000_i16).step_by(5).map(f32::from).filter(|it| lane.goes_on(*it))
            {
                let (x, z) = lane.at(along);
                let is_on = |street: &Street| {
                    let place = street.locate(x, z);
                    // The outer side of a bend is round.
                    place.across.hypot(place.beyond) < street.half_width
                };
                assert!(map.streets.iter().any(is_on), "{region:?}: {x}, {z}");
            }
        }
    }
}

#[test]
fn traders_lay_out_their_goods_beside_the_main_street_of_the_market_town() {
    let map = Map::of(Region::MarketTown, SEED);
    let traders = |street: &&Street| street.main && street.life == Life::Trade;
    let main: Vec<&Street> = map.streets.iter().filter(traders).collect();
    let is_beside = |area: &Lot| main.iter().any(|street| street.area(10.0).overlaps(*area));
    let buildings = map.buildings();
    let goods = buildings.iter().filter(|it| it.kind == BuildingKind::Goods);
    let goods = goods.filter(|it| is_beside(&it.area)).count();
    let pitches = clutter(&map).into_iter().filter(|it| matches!(it.kind, Clutter::Market(_)));
    let pitches = pitches.filter(|it| is_beside(&it.area)).count();
    assert!(goods >= 5 && pitches >= 20, "{goods} goods and {pitches} pitches");
}
