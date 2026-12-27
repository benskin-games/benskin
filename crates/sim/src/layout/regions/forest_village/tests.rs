use super::*;
use crate::{
    map::{HALF_PATH, Map},
    relief::Relief,
    spots::Places,
    water::{Bridge, BridgeKind},
};

/// How fast a careful driver rides on a path, in metres per second.
const CAREFUL: f32 = 8.0;

fn village() -> Map {
    Map::of(Region::ForestVillage, 21)
}

#[test]
fn two_groups_of_houses_are_about_a_minute_apart() {
    for lane in plan(21).lanes.iter().take(PATHS.len()) {
        let metres: f32 = lane.iter().map(Street::length).sum();
        let seconds = metres / CAREFUL;
        assert!((40.0..80.0).contains(&seconds), "{seconds} s from {:?}", lane[0].from);
    }
}

#[test]
fn two_ways_lead_to_every_group() {
    for group in 0..HAMLETS.len() {
        let ways = PATHS.iter().filter(|it| it.0 == group || it.1 == group);
        assert!(ways.count() >= 2, "group {group}");
    }
}

#[test]
fn nothing_is_wider_than_a_metre_and_nothing_is_tarred() {
    let map = village();
    let relief = Relief::of(&map);
    for street in &map.streets {
        assert_eq!(street.half_width, HALF_PATH);
        let (x, z) = street.point(street.length() / 2.0, 0.0);
        assert!(relief.cover(x, z).asphalt < 0.0, "tar at {x}, {z}");
    }
}

#[test]
fn no_car_and_no_officer_comes_there() {
    let map = village();
    assert!(map.vehicles().is_empty() && Places::of(&map).spots.is_empty());
}

#[test]
fn a_path_meets_a_river_only_at_its_bridge() {
    let map = village();
    assert_eq!(map.waters.bridges.len(), 15);
    for bridge in &map.waters.bridges {
        assert_eq!(bridge.kind, BridgeKind::Wood);
        assert!(bridge.half_width < 1.0, "{bridge:?}");
        assert!(Bridge::HALF_LENGTHS.contains(&bridge.half_length), "{bridge:?}");
    }
    for street in &map.streets {
        for step in 0..=20u8 {
            let (x, z) = street.point(street.length() * f32::from(step) / 20.0, 0.0);
            let is_dry = map.waters.bed(x, z) == 0.0;
            assert!(is_dry || map.waters.bridge_at(x, z).is_some(), "a ford at {x}, {z}");
        }
    }
}

#[test]
fn people_live_in_every_group() {
    let buildings = village().buildings();
    for at in HAMLETS {
        let near = buildings.iter().filter(|it| it.area.distance(at.0, at.1) < YARD + 10.0);
        let count = near.count();
        assert!((6..30).contains(&count), "{count} houses at {at:?}");
    }
}

#[test]
fn every_group_has_one_open_hut_among_houses_of_earth() {
    use crate::map::BuildingKind::{EarthHouse, OpenHut};
    let buildings = village().buildings();
    assert!(buildings.iter().all(|it| matches!(it.kind, EarthHouse | OpenHut)));
    for at in HAMLETS {
        let huts = buildings.iter().filter(|it| it.kind == OpenHut);
        let near = huts.filter(|it| it.area.distance(at.0, at.1) < YARD / 2.0).count();
        assert_eq!(near, 1, "at {at:?}");
    }
}
