//! Gives round things more triangles than their file has. Each new corner lies on the curve that the
//! normals of the old ones ask for, so tanks, tyres, sleeves and leaves lose their corners, and flat
//! sides and sharp edges stay as they are. Nothing more has to be downloaded.

use std::collections::HashMap;

use bevy::{
    mesh::{Indices, VertexAttributeValues},
    prelude::*,
};

/// Corners closer than this are the same one, in metres.
const SAME: f32 = 0.0002;
/// An edge gets a new corner when it bends at least this much, in metres and as a share of its
/// length. Less than that is flat to the eye.
const BENT: f32 = 0.0008;
const BENT_SHARE: f32 = 0.012;
/// No new corner lies further from the old edge than this share of its length.
const MOST_BENT: f32 = 0.16;
/// Nor further than this share of the width of the triangle. The long and narrow edge of a wall
/// turns towards the corner at each end, and would swell like a barrel between them.
const MOST_OF_THE_WIDTH: f32 = 0.4;
/// Someone with this many triangles is round already: the fine copy of a person or an animal. That of
/// a bird has 16,000.
const ROUND_ALREADY: usize = 15_000;

/// The new corners of one triangle: on its first side, from its first corner to its second one, and
/// so on. A side that is straight has none.
pub(crate) type NewCorners = [Option<Vec3>; 3];

/// Where new corners go, so that these triangles follow their normals.
pub(crate) fn new_corners(corners: &[[Vec3; 3]], normals: &[[Vec3; 3]]) -> Vec<NewCorners> {
    let name = |corner: Vec3| (corner / SAME).round().as_ivec3().to_array();
    let side_of = |at: usize, side: usize| {
        let (one, other) = (corners[at][side], corners[at][(side + 1) % 3]);
        let (from, to) = (name(one), name(other));
        (if from < to { (from, to) } else { (to, from) }, one, other)
    };
    // Both triangles of an edge must agree, or a gap opens between them: they take the mean.
    let mut bends: HashMap<_, (Vec3, f32)> = HashMap::new();
    for (at, normals) in normals.iter().enumerate() {
        let most = MOST_OF_THE_WIDTH * width(&corners[at]);
        for side in 0..3 {
            let (edge, one, other) = side_of(at, side);
            let way = other - one;
            let (from, to) = (normals[side], normals[(side + 1) % 3]);
            // The middle of the cubic curve of a curved point-normal triangle.
            let bend = (to * way.dot(to) - from * way.dot(from)) / 8.0;
            let sum = bends.entry(edge).or_default();
            sum.0 += bend.clamp_length_max(most.min(MOST_BENT * way.length()));
            sum.1 += 1.0;
        }
    }
    let of_side = |at: usize, side: usize| {
        let (edge, one, other) = side_of(at, side);
        let (sum, count) = bends.get(&edge)?;
        let bend = *sum / *count;
        let is_bent = bend.length() > BENT.max(BENT_SHARE * one.distance(other));
        is_bent.then(|| one.midpoint(other) + bend)
    };
    (0..corners.len()).map(|at| [0, 1, 2].map(|side| of_side(at, side))).collect()
}

/// How wide a triangle is, measured across its longest side.
fn width([a, b, c]: &[Vec3; 3]) -> f32 {
    let longest = a.distance(*b).max(b.distance(*c)).max(c.distance(*a));
    (b - a).cross(c - a).length() / longest.max(1e-6)
}

/// The triangles that replace one with these new corners. The numbers 0 to 2 are its own corners,
/// and 3 to 5 the new ones on its sides.
pub(crate) fn pieces(new: &NewCorners) -> Vec<[usize; 3]> {
    let has: [bool; 3] = [0, 1, 2].map(|side| new[side].is_some());
    // Turned, so that only four cases are left.
    let turned = |by: usize, pieces: &[[usize; 3]]| {
        let place = |it: usize| if it < 3 { (it + by) % 3 } else { 3 + (it - 3 + by) % 3 };
        pieces.iter().map(|it| it.map(place)).collect()
    };
    match has.iter().filter(|it| **it).count() {
        0 => vec![[0, 1, 2]],
        1 => {
            let side = has.iter().position(|it| *it).unwrap_or(0);
            turned(side, &[[0, 3, 2], [3, 1, 2]])
        }
        2 => {
            let straight = has.iter().position(|it| !*it).unwrap_or(0);
            turned((straight + 1) % 3, &[[3, 1, 4], [0, 3, 4], [0, 4, 2]])
        }
        _ => vec![[0, 3, 5], [3, 1, 4], [5, 4, 2], [3, 4, 5]],
    }
}

