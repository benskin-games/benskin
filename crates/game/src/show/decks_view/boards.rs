//! The shapes of the planks, of the beam along their edge, and of the posts.

use std::{collections::BTreeMap, f32::consts::TAU};

use benskin_sim::water::{Board, Bridge, DeckKind, Edge, LEVEL, Waters};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::wood::WIDE;
use crate::ground::decks::SLOPE;

/// How high the beam along the edge is, in metres. The posts start behind it.
const BEAM: f32 = 0.17;
/// From one post to the next, in metres.
const APART: f32 = 3.2;
/// Half as thick as the thinnest and the thickest post, in metres.
const THICK: (f32, f32) = (0.055, 0.09);
/// So far outside the edge a post stands, in metres.
const BESIDE: f32 = 0.05;
/// Sides of a post.
const SIDES: u8 = 5;
/// One post in so many goes up over the planks: people tie their pirogues to it.
const TIED: usize = 4;
/// How high such a post is over the planks, in metres.
const OVER: (f32, f32) = (0.3, 0.75);
/// Nobody sees deeper into the brown water, in metres.
const SEEN: f32 = 0.5;

/// Some faces, with the place of each corner on the picture of the wood.
#[derive(Default)]
struct Faces {
    corners: Vec<Vec3>,
    normals: Vec<Vec3>,
    places: Vec<Vec2>,
    colors: Vec<Vec4>,
    triangles: Vec<u32>,
}

impl Faces {
    /// Adds a convex face, counter-clockwise from the side that one sees.
    fn add(&mut self, corners: impl IntoIterator<Item = (Vec3, Vec3, Vec2)>, shade: f32) {
        let first = self.corners.len() as u32;
        for (corner, normal, place) in corners {
            self.corners.push(corner);
            self.normals.push(normal);
            self.places.push(place / WIDE);
            self.colors.push(Vec3::splat(shade).extend(1.0));
        }
        let count = self.corners.len() as u32 - first;
        self.triangles.extend((2..count).flat_map(|it| [first, first + it - 1, first + it]));
    }

    fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.places)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.triangles))
    }
}

/// The faces in each square of the map with this side.
struct Squares(f32, BTreeMap<(i32, i32), Faces>);

impl Squares {
    /// The faces of the square around a place, and the middle of the square.
    fn around(&mut self, at: Vec2) -> (&mut Faces, Vec3) {
        let square = (at / self.0).floor();
        let middle = (square + 0.5) * self.0;
        (self.1.entry(square.as_ivec2().into()).or_default(), middle.extend(0.0).xzy())
    }

    fn meshes(self) -> Vec<(Vec2, Mesh)> {
        let middle = |(x, z): (i32, i32)| (IVec2::new(x, z).as_vec2() + 0.5) * self.0;
        self.1.into_iter().map(|(square, faces)| (middle(square), faces.mesh())).collect()
    }
}

/// A number from 0 to 1 that belongs to a place.
fn luck(at: Vec2) -> f32 {
    ((at.x * 12.9898 + at.y * 78.233).sin() * 43_758.547).rem_euclid(1.0)
}

/// The planks and the beam along their edge, in squares with this side.
pub(super) fn planks(boards: &[Board], edges: &[Edge], side: f32) -> Vec<(Vec2, Mesh)> {
    let mut squares = Squares(side, BTreeMap::new());
    for board in boards {
        let corners = board.corners.iter().copied().map(Vec2::from);
        let middle = corners.clone().sum::<Vec2>() / board.corners.len() as f32;
        let ahead = Vec2::from(board.ahead);
        // Each deck starts at another place of the picture, and is older or newer.
        let own = luck(ahead * 17.0 + ahead.perp() * middle.dot(ahead.perp()).round());
        let shade = if board.kind == DeckKind::Walk { 0.86 } else { 0.7 } + 0.2 * own;
        let (faces, origin) = squares.around(middle);
        let face = corners.map(|at| {
            let place = Vec2::new(at.dot(ahead), at.dot(ahead.perp()) + own * WIDE);
            (Vec3::new(at.x, Bridge::HEIGHT, at.y) - origin, Vec3::Y, place)
        });
        faces.add(face, shade);
    }
    for edge in edges {
        let (from, to, out) = (Vec2::from(edge.from), Vec2::from(edge.to), Vec2::from(edge.out));
        let long = from.distance(to);
        // On land the planks end in a short slope, and over the water in a beam.
        let (away, down) = if edge.is_on_land { (SLOPE, 0.16) } else { (0.0, BEAM) };
        let normal = Vec3::new(out.x * down, away, out.y * down).normalize();
        let (faces, origin) = squares.around(from.midpoint(to));
        let top = |at: Vec2| Vec3::new(at.x, Bridge::HEIGHT, at.y) - origin;
        let foot = |at: Vec2| top(at + out * away) - Vec3::Y * down;
        let high = away.hypot(down) + 0.01;
        // The grain follows the beam, and one plank of the picture is as high as it is.
        let face = [
            (top(from), normal, Vec2::new(0.01, 0.0)),
            (foot(from), normal, Vec2::new(high, 0.0)),
            (foot(to), normal, Vec2::new(high, long)),
            (top(to), normal, Vec2::new(0.01, long)),
        ];
        faces.add(face, if edge.is_on_land { 0.8 } else { 0.62 });
    }
    squares.meshes()
}

