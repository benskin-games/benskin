//! What makes the triangles look good up close: what each one is made of, the light that flows over
//! round things, the shade in the corners, and more triangles where a tier has room for them.

use std::collections::HashMap;

use bevy::prelude::*;

use super::{
    Part, SAME, Soup, Triangle,
    dress::slab::Slab,
    stuff::{Of, stuff_of},
};
use crate::{
    finish::{ROUND, Stuff},
    patch, round,
    shade::Tree,
    smooth, work,
};

/// A smaller triangle than this may belong to something round, in square metres.
const ROUND_FACE: f32 = 0.12;
/// A crown has so few triangles that even its neighbours turn far away from each other, in radians.
/// The two sides of one leaf turn further.
const ROUND_LEAVES: f32 = 1.9;
/// How far from its edge the light of a corner is measured, in metres.
const INSIDE_THE_FACE: f32 = 0.03;
/// Triangles are cut until no side is longer than this, in metres, unless they are narrow.
const LONGEST_SIDE: f32 = 1.3;
const WIDE_ENOUGH: f32 = 0.12;
/// A long part is this many times longer than wide.
const LONG: f32 = 1.5;
/// A flat sheet has no more sides than this, also when a roof cuts it at an angle.
const SIDES_OF_A_SLAB: usize = 7;
/// One side of a rib is narrower than this, in metres.
const NARROW: f32 = 0.2;

impl Triangle {
    /// Whether the light falls on it as on a flat one.
    fn is_flat(&self) -> bool {
        let face = self.cross().normalize_or_zero();
        self.normals.iter().all(|normal| normal.dot(face) > 0.9999)
    }
}

impl Part {
    /// The direction in which it is longest.
    fn longest_way(&self) -> Vec3 {
        let middle = self.middle();
        // Each step turns the guess towards the way in which the corners lie furthest apart.
        let mut way = self.size().normalize_or(Vec3::Y);
        for _ in 0..12 {
            let corners = self.triangles.iter().flat_map(|it| it.corners);
            let pull: Vec3 = corners.map(|it| (it - middle) * (it - middle).dot(way)).sum();
            way = pull.normalize_or(way);
        }
        way
    }

    /// Its length along a direction.
    fn length_along(&self, way: Vec3) -> f32 {
        let along = || self.triangles.iter().flat_map(|it| it.corners).map(|it| it.dot(way));
        along().fold(f32::MIN, f32::max) - along().fold(f32::MAX, f32::min)
    }

    /// The larger of its two other sides, once `way` is its length.
    fn width_across(&self, way: Vec3) -> f32 {
        let sides = way.any_orthonormal_pair();
        self.length_along(sides.0).max(self.length_along(sides.1))
    }

    fn is_long(&self, way: Vec3) -> bool {
        self.length_along(way) > LONG * self.width_across(way)
    }

    /// Whether some of its large faces slope.
    fn is_a_roof(&self) -> bool {
        self.triangles
            .iter()
            .map(Triangle::cross)
            .any(|it| it.length() > ROUND_FACE && (0.35..0.98).contains(&it.normalize_or_zero().y))
    }

    /// Whether it is as small as a stone, and has many sides that look in all directions.
    fn is_a_stone(&self) -> bool {
        let size = self.size();
        let mut ways: Vec<Vec3> = Vec::new();
        for way in self.triangles.iter().map(|it| it.cross().normalize_or_zero()) {
            if ways.iter().all(|it| it.dot(way) < 0.99) {
                ways.push(way);
            }
        }
        size.max_element() < 0.7
            && ways.len() > 10
            && ways.iter().filter(|it| it.y.abs() < 0.95).count() > ways.len() - 2
            && ways.iter().filter(|it| it.y.abs() < 0.05).count() < 3
    }

    /// Whether its file already has the ribs of a sheet: its narrow faces look in many directions.
    fn has_ribs(&self) -> bool {
        let mut ways: Vec<Vec3> = Vec::new();
        let narrow = self.triangles.iter().filter(|it| it.width() < NARROW);
        for way in narrow.map(|it| it.cross().normalize_or_zero()) {
            if ways.len() <= SIDES_OF_A_SLAB && ways.iter().all(|it| it.dot(way) < 0.99) {
                ways.push(way);
            }
        }
        ways.len() > SIDES_OF_A_SLAB
    }
}