/// More triangles for the round parts of a mesh from a file, with its bones and its texture. Nothing
/// for a fine copy with bones, because many people and animals near the camera would cost too much.
pub(crate) fn rounder(mesh: &Mesh) -> Option<Mesh> {
    let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
    let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)?.as_float3()?;
    let order: Vec<usize> = match mesh.indices() {
        Some(order) => order.iter().collect(),
        None => (0..corners.len()).collect(),
    };
    if order.len() / 3 >= ROUND_ALREADY && mesh.contains_attribute(Mesh::ATTRIBUTE_JOINT_INDEX) {
        return None;
    }
    let (triangles, _) = order.as_chunks::<3>();
    let of = |all: &[[f32; 3]]| -> Vec<[Vec3; 3]> {
        triangles.iter().map(|it| it.map(|at| Vec3::from(all[at]))).collect()
    };
    let new = new_corners(&of(corners), &of(normals));
    if new.iter().flatten().all(Option::is_none) {
        return None;
    }

    // Each new corner of the file: the two old ones it lies between, and its place.
    let mut added: Vec<(usize, usize, Vec3)> = Vec::new();
    let mut known: HashMap<(usize, usize), usize> = HashMap::new();
    let mut fine = Vec::with_capacity(order.len() * 3);
    for (triangle, new) in triangles.iter().zip(&new) {
        let on_side = [0, 1, 2].map(|side| {
            let (from, to) = (triangle[side], triangle[(side + 1) % 3]);
            new[side].map(|place| {
                *known.entry((from.min(to), from.max(to))).or_insert_with(|| {
                    added.push((from, to, place));
                    corners.len() + added.len() - 1
                })
            })
        });
        for piece in pieces(new) {
            for at in piece {
                let corner = if at < 3 { Some(triangle[at]) } else { on_side[at - 3] };
                fine.push(corner? as u32);
            }
        }
    }

    let mut round = mesh.clone();
    // Each kind of number has its own way to lie between two others.
    for (kind, values) in round.attributes_mut() {
        if kind.id == Mesh::ATTRIBUTE_JOINT_INDEX.id || kind.id == Mesh::ATTRIBUTE_JOINT_WEIGHT.id {
            continue;
        }
        between(values, &added, kind.id == Mesh::ATTRIBUTE_POSITION.id)?;
    }
    let normals = round.attribute(Mesh::ATTRIBUTE_NORMAL)?.as_float3()?;
    let normals: Vec<_> =
        normals.iter().map(|it| Vec3::from(*it).normalize_or(Vec3::Y).to_array()).collect();
    round.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    share_the_bones(&mut round, &added)?;
    round.insert_indices(Indices::U32(fine));
    Some(round)
}

fn between(
    values: &mut VertexAttributeValues,
    added: &[(usize, usize, Vec3)],
    is_place: bool,
) -> Option<()> {
    fn halfway<const N: usize>(all: &mut Vec<[f32; N]>, added: &[(usize, usize, Vec3)]) {
        for &(one, other, _) in added {
            let middle = std::array::from_fn(|at| f32::midpoint(all[one][at], all[other][at]));
            all.push(middle);
        }
    }
    match values {
        VertexAttributeValues::Float32x3(all) if is_place => {
            all.extend(added.iter().map(|it| it.2.to_array()));
        }
        VertexAttributeValues::Float32x2(all) => halfway(all, added),
        VertexAttributeValues::Float32x3(all) => halfway(all, added),
        VertexAttributeValues::Float32x4(all) => halfway(all, added),
        // A file with other kinds of numbers keeps its own triangles.
        _ => return None,
    }
    Some(())
}

