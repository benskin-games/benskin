use benskin_sim::{map::Hill, region::Region};

use super::*;

/// Every rectangle of ground of the first map: the pieces, the yards, then what the water cuts.
fn squares() -> Vec<Area> {
    let map = street::map();
    let half = PIECE_LENGTH / 2.0;
    let pieces = stretches(&map).into_iter().flat_map(|stretch| stretch.pieces);
    pieces
        .map(|piece| piece.area())
        .chain(yards(&map).into_iter().map(|middle| Area::around(middle, (half, half))))
        .chain(map.waters.squares().iter().copied())
        .collect()
}

#[test]
fn little_ground_is_made_at_once() {
    let map = street::map();
    let stretches = stretches(&map);
    for (x, z) in map.stops().into_iter().chain(map.crossings()) {
        let made = |stretch: &&Stretch| stretch.area.distance(x, z) < stretch.prepared_at();
        let made: usize = stretches.iter().filter(made).map(|stretch| stretch.pieces.len()).sum();
        println!("{made} pieces at {x}, {z}");
        assert!(made <= 40, "{made} pieces at {x}, {z}");
    }
}

#[test]
fn the_whole_map_has_ground_exactly_once() {
    let squares = squares();
    for (at, one) in squares.iter().enumerate() {
        assert!(squares[at + 1..].iter().all(|other| !one.overlaps(other)), "{one:?} twice");
    }
    let covered: f32 = squares.iter().map(|it| it.size().0 * it.size().1).sum();
    let map = street::map();
    let ground: f32 = map.ground.iter().map(|it| it.size().0 * it.size().1).sum();
    // The main street is also in the area of the centre.
    assert_eq!(covered, ground - 60.0 * 400.0);
}

#[test]
fn the_main_street_of_every_map_ends_where_a_square_of_the_ground_ends() {
    for region in Region::ALL {
        let map = Map::of(region, street::SEED);
        let (far, near) = grid::ends_of_the_strip(&map);
        let beside = map.ground.iter().filter(|it| it.contains(0.0, far) || it.contains(0.0, near));
        for area in beside {
            for end in [far, near] {
                let pieces = (end - area.low.1) / PIECE_LENGTH;
                assert!((pieces - pieces.round()).abs() < 1e-3, "{region:?}: a hole at z = {end}");
            }
        }
    }
}

#[test]
fn neighbours_meet_without_a_step() {
    meet_without_a_step(&street::relief(), 0.03);
}

#[test]
fn neighbours_meet_without_a_step_on_a_hill() {
    let hill = Hill { middle: (120.0, 30.0), radius: 165.0, height: 12.0 };
    meet_without_a_step(&street::relief().on_hills(vec![hill]), 0.04);
}

fn meet_without_a_step(relief: &Relief, most: f32) {
    let map = street::map();
    let (mut corners, mut triangles) = yards_grid(relief, &map);
    // Beside the water, the neighbour is a bank.
    let waters = &map.waters;
    let cells: Vec<_> = waters.squares().iter().flat_map(|square| waters.cells(square)).collect();
    let (more, banks) = banks::triangles(cells.iter());
    let first = corners.len() as u32;
    corners.extend(more);
    triangles.extend(banks.into_iter().map(|it| it.map(|corner| first + corner)));
    let yards = Collider::trimesh(corners, triangles);
    let grids: Vec<_> = stretches(&map)
        .into_iter()
        .flat_map(|stretch| stretch.pieces)
        .map(|piece| (piece, piece.collider(&relief.within(&piece.area())).unwrap()))
        .collect();
    let height = |x: f32, z: f32| -> Vec<f32> {
        let near = grids.iter().filter(|(piece, _)| piece.area().contains(x, z));
        near.filter_map(|(piece, collider)| {
            let from = Vec3::new(x, 50.0, z);
            let at = piece.place().translation;
            let hit = collider.cast_ray(at, Quat::IDENTITY, from, Vec3::NEG_Y, 99.0, true);
            hit.map(|(distance, _)| 50.0 - distance)
        })
        .collect()
    };
    for (piece, _) in &grids {
        let area = piece.area();
        let (width, length) = area.size();
        for step in 1..60u8 {
            let share = f32::from(step) / 60.0;
            let (x, z) = (area.low.0 + share * width, area.low.1 + share * length);
            for (x, z) in [(x, area.low.1), (area.low.0, z)] {
                let heights = height(x, z);
                let alone = heights.len() == 1 && map.has_ground(x - 0.1, z - 0.1);
                let yard = || {
                    let from = Vec3::new(x - 0.01, 50.0, z - 0.01);
                    let hit =
                        yards.cast_ray(Vec3::ZERO, Quat::IDENTITY, from, Vec3::NEG_Y, 99.0, true);
                    hit.map(|(distance, _)| 50.0 - distance)
                };
                let other = if alone { yard() } else { heights.get(1).copied() };
                assert!(!alone || other.is_some(), "no yard at {x}, {z}");
                let gap = other.map_or(0.0, |other| (heights[0] - other).abs());
                assert!(gap < most, "a step of {gap} m at {x}, {z}");
            }
        }
    }
}
