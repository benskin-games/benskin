//! From afar a house keeps its walls.

use super::*;

/// A side that stops more than this share of the looks is a wall.
const CLOSED: f32 = 0.75;
/// From afar, one part of a house may stand for all of it: here, a slice of the long cathedral.
const STILL_THERE: f32 = 0.15;

/// The share of the looks from one side, at the height of the walls, that meet the model.
fn met(mesh: &Mesh, (low, high): (Vec3, Vec3), out: Vec3) -> f32 {
    let faces: Vec<_> = mesh.triangles().unwrap().map(|it| it.vertices.map(Vec3::from)).collect();
    let faces: Vec<_> =
        faces.into_iter().filter(|[a, b, c]| (b - a).cross(c - a).dot(out) > 1e-6).collect();
    let across = Vec3::new(out.z, 0.0, -out.x);
    let (middle, half) = ((low + high) / 2.0, (high - low) / 2.0);
    let mut hits = 0;
    for column in 0..9 {
        for row in 0..5 {
            let share = (column as f32 - 4.0) / 5.5 + 0.013;
            let at = middle.with_y(low.y + (high.y - low.y) * (0.13 + 0.08 * row as f32))
                + across * (share * half.dot(across.abs()));
            let is_met = faces.iter().any(|&[a, b, c]| {
                let normal = (b - a).cross(c - a);
                let distance = (a - at).dot(normal) / out.dot(normal);
                let point = at + out * distance;
                [(a, b), (b, c), (c, a)]
                    .iter()
                    .all(|(from, to)| (to - from).cross(point - from).dot(normal) >= 0.0)
            });
            hits += u32::from(is_met);
        }
    }
    hits as f32 / 45.0
}

#[test]
fn a_house_keeps_its_walls_from_afar() {
    let mut lost = Vec::new();
    for (look, [whole, _, far]) in &MADE.looks {
        if look.door().is_empty() {
            continue;
        }
        let (low, high) = bounds(whole);
        // A foundation goes into the ground.
        let size = (low.with_y(0.0), high);
        for out in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            let [near, far] = [whole, far].map(|mesh| met(mesh, size, out));
            if near > CLOSED && far < STILL_THERE {
                lost.push(format!("{look:?} from {out}: {near:.2} near, {far:.2} far"));
            }
        }
    }
    lost.sort();
    assert!(lost.is_empty(), "{lost:#?}");
}
