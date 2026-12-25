//! Takes the sharp edges off the boxes of a model. Nothing that hands or weather shaped ends in a
//! knife edge: a wall turns its corner in plaster, a board is worn, and a post is nearly round.

use bevy::prelude::*;

use super::{Part, Soup, Triangle, dress::slab::Slab};
use crate::{finish::Stuff, work};

/// The widest curve of an edge, in metres. A thinner thing has a share of half its thickness.
const WIDEST: f32 = 0.045;
const SHARE: f32 = 0.42;
/// The same share for a post. It is this many times longer than wide, and no wider than this, in
/// metres.
const POST_SHARE: f32 = 0.8;
const POST: (f32, f32) = (4.0, 0.36);
/// Nobody sees a curve smaller than this, in metres.
const LEAST: f32 = 0.004;

/// A letter of a sign is made of thin pieces shorter than twice this, in metres. Round edges would
/// show where one piece ends.
const SMALL: f32 = 0.15;

/// One corner and which way the surface looks there.
type Corner = (Vec3, Vec3);

impl Soup {
    /// The same shape, with each edge of its boxes turned into a curve.
    pub(crate) async fn softer(&self) -> Self {
        work::pause().await;
        let mut soft = Vec::with_capacity(self.len() * 2);
        for part in self.parts() {
            work::pause().await;
            soft.extend(softened(&part));
        }
        Self(soft)
    }
}

/// Whether it is a post or a pole. A row of blocks is as long, but lies flat and is not of wood.
fn is_a_post(slab: &Slab, part: &Part) -> bool {
    let [thin, middle, long] = slab.half;
    let stands = slab.ways[2].y.abs() > 0.5 || part.triangles[0].stuff == Stuff::Wood;
    stands && long > POST.0 * middle && middle < 1.4 * thin && 2.0 * middle < POST.1
}

/// How far the edges of a box curve, in metres, or nothing for one that stays as it is.
fn curve_of(slab: &Slab, part: &Part) -> Option<f32> {
    let is_curved = |it: &Triangle| {
        matches!(it.stuff, Stuff::RibbedSheet | Stuff::Leaves | Stuff::Glass)
            || it.normals.iter().any(|normal| normal.dot(it.cross().normalize_or_zero()) < 0.999)
    };
    if part.triangles.iter().any(is_curved) {
        return None;
    }
    let [thin, _, long] = slab.half;
    if long < SMALL && thin < SMALL / 5.0 {
        return None;
    }
    let curve = if is_a_post(slab, part) { POST_SHARE * thin } else { (SHARE * thin).min(WIDEST) };
    (curve > LEAST).then_some(curve)
}

fn softened(part: &Part) -> Vec<Triangle> {
    let plain = || part.triangles.clone();
    if !(10..=12).contains(&part.triangles.len()) {
        return plain();
    }
    let Some(slab) = Slab::around(part) else { return plain() };
    let Some(curve) = curve_of(&slab, part) else { return plain() };
    // The triangle that says what each side is made of. A side that nobody sees has none.
    let side = |axis: usize, sign: f32| {
        let way = slab.ways[axis] * sign;
        part.triangles.iter().find(|it| it.cross().normalize_or_zero().dot(way) > 0.999)
    };
    let sides: [[Option<&Triangle>; 2]; 3] =
        [0, 1, 2].map(|axis| [side(axis, -1.0), side(axis, 1.0)]);
    if sides.iter().flatten().flatten().count() * 2 != part.triangles.len() {
        return plain();
    }
    let is_a_post = is_a_post(&slab, part);
    let steps = if curve < 0.018 { 1 } else { 2 };
    let round = Round { slab, sides, curve, steps, is_a_post };
    let mut new = Vec::new();
    if is_a_post {
        for at in [[0, 0], [0, 1], [1, 0], [1, 1]] {
            round.add_an_edge(&mut new, 2, at);
        }
        for sign in [0, 1] {
            round.add_a_side(&mut new, 0, sign);
            round.add_a_side(&mut new, 1, sign);
            round.add_an_end(&mut new, sign);
        }
        return new;
    }
    for axis in 0..3 {
        for sign in [0, 1] {
            round.add_a_side(&mut new, axis, sign);
            for next in [0, 1] {
                round.add_an_edge(&mut new, axis, [sign, next]);
            }
        }
    }
    for corner in 0..8 {
        round.add_a_corner(&mut new, [corner & 1, corner >> 1 & 1, corner >> 2]);
    }
    new
}

