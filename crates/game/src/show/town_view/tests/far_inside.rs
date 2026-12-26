//! The far looks are always drawn, so they must stay inside the nearer ones.

use super::*;

/// Two faces closer than this flicker, in metres. A browser measures the depth to half a millimetre
/// thirty metres away, where the thinnest things show, and to six a hundred metres away.
const APART: f32 = 0.0015;
/// So far in front of the far look, a nearer one hides it, in metres.
const HIDES: std::ops::Range<f32> = APART..0.1;
/// Nobody sees a smaller face flicker, in square metres: those of a crate of fruit.
const SMALL: f32 = 0.06;

type Face = [Vec3; 3];

fn faces(mesh: &Mesh) -> Vec<Face> {
    mesh.triangles().unwrap().map(|it| it.vertices.map(Vec3::from)).collect()
}

fn normal([a, b, c]: Face) -> Vec3 {
    (b - a).cross(c - a).normalize_or_zero()
}

/// How far this face lies in front of the point, in metres, if it covers it.
fn in_front(face: Face, point: Vec3) -> Option<f32> {
    let up = normal(face);
    let is_within = |at: usize| {
        let (from, to) = (face[at], face[(at + 1) % 3]);
        up.cross(to - from).dot(point - from) > -1e-5
    };
    (0..3).all(is_within).then(|| (face[0] - point).dot(up))
}

#[test]
fn no_far_face_lies_on_a_nearer_one() {
    let mut shared = Vec::new();
    for (look, [whole, middle, far]) in &MADE.looks {
        // Plants and goods on the ground show one of their looks at a time.
        if look.is_plant() || look.is_spread_goods() {
            continue;
        }
        let near: Vec<Face> = [whole, middle].into_iter().flat_map(faces).collect();
        let far = faces(far);
        let count = far.iter().filter(|&&face| {
            let [a, b, c] = face;
            if (b - a).cross(c - a).length() / 2.0 < SMALL {
                return false;
            }
            let inner = [[1.0, 1.0, 1.0], [4.0, 1.0, 1.0], [1.0, 4.0, 1.0], [1.0, 1.0, 4.0]];
            let points = inner.map(|[i, j, k]: [f32; 3]| (a * i + b * j + c * k) / (i + j + k));
            let same_way: Vec<Face> =
                near.iter().copied().filter(|&it| normal(it).dot(normal(face)) > 0.999).collect();
            let shared = points.iter().filter(|&&point| {
                let ahead = || same_way.iter().filter_map(|&it| in_front(it, point));
                // What another face hides cannot flicker.
                ahead().any(|it| it.abs() < APART) && !ahead().any(|it| HIDES.contains(&it))
            });
            // At one point alone, the two only cross.
            shared.count() > 1
        });
        let count = count.count();
        if count > 0 {
            shared.push(format!("{look:?}: {count} of {}", far.len()));
        }
    }
    shared.sort();
    assert!(shared.is_empty(), "{shared:#?}");
}
