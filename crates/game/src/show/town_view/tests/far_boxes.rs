//! The boxes that show a vehicle or a statue from far are drawn up close too, inside its model.

use benskin_sim::map::{BuildingKind, VehicleKind};

use super::*;
use crate::{landmark_look, vehicle_look};

/// How far out a look at a vehicle starts, in metres.
const OUTSIDE: f32 = 9.0;

/// Whether a straight look from `from` to `to` meets a triangle that faces it.
fn is_hidden(model: &[[Vec3; 3]], from: Vec3, to: Vec3) -> bool {
    let way = to - from;
    model.iter().any(|&[a, b, c]| {
        let (ab, ac) = (b - a, c - a);
        let normal = ab.cross(ac);
        let facing = -way.dot(normal);
        if facing <= f32::EPSILON {
            return false;
        }
        let start = from - a;
        let turned = start.cross(way);
        let (u, v) = (ac.dot(turned) / facing, -ab.dot(turned) / facing);
        let at = start.dot(normal) / facing;
        u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&at)
    })
}

#[test]
fn a_look_meets_only_the_triangles_that_face_it() {
    let floor = [[Vec3::ZERO, Vec3::Z, Vec3::X]];
    let inside = Vec3::new(0.2, 0.0, 0.2);
    assert!(is_hidden(&floor, inside + Vec3::Y, inside - Vec3::Y));
    assert!(!is_hidden(&floor, inside - Vec3::Y, inside + Vec3::Y));
    assert!(!is_hidden(&floor, inside + Vec3::Y, inside + Vec3::Y * 0.5));
    let beside = Vec3::new(0.8, 0.0, 0.8);
    assert!(!is_hidden(&floor, beside + Vec3::Y, beside - Vec3::Y));
}

#[test]
fn the_boxes_that_show_a_vehicle_or_a_statue_from_far_stay_inside_its_model() {
    // None is 0: in the middle, a look would pass along the edge of two triangles.
    const STEPS: [f32; 6] = [-0.45, -0.27, -0.09, 0.09, 0.27, 0.45];
    let mut seen = Vec::new();
    let vehicles = VehicleKind::ALL.map(|it| (Look::Vehicle(it), vehicle_look::frame(it)));
    let landmarks = BuildingKind::ALL.into_iter().filter(|it| landmark_look::models(*it).is_some());
    let landmarks = landmarks.map(|it| (Look::of(it, 0), landmark_look::frame(it)));
    for (look, boxes) in vehicles.into_iter().chain(landmarks) {
        for (copy, mesh) in MADE.looks[&look].iter().take(2).enumerate() {
            let model: Vec<_> = mesh.triangles().unwrap().map(|it| it.vertices).collect();
            for (middle, size, _) in &boxes {
                for (along, other) in STEPS.iter().flat_map(|&a| STEPS.map(|b| (a, b))) {
                    let top = *middle + *size * Vec3::new(other, 0.5, along);
                    let sides = [-1.0, 1.0].map(|side| {
                        (*middle + *size * Vec3::new(side / 2.0, other, along), Vec3::X * side)
                    });
                    for (at, out) in [(top, Vec3::Y)].into_iter().chain(sides) {
                        let shows =
                            |off: Vec3| !is_hidden(&model, at + off + out * OUTSIDE, at + off);
                        // A gap between two boards is thinner than this.
                        if shows(Vec3::ZERO) && shows(Vec3::splat(0.02)) {
                            seen.push(format!("{look:?}, copy {copy}: {at}"));
                        }
                    }
                }
            }
        }
    }
    assert!(seen.is_empty(), "{} places show: {seen:#?}", seen.len());
}