impl Soup {
    /// Finds out what each part is made of, by its colour and its shape, lets the light flow over
    /// the round ones, and darkens the corners that see little of the sky.
    #[cfg(test)]
    pub(crate) fn finished(&self, is_plant: bool) -> Self {
        work::now(self.finishing(is_plant))
    }

    /// The same as [`Soup::finished`], with pauses.
    pub(crate) async fn finishing(&self, is_plant: bool) -> Self {
        self.unlit(is_plant).await.lit().await
    }

    /// The same without the shade in the corners, for a copy that soon gets other corners.
    pub(crate) async fn unlit(&self, is_plant: bool) -> Self {
        let mut all: Vec<Triangle> = Vec::with_capacity(self.len());
        // For each triangle, whether it belongs to a stone, or to the crown of a plant.
        let mut is_a_lump: Vec<bool> = Vec::with_capacity(self.len());
        for part in self.parts() {
            work::pause().await;
            let along = part.longest_way();
            let is_round = if is_plant { !part.is_long(along) } else { part.is_a_stone() };
            is_a_lump.resize(all.len() + part.triangles.len(), is_round);
            let has_ribs = part.has_ribs();
            let of = Of {
                across: part.width_across(along),
                size: part.size(),
                is_plant,
                is_a_box: Slab::around(&part).is_some(),
                is_a_roof: part.is_a_roof(),
            };
            all.extend(part.triangles.iter().map(|it| {
                let normal = it.cross().normalize_or_zero();
                let stuff = match it.stuff {
                    Stuff::Plain if it.is_known => Stuff::Plain,
                    Stuff::Plain => match stuff_of(it.color, normal, of) {
                        Stuff::Sheet if is_round => Stuff::Concrete,
                        Stuff::Sheet if has_ribs => Stuff::RibbedSheet,
                        other => other,
                    },
                    known => known,
                };
                // A sheet or a board says its own way. On all others, up is up.
                let is_long = part.is_long(along)
                    && matches!(stuff, Stuff::Sheet | Stuff::RibbedSheet | Stuff::Wood);
                let way = match stuff {
                    // The boards of a wall lie on each other.
                    Stuff::Boards => Vec3::Y.cross(normal),
                    // The rain runs down between the ribs of a wall.
                    Stuff::Sheet if normal.y.abs() < 0.3 && part.size().y > 1.0 => Vec3::Y,
                    _ if is_long => along,
                    _ => Vec3::Y,
                };
                let on_the_face = way - normal * way.dot(normal);
                let along = on_the_face.try_normalize().unwrap_or(normal.any_orthonormal_vector());
                Triangle { stuff, along, ..*it }
            }));
        }
        let corners: Vec<_> = all.iter().map(|it| it.corners).collect();
        // The two slopes of a roof also turn little from one to the other, but they are large.
        let most = |at: usize| match all[at].stuff {
            Stuff::Leaves | Stuff::Concrete if is_a_lump[at] => ROUND_LEAVES,
            // The game made its ribs, with the light that they need.
            Stuff::RibbedSheet if all[at].is_known => 0.0,
            _ if is_plant || all[at].cross().length() < ROUND_FACE => ROUND,
            _ => 0.0,
        };
        let normals = smooth::normals(&corners, most);
        for (triangle, normals) in all.iter_mut().zip(normals) {
            // A model that is smooth in its file knows better.
            if triangle.is_flat() {
                triangle.normals = normals;
            }
        }
        Self(all)
    }

    /// The dark patch that it leaves on the ground.
    pub(crate) fn patch(&self) -> Option<Mesh> {
        patch::patch_under(&Tree::new(self.0.iter().map(|it| it.corners).collect()))
    }