/// The posts under the edges over the water, in squares with this side.
pub(super) fn posts(waters: &Waters, edges: &[Edge], side: f32) -> Vec<(Vec2, Mesh)> {
    let mut squares = Squares(side, BTreeMap::new());
    let mut number = 0;
    // The way since the last post goes on around a corner.
    let mut since = 0.0;
    let mut last = Vec2::MAX;
    for edge in edges.iter().filter(|it| !it.is_on_land) {
        let (from, to, out) = (Vec2::from(edge.from), Vec2::from(edge.to), Vec2::from(edge.out));
        if from.distance(last) > 0.1 {
            since = APART;
        }
        last = to;
        let (long, ahead) = (from.distance(to), (to - from).normalize_or_zero());
        let mut along = APART - since;
        while along <= long {
            let at = from + ahead * along + out * BESIDE;
            along += APART;
            let bed = waters.bed(at.x, at.y);
            let (one, other) = (luck(at), luck(at + 3.7));
            number += 1;
            let over = if number % TIED == 0 { OVER.0.lerp(OVER.1, other) } else { -0.01 };
            let (faces, origin) = squares.around(at);
            let foot = bed.max(LEVEL - SEEN) - 0.05;
            let post = Post {
                foot: Vec3::new(at.x, foot, at.y) - origin,
                top: Vec3::new(at.x, Bridge::HEIGHT + over, at.y) - origin
                    // No post is quite upright, but none leans over the planks.
                    + Vec3::new(out.x, 0.0, out.y) * 0.07 * one,
                half: THICK.0.lerp(THICK.1, other),
                shade: 0.5 + 0.25 * one,
            };
            post.add_to(faces);
        }
        since = long - (along - APART);
    }
    squares.meshes()
}

struct Post {
    foot: Vec3,
    top: Vec3,
    half: f32,
    shade: f32,
}

impl Post {
    fn add_to(&self, faces: &mut Faces) {
        let around = |side: u8| {
            let (sin, cos) = (f32::from(side) / f32::from(SIDES) * TAU).sin_cos();
            Vec3::new(cos, 0.0, sin)
        };
        let high = self.top.y - self.foot.y;
        for side in 0..SIDES {
            let (one, next) = (around(side + 1), around(side));
            let place = |side: u8, along: f32| Vec2::new(0.03 + f32::from(side) * 0.024, along);
            faces.add(
                [
                    (self.top + one * self.half, one, place(side + 1, 0.0)),
                    (self.foot + one * self.half, one, place(side + 1, high)),
                    (self.foot + next * self.half, next, place(side, high)),
                    (self.top + next * self.half, next, place(side, 0.0)),
                ],
                self.shade,
            );
        }
        let lid = (0..SIDES).rev().map(|side| {
            let out = around(side) * self.half;
            (self.top + out, Vec3::Y, Vec2::new(out.x, out.z) + 0.1)
        });
        faces.add(lid, self.shade * 1.2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The faces look at who stands outside of a thing.
    fn looks_along_its_normals(faces: &Faces) -> bool {
        faces.triangles.chunks(3).all(|it| {
            let [one, two, three] = [0, 1, 2].map(|at| faces.corners[it[at] as usize]);
            (two - one).cross(three - one).dot(faces.normals[it[0] as usize]) > 0.0
        })
    }

    #[test]
    fn a_post_looks_out_on_all_sides() {
        let mut faces = Faces::default();
        let post = Post { foot: Vec3::NEG_Y, top: Vec3::ZERO, half: 0.1, shade: 1.0 };
        post.add_to(&mut faces);
        assert!(looks_along_its_normals(&faces));
    }

    #[test]
    fn planks_look_up_and_beams_look_out() {
        let square = vec![(0.0, 0.0), (0.0, 2.0), (2.0, 2.0), (2.0, 0.0)];
        let board = Board { corners: square, ahead: (1.0, 0.0), kind: DeckKind::Walk };
        let edge =
            |is_on_land| Edge { from: (0.0, 2.0), to: (2.0, 2.0), out: (0.0, 1.0), is_on_land };
        for mesh in planks(&[board], &[edge(true), edge(false)], 60.0) {
            let read =
                |name| mesh.1.attribute(name).and_then(|it| it.as_float3()).unwrap().to_vec();
            let faces = Faces {
                corners: read(Mesh::ATTRIBUTE_POSITION).into_iter().map(Vec3::from).collect(),
                normals: read(Mesh::ATTRIBUTE_NORMAL).into_iter().map(Vec3::from).collect(),
                triangles: mesh.1.indices().unwrap().iter().map(|it| it as u32).collect(),
                ..default()
            };
            assert!(looks_along_its_normals(&faces));
        }
    }
}
