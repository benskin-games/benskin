use std::collections::BTreeSet;

use bevy::mesh::VertexAttributeValues;

use super::*;
use crate::{street, work};

/// The most triangles of plants that a camera has around it.
fn most(level: Level) -> usize {
    let layers = layers(level);
    // The greenest places: a field beside the road out, the open roads and the old quarter.
    let cameras = [(0.0, -700.0), (18.0, -880.0), (-640.0, 140.0), (-330.0, 34.0), (60.0, 10.0)];
    let near = cameras.map(|(x, z): (f32, f32)| {
        let all = layers.iter().enumerate().flat_map(|(layer, &growth)| {
            squares_around(layer, growth, (x, z)).filter(move |&it| {
                let until = growth.reach + LINGERS * growth.square;
                area_of(growth, it).distance(x, z) < until
            })
        });
        all.collect::<Vec<_>>()
    });
    let squares: BTreeSet<Square> = near.iter().flatten().copied().collect();
    let squares: Vec<_> = squares.into_iter().collect();
    let (map, relief) = (street::map(), street::relief());
    let (verge, seen) = (Verge::of(&map), SeenGround::within(&relief, &[], &map.ground[0]));
    let solid = Solid::of(&map);
    let counts = work::on_all_cores(&squares, |&square| {
        let growth = layers[square.0];
        let area = area_of(growth, square);
        let (verge, solid) = (verge.within(&area), solid.within(&area));
        let mut plants = Plants::default();
        plants.grow(
            &relief,
            &seen,
            (&verge, &solid),
            &map.ground,
            (Net::over(map.region), square),
            growth,
        );
        plants.triangles.len()
    });
    let counts: BTreeMap<_, _> = squares.into_iter().zip(counts).collect();
    near.iter().map(|it| it.iter().map(|square| counts[square]).sum()).max().unwrap()
}

#[test]
fn the_plants_stay_inside_the_budget_of_each_level() {
    for (level, limit) in [
        (Level::Least, 3_000),
        (Level::Light, 3_750),
        (Level::Medium, 55_000),
        (Level::Strong, 195_000),
        (Level::Full, 360_000),
    ] {
        let most = most(level);
        println!("{level:?}: {most} triangles of plants all around");
        assert!((limit / 10..=limit).contains(&most), "{level:?}: {most}");
    }
}

/// Which way each picture of a mesh leans, seen from above, and how high it is, in metres.
fn leans(plants: Plants) -> Vec<(Vec2, f32)> {
    let mesh = plants.mesh().unwrap();
    let Some(VertexAttributeValues::Float32x3(all)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("plants without places");
    };
    let (pictures, _) = all.as_chunks::<4>();
    let way = |[a, b, c, d]: [Vec3; 4]| (c + d - a - b) / 2.0;
    pictures.iter().map(|it| way(it.map(Vec3::from))).map(|way| (way.xz(), way.y)).collect()
}

#[test]
fn no_tuft_is_a_cross_from_above() {
    for level in [Level::Least, Level::Light, Level::Medium, Level::Strong, Level::Full] {
        for growth in layers(level) {
            for seed in 0..60 {
                let grown = |grow: fn(&mut Plants, Growth, &mut fastrand::Rng)| {
                    let mut plants = Plants::default();
                    grow(&mut plants, growth, &mut fastrand::Rng::with_seed(seed));
                    leans(plants)
                };
                for tuft in [
                    grown(|it, growth, rng| it.tuft(Vec3::ZERO, 0.8, growth, rng)),
                    grown(|it, growth, rng| it.turf(Vec3::ZERO, 0.8, growth, rng)),
                    grown(|it, growth, rng| it.lawn(Vec3::ZERO, growth, rng)),
                ] {
                    // One that stands upright is a line from above.
                    assert!(tuft.iter().all(|(out, high)| out.length() > 0.25 * high), "{tuft:?}");
                    // They open to different sides.
                    let apart = |[a, b]: [Vec2; 2]| a.normalize().dot(b.normalize()) < 0.8;
                    let ways: Vec<Vec2> = tuft.iter().map(|it| it.0).collect();
                    assert!(ways.array_windows().all(|&two| apart(two)), "{tuft:?}");
                }
            }
        }
    }
}