/// A box that gets round edges.
struct Round<'a> {
    slab: Slab,
    /// For each of the three directions, the side against it and the one along it.
    sides: [[Option<&'a Triangle>; 2]; 3],
    curve: f32,
    /// Flat pieces from one side to the next.
    steps: u8,
    /// A post keeps its ends flat, or it would hang between the floor and the roof.
    is_a_post: bool,
}

impl Round<'_> {
    /// One of the six directions in which the box looks.
    fn way(&self, axis: usize, sign: usize) -> Vec3 {
        self.slab.ways[axis] * if sign == 1 { 1.0 } else { -1.0 }
    }

    /// How far from the middle the curve starts towards one side. A hidden side has no curve.
    fn reach(&self, axis: usize, sign: usize) -> f32 {
        let is_flat = self.sides[axis][sign].is_none() || (self.is_a_post && axis == 2);
        let curve = if is_flat { 0.0 } else { self.curve };
        self.slab.half[axis] - curve
    }

    /// The middle of the curve in one corner of the box.
    fn inner(&self, signs: [usize; 3]) -> Vec3 {
        let steps = (0..3).map(|axis| self.way(axis, signs[axis]) * self.reach(axis, signs[axis]));
        self.slab.middle + steps.sum::<Vec3>()
    }

    /// Triangles between these corners, whichever way round they come.
    fn add(&self, new: &mut Vec<Triangle>, like: &Triangle, corners: [Corner; 3]) {
        let mut corners = corners;
        let [a, b, c] = corners.map(|it| it.0);
        if (b - a).cross(c - a).dot(corners[0].1) < 0.0 {
            corners.swap(1, 2);
        }
        let is_flat = corners.iter().all(|it| it.1 == corners[0].1);
        new.push(Triangle {
            corners: corners.map(|it| it.0),
            normals: corners.map(|it| it.1),
            is_known: like.is_known || !is_flat,
            ..*like
        });
    }

    fn add_a_side(&self, new: &mut Vec<Triangle>, axis: usize, sign: usize) {
        let Some(like) = self.sides[axis][sign] else { return };
        let (one, other) = ((axis + 1) % 3, (axis + 2) % 3);
        let way = self.way(axis, sign);
        let corner = |at: [usize; 2]| {
            let mut signs = [sign; 3];
            (signs[one], signs[other]) = (at[0], at[1]);
            (self.inner(signs) + way * self.curve, way)
        };
        let [a, b, c, d] = [[0, 0], [1, 0], [1, 1], [0, 1]].map(corner);
        self.add(new, like, [a, b, c]);
        self.add(new, like, [a, c, d]);
    }

    /// The curve along `axis`, between two of the sides around it.
    fn add_an_edge(&self, new: &mut Vec<Triangle>, axis: usize, at: [usize; 2]) {
        let (one, other) = ((axis + 1) % 3, (axis + 2) % 3);
        let (Some(first), Some(second)) = (self.sides[one][at[0]], self.sides[other][at[1]]) else {
            return;
        };
        let corner = |step: u8, end: usize| {
            let mut signs = [end; 3];
            (signs[one], signs[other]) = (at[0], at[1]);
            let share = f32::from(step);
            let normal = self.way(one, at[0]) * (f32::from(self.steps) - share)
                + self.way(other, at[1]) * share;
            let normal = normal.normalize();
            (self.inner(signs) + normal * self.curve, normal)
        };
        for step in 0..self.steps {
            let like = if 2 * step < self.steps { first } else { second };
            let (a, b) = (corner(step, 0), corner(step, 1));
            let (c, d) = (corner(step + 1, 1), corner(step + 1, 0));
            self.add(new, like, [a, b, c]);
            self.add(new, like, [a, c, d]);
        }
    }

    /// The flat end of a post, with its four round corners.
    fn add_an_end(&self, new: &mut Vec<Triangle>, sign: usize) {
        let Some(like) = self.sides[2][sign] else { return };
        let way = self.way(2, sign);
        let mut around: Vec<Corner> = Vec::with_capacity(12);
        for (at, turns) in [([0, 0], true), ([1, 0], false), ([1, 1], true), ([0, 1], false)] {
            let inner = self.inner([at[0], at[1], sign]);
            let is_round = self.sides[0][at[0]].is_some() && self.sides[1][at[1]].is_some();
            let ways = [self.way(0, at[0]), self.way(1, at[1])];
            for step in 0..=self.steps {
                let share = f32::from(if turns { self.steps - step } else { step });
                let out = ways[0] * share + ways[1] * (f32::from(self.steps) - share);
                let out = if is_round { out.normalize() * self.curve } else { Vec3::ZERO };
                around.push((inner + out, way));
            }
        }
        for at in 1..around.len() - 1 {
            self.add(new, like, [around[0], around[at], around[at + 1]]);
        }
    }

    /// The part of a ball where three sides meet.
    fn add_a_corner(&self, new: &mut Vec<Triangle>, signs: [usize; 3]) {
        let ways = [0, 1, 2].map(|axis| self.way(axis, signs[axis]));
        let [Some(like), Some(_), Some(_)] = [0, 1, 2].map(|axis| self.sides[axis][signs[axis]])
        else {
            return;
        };
        let inner = self.inner(signs);
        // The three numbers add up to the number of steps, as on the edges.
        let corner = |one: u8, other: u8| {
            let last = self.steps - one - other;
            let shares = [one, other, last].map(f32::from);
            let normal = (0..3).map(|axis| ways[axis] * shares[axis]).sum::<Vec3>().normalize();
            (inner + normal * self.curve, normal)
        };
        for one in 0..self.steps {
            for other in 0..self.steps - one {
                let (a, b) = (corner(one, other), corner(one + 1, other));
                let c = corner(one, other + 1);
                self.add(new, like, [a, b, c]);
                if one + other + 1 < self.steps {
                    self.add(new, like, [b, c, corner(one + 1, other + 1)]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: [f32; 4] = [1.0; 4];

    /// How often each edge between two corners belongs to a triangle.
    fn is_closed(soup: &Soup) -> bool {
        let name = |at: Vec3| (at * 10_000.0).round().as_ivec3().to_array();
        let mut edges = std::collections::HashMap::new();
        for it in &soup.0 {
            for side in 0..3 {
                let ends = (name(it.corners[side]), name(it.corners[(side + 1) % 3]));
                *edges.entry(ends).or_insert(0) += 1;
            }
        }
        edges.iter().all(|((one, other), count)| edges.get(&(*other, *one)) == Some(count))
    }

    #[test]
    fn a_soft_box_is_closed_and_no_larger() {
        for size in [Vec3::new(4.0, 3.0, 5.0), Vec3::new(0.2, 2.5, 0.2), Vec3::new(1.0, 0.03, 2.0)]
        {
            let soft = work::now(Soup::boxed(Vec3::Y, size, WHITE).softer());
            assert!(soft.len() > 12 && is_closed(&soft), "{size}");
            for it in &soft.0 {
                let face = it.cross().normalize();
                assert!(it.normals.iter().all(|normal| normal.dot(face) > 0.5));
                let is_inside =
                    |at: &Vec3| ((*at - Vec3::Y).abs() - size / 2.0).max_element() < 1e-4;
                assert!(it.corners.iter().all(is_inside));
            }
        }
    }

    #[test]
    fn the_back_of_a_thing_on_a_wall_stays_open_and_flat() {
        let mut open = Soup::boxed(Vec3::ZERO, Vec3::new(1.0, 1.0, 0.2), WHITE);
        open.0.retain(|it| it.normals[0].z > -0.5);
        let soft = work::now(open.softer());
        assert!(soft.len() > open.len());
        let corners = || soft.0.iter().flat_map(|it| it.corners);
        let lowest = corners().map(|it| it.z).fold(f32::MAX, f32::min);
        assert!((lowest + 0.1).abs() < 1e-5, "it still reaches the wall");
        assert!(soft.0.iter().all(|it| it.cross().normalize().z > -0.01));
    }

    #[test]
    fn a_ball_and_a_thin_wire_stay_as_they_are() {
        let ball = Sphere::new(1.0).mesh().ico(2).unwrap();
        let ball = Soup::read(&ball, |_| WHITE).unwrap();
        assert_eq!(work::now(ball.softer()).len(), ball.len());
        let wire = Soup::boxed(Vec3::ZERO, Vec3::new(0.008, 1.0, 0.008), WHITE);
        assert_eq!(work::now(wire.softer()).len(), 12);
    }

    #[test]
    fn a_post_is_round_and_a_row_of_blocks_is_not() {
        let turned = |size: Vec3| {
            let soft = work::now(Soup::boxed(Vec3::ZERO, size, WHITE).softer());
            let long = size.max_position();
            let ends: f32 = soft
                .0
                .iter()
                .filter(|it| it.cross().normalize()[long] > 0.99)
                .map(|it| it.cross().length())
                .sum();
            ends / (size.element_product() / size[long])
        };
        assert!(turned(Vec3::new(0.2, 2.5, 0.2)) < 0.9, "its flat end has round corners");
        let height = |size: Vec3| {
            let soft = work::now(Soup::boxed(Vec3::ZERO, size, WHITE).softer());
            let flat = soft.0.iter().filter(|it| it.cross().normalize().y > 0.999);
            flat.map(|it| it.cross().length()).sum::<f32>() / (size.x * size.z)
        };
        assert!(height(Vec3::new(2.5, 0.2, 0.2)) > 0.5, "blocks keep a flat top");
    }
}
