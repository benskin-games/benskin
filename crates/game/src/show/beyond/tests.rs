use benskin_sim::region::Region;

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
        assert!(count < 9_000, "{:?}: {count} triangles", map.region);
        assert!(parts.len() < 25, "{:?}: {} parts", map.region, parts.len());
        for land in &parts {
            for triangle in &land.triangles {
                let [a, b, c] = triangle.map(|corner| land.corners[corner as usize]);
                assert!((b - a).cross(c - a).y > 0.0, "{:?}: {a} {b} {c}", map.region);
            }
        }
    }
}