    /// Darkens the corners that see little of the sky. This takes the longest of all.
    async fn lit(mut self) -> Self {
        work::pause().await;
        let tree = Tree::new(self.0.iter().map(|it| it.corners).collect());
        work::pause().await;
        let mut known: HashMap<([i32; 3], [i32; 3]), f32> = HashMap::new();
        for triangle in &mut self.0 {
            work::pause().await;
            let middle = triangle.corners.iter().sum::<Vec3>() / 3.0;
            let is_flat = triangle.is_flat();
            triangle.light = [0, 1, 2].map(|at| {
                // Of a round thing, neighbours share the normal, and so the shade.
                let (corner, normal) = (triangle.corners[at], triangle.normals[at]);
                let near = |it: Vec3, step: f32| (it / step).round().to_array().map(|it| it as i32);
                // One measure is enough for the ribs of a sheet that lie beside each other, and for
                // the small steps of a round edge.
                let (place, turn) = if triangle.is_known && triangle.stuff == Stuff::RibbedSheet {
                    (0.3, 0.8)
                } else if is_flat {
                    (0.001, 0.01)
                } else {
                    (0.04, 0.4)
                };
                let key = (near(corner, place), near(normal, turn));
                // Right on an edge, half of the rays would start inside the next wall.
                let inside = corner + (middle - corner).clamp_length_max(INSIDE_THE_FACE);
                *known.entry(key).or_insert_with(|| tree.light_at(inside, normal))
            });
        }
        self.blend_the_leaves();
        self
    }

    /// A crown is painted light above and dark below, triangle by triangle. This turns the step
    /// between two of them into a slow change.
    fn blend_the_leaves(&mut self) {
        let name = |corner: Vec3| (corner / SAME).round().as_ivec3();
        let bright = |it: &Triangle| it.color[1].max(1e-3);
        let is_round = |it: &&mut Triangle| it.stuff == Stuff::Leaves && !it.is_flat();
        let mut around: HashMap<IVec3, (f32, f32)> = HashMap::new();
        for triangle in self.0.iter_mut().filter(is_round) {
            for corner in triangle.corners {
                let (sum, count) = around.entry(name(corner)).or_default();
                *sum += bright(triangle);
                *count += 1.0;
            }
        }
        for triangle in self.0.iter_mut().filter(is_round) {
            let own = bright(triangle);
            for (light, corner) in triangle.light.iter_mut().zip(triangle.corners) {
                let (sum, count) = around[&name(corner)];
                *light *= sum / count / own;
            }
        }
    }

    /// The same shape with its round parts rounder: more triangles than the file has.
    pub(crate) fn rounder(&self) -> Self {
        let corners: Vec<_> = self.0.iter().map(|it| it.corners).collect();
        let normals: Vec<_> = self.0.iter().map(|it| it.normals).collect();
        let new = round::new_corners(&corners, &normals);
        let pieces = self.0.iter().zip(&new).flat_map(|(old, new)| {
            // The game gave it as many as it needs.
            let new = if old.is_known { &[None; 3] } else { new };
            let place = |at: usize| {
                let side = at.wrapping_sub(3);
                let next = (side.wrapping_add(1)) % 3;
                match new.get(side).copied().flatten() {
                    Some(corner) => {
                        let normal = old.normals[side] + old.normals[next];
                        let light = old.light[side].midpoint(old.light[next]);
                        (corner, normal.normalize_or(old.normals[side]), light)
                    }
                    None => (old.corners[at % 3], old.normals[at % 3], old.light[at % 3]),
                }
            };
            round::pieces(new).into_iter().map(move |piece| {
                let [a, b, c] = piece.map(place);
                Triangle {
                    corners: [a.0, b.0, c.0],
                    normals: [a.1, b.1, c.1],
                    light: [a.2, b.2, c.2],
                    ..*old
                }
            })
        });
        Self(pieces.collect())
    }

    /// The same shape in smaller triangles, so that the shade at the foot of a wall stays there.
    pub(crate) async fn finer(&self) -> Self {
        self.cut(LONGEST_SIDE).lit().await
    }

    /// The same as [`Soup::finer`], in larger triangles when it would take more than `most`: the
    /// walls of a tall office hold thousands of small ones, and their shade is only at their foot.
    pub(crate) async fn finer_within(&self, most: usize) -> Self {
        let mut longest = LONGEST_SIDE;
        let mut fine = self.cut(longest);
        while fine.len() > most.max(self.len()) {
            longest *= 1.25;
            work::pause().await;
            fine = self.cut(longest);
        }
        fine.lit().await
    }

