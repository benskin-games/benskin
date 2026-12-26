use std::sync::Arc;

use super::*;
use crate::{map::Map, region::Region, relief::Relief};

/// The large roads of a map that stop without a gate, with the place where they do.
fn dead_ends(map: &Map) -> Vec<(Street, Point)> {
    let ends = map.streets.iter().enumerate().flat_map(|(number, street)| {
        let is_dead = move |end: &Point| {
            street.is_a_way_out()
                && map.gates.iter().all(|gate| apart(gate.at, *end) > ONE_PLACE)
                && others_at(&map.streets, number, *end).next().is_none()
        };
        [street.from, street.to].into_iter().filter(is_dead).map(|end| (*street, end))
    });
    ends.collect()
}

#[test]
fn no_asphalt_stops_in_front_of_the_trees() {
    let mut roads = 0;
    for region in Region::ALL {
        let map = Map::of(region, 21);
        let relief = Relief::of(&map);
        for (street, end) in dead_ends(&map) {
            roads += 1;
            let inwards = if street.from == end { 1.0 } else { -1.0 };
            let start = street.locate(end.0, end.1).along;
            for step in 0..=6u8 {
                let (x, z) = street.point(start + inwards * f32::from(step), 0.0);
                let cover = relief.cover(x, z);
                assert!(cover.asphalt < 0.0, "{region:?}: asphalt at {x}, {z}: {cover:?}");
            }
        }
    }
    assert!(roads >= 10, "only {roads} roads end somewhere");
}

#[test]
fn a_road_keeps_its_asphalt_before_it_wears_out() {
    let map = Map::first(21);
    // The road past the university, which has no other street there.
    let quality = |left: f32| {
        let end = (-640.0, -1050.0);
        let street = map.streets.iter().find(|it| it.to == end).unwrap();
        let (x, z) = street.point(street.length() - left, 0.0);
        map.quality(x, z)
    };
    assert!((quality(WEARS_OUT_OVER + 1.0) - 0.87).abs() < 0.01);
    assert!((quality(1.0) - TRACK).abs() < 0.01);
    let mut before = quality(0.0);
    for left in 1..=130u8 {
        let here = quality(f32::from(left));
        assert!(
            here >= before && here - before < 0.02,
            "{before} to {here}, {left} m before the end"
        );
        before = here;
    }
}

#[test]
fn a_road_that_goes_on_behind_a_gate_keeps_its_quality() {
    let maps = Region::ALL.map(|region| Arc::new(Map::of(region, 21)));
    for map in &maps {
        let wide = Map::clone(map).beside(&maps);
        for gate in &map.gates {
            let there = maps.iter().find(|it| it.region == gate.to).unwrap();
            let is_large = |map: &Map, at: Point| {
                map.streets.iter().any(|it| it.is_a_way_out() && reaches(it, at))
            };
            let back = there.gates.iter().find(|it| it.to == map.region).unwrap();
            if !is_large(map, gate.at) || !is_large(there, back.at) {
                continue;
            }
            for street in wide.shown().streets.iter().filter(|it| reaches(it, gate.at)) {
                assert_eq!(street.stops, None, "{:?} to {:?}: {street:?}", map.region, gate.to);
            }
        }
    }
}

#[test]
fn a_street_that_goes_the_other_way_wears_out_at_the_same_place() {
    let map = Map::first(21);
    let (street, _) = dead_ends(&map)[0];
    let turned = street.turned();
    let along = street.length() / 3.0;
    let same = turned.quality_at(street.length() - along);
    assert!((street.quality_at(along) - same).abs() < 1e-4);
}

#[test]
fn a_track_has_more_holes_than_the_road_before_it() {
    let mut map = Map::of(Region::MountainTown, 0);
    let ends = dead_ends(&map);
    let (mut worn, mut kept) = (0, 0);
    for seed in 0..8 {
        map.seed = seed;
        let pits = map.pits(&[]);
        for (street, end) in &ends {
            // The holes that the same street would have if its road did not wear out.
            let mut one = *street;
            one.stops = None;
            let whole = Map { streets: vec![one], ..map.clone() };
            let near = |it: &&crate::map::Pit| apart(it.at, *end) < 50.0;
            worn += pits.iter().filter(near).count();
            kept += whole.pits(&[]).iter().filter(near).count();
        }
    }
    assert!(2 * worn > 3 * kept, "{worn} holes, {kept} without a track");
}
