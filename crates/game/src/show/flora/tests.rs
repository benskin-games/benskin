use bevy::mesh::VertexAttributeValues;

use super::{plant::Paint, *};
use crate::street;

fn plants() -> impl Iterator<Item = Look> {
    Look::all().filter(|look| look.is_plant())
}

#[test]
fn a_plant_has_fewer_triangles_from_further_away() {
    for look in plants() {
        let count = |detail| grown(look, detail).unwrap().triangles();
        let all = [Detail::Best, Detail::Good, Detail::Some, Detail::Far].map(count);
        println!("{look:?}: {all:?}");
        assert!(all.is_sorted_by(|more, less| more > less), "{look:?}: {all:?}");
        let [most, most_far] = look.most_from_afar();
        assert!(all[0] < 6_000 && all[2] <= most && all[3] <= most_far, "{look:?}: {all:?}");
    }
}

/// The graphics chip leaves out each corner of a copy that is so far from where it shows. A wider
/// triangle would keep a corner and show a long splinter.
#[test]
fn no_triangle_is_wider_than_the_shader_says() {
    /// As `crates/sim/src/grove.rs` grows them.
    const LARGEST_PLANT: f32 = 1.5;
    let shader = include_str!("breeze.wesl");
    let (_, after) = shader.split_once("const WIDEST: f32 = ").unwrap();
    let widest: f32 = after.split_once(';').unwrap().0.parse().unwrap();
    for look in plants() {
        // The far copies of the groves only throw a shadow, so they always are hundreds of metres away.
        for detail in [Detail::Best, Detail::Good, Detail::Some] {
            let faces = grown(look, detail).unwrap().faces();
            let edges = faces.iter().flat_map(|&[a, b, c]| [(a, b), (b, c), (c, a)]);
            let most = edges.map(|(a, b)| a.xz().distance(b.xz())).fold(0.0, f32::max);
            assert!(most * LARGEST_PLANT < widest, "{look:?} {detail:?}: {most} m");
        }
    }
}

#[test]
fn a_plant_stands_on_the_ground_and_keeps_its_size() {
    for look in plants() {
        let bounds = |detail| {
            let corners = || grown(look, detail).unwrap().faces().into_iter().flatten();
            (corners().fold(Vec3::MAX, Vec3::min), corners().fold(Vec3::MIN, Vec3::max))
        };
        let (low, high) = bounds(Detail::Best);
        assert!((-0.6..0.02).contains(&low.y), "{look:?} starts at {low}");
        let (_, far) = bounds(Detail::Far);
        assert!((0.7..1.35).contains(&(far.y / high.y)), "{look:?}: {high} and {far}");
    }
}

#[test]
fn no_branch_goes_through_a_wall() {
    let map = street::map();
    let solid = Solid::of(&map);
    let mut shapes = Shapes::default();
    let mut through = Vec::new();
    for object in map.objects() {
        let foot = Vec3::new(object.at.0, 0.0, object.at.1);
        let look = Look::of_object(object.kind, foot.xz());
        if !look.is_plant() {
            continue;
        }
        let place = as_it_grew(look, foot, &solid, &mut shapes);
        let corners: Vec<Vec3> = grown(look, Detail::Some)
            .unwrap()
            .faces()
            .into_iter()
            .flatten()
            .map(|at| foot + place.transform_point(at))
            .collect();
        for building in map.buildings() {
            let is_inside = |at: &Vec3| {
                at.y < building.height && building.area.grown(-0.1).contains(at.x, at.z)
            };
            if corners.iter().any(is_inside) {
                through.push((look, building.kind, foot));
            }
        }
    }
    assert!(through.is_empty(), "{through:?}");
}

#[test]
fn a_tree_on_a_hill_keeps_out_of_a_wall_as_on_level_ground() {
    let solid = Solid::of(&street::map());
    let look = Look::Object(ObjectKind::LargeTree);
    let mut shapes = Shapes::default();
    for building in street::map().buildings().iter().step_by(23) {
        // The first corner of its ground: branches reach over the wall.
        let (x, z) = building.area.corners()[0];
        let foot = Vec3::new(x, 0.0, z);
        let place = as_it_grew(look, foot, &solid, &mut shapes);
        assert_eq!(place, as_it_grew(look, foot + Vec3::Y * 9.0, &solid, &mut shapes));
    }
}

/// Two flat pictures that cross are a cross from above, with bare ground around it.
#[test]
fn a_tuft_opens_to_all_sides() {
    for (seed, pictures) in (0..40).flat_map(|seed| [3, 5, 6].map(|it| (seed, it))) {
        let mut copse = Copse::default();
        copse.grass((Vec3::ZERO, 1.0), (1.0, pictures), Span::new(0.0, 9.0), seed);
        let corners = copse.corners();
        for side in 0..8u8 {
            let way = Vec2::from_angle(f32::from(side) * std::f32::consts::TAU / 8.0);
            let reach = corners.iter().map(|it| it.xz().dot(way)).fold(0.0, f32::max);
            assert!(reach > 0.15, "{pictures} pictures, seed {seed}: {reach} m to side {side}");
        }
    }
}

/// How far the wind moves each corner, in metres.
fn sways(mesh: Option<Mesh>) -> Vec<f32> {
    let mesh = mesh.unwrap();
    let Some(VertexAttributeValues::Float32x2(all)) = mesh.attribute(Mesh::ATTRIBUTE_UV_1) else {
        panic!("a plant without wind");
    };
    all.iter().map(|it| it[0]).collect()
}

#[test]
fn the_wind_is_no_stronger_for_plants_on_a_hill() {
    let span = Span::new(0.0, 100.0);
    let details = [Detail::Best, Detail::Good, Detail::Some, Detail::Far];
    let on = |height: f32| {
        let foot = Vec3::Y * height;
        let mut all = Vec::new();
        for pictures in [1, 3, 6] {
            let mut tuft = Copse::default();
            tuft.grass((foot, 1.4), (1.5, pictures), span, 3);
            all.push(sways(tuft.mesh()));
        }
        for detail in details {
            let mut rng = Rng::with_seed(3);
            let mut wood = Thicket::default();
            wood.undergrowth(foot, (0.8, 0.5), (span, detail), &mut rng);
            wood.sapling(foot, (span, detail), &mut rng);
            all.push(sways(wood.mesh()));
        }
        all
    };
    for (low, high) in on(0.0).iter().flatten().zip(on(60.0).iter().flatten()) {
        assert!((low - high).abs() < 1e-3 && *high < 1.0, "{low} m below, {high} m on the hill");
    }
}

#[test]
fn the_plants_near_the_middle_of_a_mesh_come_first() {
    let mut plant = Plant::default();
    let paint = Paint { cell: Cell::Bark, color: Vec3::ONE };
    let mut parts = Vec::new();
    for away in [30.0, 5.0, 12.0] {
        parts.push((away, plant.triangles()));
        let foot = Vec3::X * away;
        plant.stem(&[(foot, 0.1), (foot + Vec3::Y, 0.1)], 4, paint);
    }
    let before = plant.triangles();
    plant.reorder(&parts);
    let faces = plant.faces();
    assert_eq!(faces.len(), before, "no triangle is lost");
    let away: Vec<f32> = faces.iter().map(|face| face[0].x.round()).collect();
    assert!(away.is_sorted(), "{away:?}");
    assert_eq!((away[0], away[before - 1]), (5.0, 30.0));
}