    /// The same shape in triangles whose sides are no longer than this, unless they are narrow.
    fn cut(&self, longest_side: f32) -> Self {
        let mut fine = Vec::with_capacity(self.len() * 2);
        let mut waiting: Vec<Triangle> = self.0.iter().rev().copied().collect();
        while let Some(triangle) = waiting.pop() {
            let [a, b, c] = triangle.corners;
            let sides = [a.distance(b), b.distance(c), c.distance(a)];
            let longest = (0..3).max_by(|&one, &other| sides[one].total_cmp(&sides[other]));
            let first = longest.unwrap_or(0);
            // Only its longest side: the triangle beyond it cuts the same one at the same place.
            if sides[first] < longest_side || triangle.width() < WIDE_ENOUGH {
                fine.push(triangle);
                continue;
            }
            let [from, to, apex] = [0, 1, 2].map(|step| (first + step) % 3);
            let halves = |keeps: usize, moves: usize| {
                let mut half = triangle;
                half.corners[moves] = triangle.corners[moves].midpoint(triangle.corners[keeps]);
                half.normals[moves] = (triangle.normals[moves] + triangle.normals[keeps])
                    .normalize_or(triangle.normals[moves]);
                half
            };
            debug_assert!(apex != from && apex != to);
            waiting.push(halves(from, to));
            waiting.push(halves(to, from));
        }
        Self(fine)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: [f32; 4] = [1.0; 4];

    fn wall() -> Soup {
        Soup::boxed(Vec3::Y * 2.0, Vec3::new(8.0, 4.0, 0.2), WHITE)
    }

    #[test]
    fn a_copy_that_would_be_too_large_gets_larger_triangles() {
        let wall = wall().finished(false);
        let whole = work::now(wall.finer()).len();
        let most = whole / 2;
        let (small, enough) =
            (work::now(wall.finer_within(most)), work::now(wall.finer_within(usize::MAX)));
        assert!((wall.len()..=most).contains(&small.len()), "{} of {most}", small.len());
        assert_eq!(enough.len(), whole);
        assert_eq!(work::now(wall.finer_within(0)).len(), wall.len());
    }

    #[test]
    fn a_wall_is_darker_at_its_foot_than_at_its_top() {
        let fine = work::now(wall().finished(false).finer());
        let light = |up: f32| {
            let corners = fine.0.iter().flat_map(|it| it.corners.into_iter().zip(it.light));
            let there = corners.filter(|(at, _)| (at.y - up).abs() < 0.01).map(|(_, light)| light);
            there.fold(0.0, f32::max)
        };
        assert!(light(0.0) < 0.8 && light(4.0) > 0.95, "{} {}", light(0.0), light(4.0));
    }

    #[test]
    fn a_finer_wall_stands_where_the_plain_one_does() {
        let (plain, fine) = (wall(), work::now(wall().finer()));
        let area = |soup: &Soup| soup.0.iter().map(|it| it.cross().length()).sum::<f32>();
        assert!(fine.len() > plain.len());
        assert!((area(&plain) - area(&fine)).abs() < 0.01);
    }

    #[test]
    fn a_flat_wall_gets_no_rounder() {
        let plain = wall().finished(false);
        assert_eq!(plain.rounder().len(), plain.len());
    }

    #[test]
    fn a_model_that_is_smooth_in_its_file_keeps_its_light() {
        let mut fruit = Soup::boxed(Vec3::Y, Vec3::ONE, WHITE);
        for triangle in &mut fruit.0 {
            triangle.normals = triangle.corners.map(|corner| (corner - Vec3::Y).normalize());
        }
        let finished = fruit.finished(false);
        for triangle in &finished.0 {
            for (corner, normal) in triangle.corners.iter().zip(triangle.normals) {
                assert!((corner - Vec3::Y).normalize().dot(normal) > 0.999);
            }
        }
    }

    #[test]
    fn a_sheet_with_ribs_in_its_file_gets_no_second_set() {
        let grey = Color::srgb_u8(0xa9, 0xb4, 0xb8).to_linear().to_f32_array();
        let flat = Soup::boxed(Vec3::Y, Vec3::new(0.8, 0.02, 3.0), grey);
        assert!(flat.finished(false).0.iter().all(|it| it.stuff == Stuff::Sheet));
        // The two slopes of one rib have another angle than those of the next.
        let mut ribbed = flat;
        for rib in 0..4u8 {
            let turn = Quat::from_rotation_z(0.2 + 0.15 * f32::from(rib));
            let board = Soup::boxed(Vec3::ZERO, Vec3::new(0.8, 0.02, 3.0), grey);
            ribbed.add(&board, Transform::from_xyz(0.0, 1.0, 0.0).with_rotation(turn));
        }
        assert!(Part::new(ribbed.0).has_ribs());
    }
}
