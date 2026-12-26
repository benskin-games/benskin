use benskin_sim::{map::HALF_WIDTH, region::Region};

use super::*;
use crate::street::SEED;

fn open_maps() -> Vec<Map> {
    let maps = Region::ALL.map(|region| Map::of(region, SEED));
    maps.into_iter().filter(goes_on).collect()
}

#[test]
fn the_land_starts_at_the_height_of_the_ground() {
    for map in open_maps() {
        let relief = Relief::of(&map);
        let beyond = Beyond::of(&map, &relief);
        for ((x, z), _) in map.outline() {
            let corner = ((Vec2::new(x, z) - beyond.from) / PIECE_LENGTH).round().as_ivec2();
            let there = beyond.place((corner.x, corner.y));
            assert!(there.xz().distance(Vec2::new(x, z)) < 0.01, "{:?}: {x}, {z}", map.region);
            assert!((there.y - relief.lifted(x, z)).abs() < 0.01, "{:?}: {x}, {z}", map.region);
        }
    }
}

#[test]
fn every_triangle_shows_from_above_and_the_whole_land_is_light() {
    for map in open_maps() {
        let relief = Relief::of(&map);
        let parts = Beyond::of(&map, &relief).parts(&map);
        let count: usize = parts.iter().map(|land| land.triangles.len()).sum();
        assert!(count < 12_000, "{:?}: {count} triangles", map.region);
        assert!(parts.len() < 40, "{:?}: {} parts", map.region, parts.len());
        for land in &parts {
            for triangle in &land.triangles {
                let [a, b, c] = triangle.map(|corner| land.corners[corner as usize]);
                assert!((b - a).cross(c - a).y > 0.0, "{:?}: {a} {b} {c}", map.region);
            }
        }
    }
}

#[test]
fn the_road_goes_on_from_each_gate_and_the_land_never_covers_it() {
    for map in open_maps() {
        let relief = Relief::of(&map);
        let beyond = Beyond::of(&map, &relief);
        assert_eq!(beyond.roads.len(), map.gates.len(), "{:?}", map.region);
        for (road, gate) in beyond.roads.iter().zip(&map.gates) {
            let start = road.point(0.0);
            assert!(start.distance(gate.at.into()) < 0.01);
            assert!((beyond.height(start, 0.0) - relief.lifted(gate.at.0, gate.at.1)).abs() < 0.01);
            for step in 2..48u8 {
                let along = f32::from(step) * 10.0;
                let level = beyond.height(road.point(along), along);
                for side in [-HALF_WIDTH, 0.0, HALF_WIDTH] {
                    let at = road.point(along) + road.beside() * side;
                    let on_the_grid = (at - beyond.from) / PIECE_LENGTH;
                    let (square, part) = (on_the_grid.floor().as_ivec2(), on_the_grid.fract());
                    let land = |x, z| beyond.place((square.x + x, square.y + z)).y;
                    let back = land(0, 0).lerp(land(1, 0), part.x);
                    let front = land(0, 1).lerp(land(1, 1), part.x);
                    let land = back.lerp(front, part.y);
                    assert!(land < level, "{:?}: {land} over {level} at {at}", map.region);
                }
            }
        }
    }
}

#[test]
fn no_bank_lies_across_a_road_that_goes_on() {
    for map in open_maps() {
        let relief = Relief::of(&map);
        let beyond = Beyond::of(&map, &relief);
        let banks = beyond.banks(&map);
        assert!(banks.len() > 20, "{:?}: {} banks", map.region, banks.len());
        for [one, next] in banks {
            for share in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let at = one.at.lerp(next.at, share);
                let away = beyond.roads.iter().map(|road| road.locate(at).1);
                let away = away.fold(f32::MAX, f32::min);
                assert!(away > HALF_WIDTH + 4.0, "{:?}: {away} m at {at}", map.region);
            }
        }
    }
}