/// A new corner follows the bones of both its neighbours, the four strongest of them.
fn share_the_bones(mesh: &mut Mesh, added: &[(usize, usize, Vec3)]) -> Option<()> {
    let Some(bones) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX) else { return Some(()) };
    let VertexAttributeValues::Uint16x4(bones) = bones else { return None };
    let VertexAttributeValues::Float32x4(weights) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)?
    else {
        return None;
    };
    let (mut bones, mut weights) = (bones.clone(), weights.clone());
    for &(one, other, _) in added {
        let mut both: Vec<(u16, f32)> = Vec::with_capacity(8);
        for corner in [one, other] {
            for (bone, weight) in bones[corner].into_iter().zip(weights[corner]) {
                match both.iter_mut().find(|it| it.0 == bone) {
                    Some(it) => it.1 += weight,
                    None => both.push((bone, weight)),
                }
            }
        }
        both.sort_by(|one, other| other.1.total_cmp(&one.1));
        both.resize(4, (0, 0.0));
        let all: f32 = both.iter().map(|it| it.1).sum::<f32>().max(1e-6);
        bones.push(std::array::from_fn(|at| both[at].0));
        weights.push(std::array::from_fn(|at| both[at].1 / all));
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, VertexAttributeValues::Uint16x4(bones));
    mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights);
    Some(())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn triangles(mesh: &Mesh) -> Vec<[Vec3; 3]> {
        mesh.triangles().unwrap().map(|it| it.vertices).collect()
    }

    #[test]
    fn a_ball_gets_closer_to_a_real_one_and_has_no_gap() {
        let ball = Sphere::new(1.0).mesh().ico(1).unwrap();
        let round = rounder(&ball).unwrap();
        let inside = |mesh: &Mesh| {
            let middles = triangles(mesh).into_iter().map(|it| it.iter().sum::<Vec3>() / 3.0);
            middles.map(Vec3::length).fold(f32::MAX, f32::min)
        };
        assert_eq!(triangles(&round).len(), 4 * triangles(&ball).len());
        assert!(inside(&round) > 0.97 && inside(&ball) < 0.95, "{}", inside(&round));
        let name = |at: Vec3| (at * 1e4).round().as_ivec3().to_array();
        let mut open = HashSet::new();
        for [a, b, c] in triangles(&round) {
            for (from, to) in [(a, b), (b, c), (c, a)] {
                if !open.remove(&(name(to), name(from))) {
                    open.insert((name(from), name(to)));
                }
            }
        }
        assert!(open.is_empty(), "{} edges are open", open.len());
    }

    #[test]
    fn a_box_gets_no_more_triangles() {
        assert!(rounder(&Mesh::from(Cuboid::new(1.0, 2.0, 3.0))).is_none());
    }

    #[test]
    fn a_fine_person_gets_no_more_triangles() {
        let with_bones = |cuts: u32| {
            let ball = Sphere::new(1.0).mesh().ico(cuts).unwrap();
            let corners = ball.count_vertices();
            ball.with_inserted_attribute(
                Mesh::ATTRIBUTE_JOINT_INDEX,
                VertexAttributeValues::Uint16x4(vec![[0; 4]; corners]),
            )
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_JOINT_WEIGHT,
                vec![[1.0, 0.0, 0.0, 0.0]; corners],
            )
        };
        assert!(rounder(&with_bones(4)).is_some());
        assert!(rounder(&with_bones(40)).is_none());
    }

    #[test]
    fn the_soft_edge_of_a_long_wall_stays_straight() {
        // One edge of a wall, 4 m long and 4 cm wide, whose light turns at both of its ends.
        let [a, b] = [Vec3::ZERO, Vec3::X * 4.0];
        let [c, d] = [Vec3::new(4.0, 0.03, 0.03), Vec3::new(0.0, 0.03, 0.03)];
        let end = |way: f32| Vec3::new(way, 1.0, -1.0).normalize();
        let normals = [[end(-1.0), end(1.0), end(1.0)], [end(-1.0), end(1.0), end(-1.0)]];
        let new = new_corners(&[[a, b, c], [a, c, d]], &normals);
        assert!(new.iter().all(|it| it.iter().all(Option::is_none)), "{new:?}");
    }

    #[test]
    fn every_way_to_cut_a_triangle_covers_all_of_it() {
        let own = [Vec2::ZERO, Vec2::X, Vec2::Y];
        for number in 0..8u8 {
            let new = [0, 1, 2].map(|side| (number >> side & 1 == 1).then_some(Vec3::ZERO));
            let places = [0, 1, 2, 3, 4, 5].map(|at: usize| {
                if at < 3 { own[at] } else { own[at - 3].midpoint(own[(at - 2) % 3]) }
            });
            let area = |[a, b, c]: [usize; 3]| {
                (places[b] - places[a]).perp_dot(places[c] - places[a]) / 2.0
            };
            let areas: Vec<f32> = pieces(&new).into_iter().map(area).collect();
            assert!(areas.iter().all(|it| *it > 0.0), "{number}: {areas:?}");
            assert!((areas.iter().sum::<f32>() - 0.5).abs() < 1e-6, "{number}: {areas:?}");
        }
    }
}
