//! A house keeps its moss at every distance.

use bevy::mesh::VertexAttributeValues;

use super::*;

/// From one place to the next, in metres.
const EVERY: f32 = 0.3;

/// The places of a model from above, and whether what the rain falls on there may have moss.
fn from_above(mesh: &Mesh) -> HashMap<IVec2, (f32, bool)> {
    let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
    let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        return HashMap::new();
    };
    let order: Vec<usize> = mesh.indices().unwrap().iter().collect();
    let mut seen: HashMap<IVec2, (f32, bool)> = HashMap::new();
    for triangle in order.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|at| Vec3::from(corners[at]));
        let area = (b - a).xz().perp_dot((c - a).xz());
        if area.abs() < 1e-6 {
            continue;
        }
        let low = (a.min(b).min(c).xz() / EVERY).ceil().as_ivec2();
        let high = (a.max(b).max(c).xz() / EVERY).floor().as_ivec2();
        for (x, z) in (low.x..=high.x).flat_map(|x| (low.y..=high.y).map(move |z| (x, z))) {
            let at = Vec2::new(x as f32, z as f32) * EVERY - a.xz();
            let one = at.perp_dot((c - a).xz()) / area;
            let other = (b - a).xz().perp_dot(at) / area;
            let up = a.y + (b.y - a.y) * one + (c.y - a.y) * other;
            let place = seen.entry(IVec2::new(x, z)).or_insert((f32::MIN, false));
            if one >= 0.0 && other >= 0.0 && one + other <= 1.0 && up > place.0 {
                *place = (up, colors[triangle[0]][3] > 63.0);
            }
        }
    }
    seen.retain(|_, (up, _)| *up > f32::MIN);
    seen
}

#[test]
fn a_roof_with_moss_has_it_from_near_and_from_far() {
    let mut count = 0;
    let mut bald = Vec::new();
    for (look, copies) in &MADE.looks {
        let [near, middle, far] = copies.each_ref().map(from_above);
        let mossy: Vec<_> = near.iter().filter(|(_, it)| it.1).collect();
        if mossy.len() < 50 {
            continue;
        }
        count += 1;
        // Where the simpler copy has a roof at all: it leaves out small ones.
        let share = |copy: &HashMap<IVec2, (f32, bool)>| {
            let there = mossy.iter().filter_map(|(at, (up, _))| {
                copy.get(at).filter(|it| (it.0 - up).abs() < 1.0).map(|it| it.1)
            });
            let there: Vec<bool> = there.collect();
            let kept = there.iter().filter(|it| **it).count();
            if there.is_empty() { 1.0 } else { kept as f32 / there.len() as f32 }
        };
        let (middle, far) = (share(&middle), share(&far));
        if middle.min(far) < 0.7 {
            bald.push(format!("{look:?}: {middle:.2} of its moss further, {far:.2} from far"));
        }
    }
    assert!(count > 20, "{count} looks have moss");
    assert!(bald.is_empty(), "{}", bald.join("\n"));
}
