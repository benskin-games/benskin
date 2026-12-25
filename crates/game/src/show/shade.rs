//! How much of the sky each corner of a model sees. Corners, undersides and the foot of a wall are
//! darker, so a thing stands on its ground, whatever the hour.

use bevy::prelude::*;

/// Only what is closer than this makes a corner darker, in metres.
const REACH: f32 = 1.6;
/// What is closer than this counts as part of the surface, such as the next plank, in metres.
const SKIN: f32 = 0.08;
/// The rays start this far from the surface, in metres.
const OFF: f32 = 0.015;
/// Rays from each corner.
const RAYS: usize = 14;
/// The most triangles in one leaf of the tree.
const LEAF: usize = 4;
/// Deeper than any tree of a model.
const DEEPEST: usize = 48;

/// Triangles in a tree of boxes, so that a ray meets few of them.
pub(crate) struct Tree {
    nodes: Vec<Node>,
    triangles: Vec<[Vec3; 3]>,
}

struct Node {
    low: Vec3,
    high: Vec3,
    /// The first triangle and how many, for a leaf.
    leaf: Option<(usize, usize)>,
    /// The second child. The first one comes right after its parent.
    second: usize,
}

impl Tree {
    pub(crate) fn new(mut triangles: Vec<[Vec3; 3]>) -> Self {
        let mut nodes = Vec::new();
        let all = triangles.len();
        if all > 0 {
            grow(&mut nodes, &mut triangles, 0, all, 0);
        }
        Self { nodes, triangles }
    }

    /// The two corners of the box around all of it.
    pub(crate) fn bounds(&self) -> Option<(Vec3, Vec3)> {
        self.nodes.first().map(|all| (all.low, all.high))
    }

    /// How far a ray goes before it hits something, up to `REACH`.
    fn hit(&self, from: Vec3, way: Vec3) -> f32 {
        let mut nearest = REACH;
        if self.nodes.is_empty() {
            return nearest;
        }
        let over = way.recip();
        let mut waiting = [0; DEEPEST];
        let mut left = 1;
        while left > 0 {
            left -= 1;
            let at = waiting[left];
            let node = &self.nodes[at];
            let (one, other) = ((node.low - from) * over, (node.high - from) * over);
            let enters = one.min(other).max_element().max(0.0);
            if enters > one.max(other).min_element().min(nearest) {
                continue;
            }
            if let Some((first, count)) = node.leaf {
                for triangle in &self.triangles[first..first + count] {
                    nearest = nearest.min(meets(triangle, from, way));
                }
            } else {
                waiting[left] = node.second;
                waiting[left + 1] = at + 1;
                left += 2;
            }
        }
        nearest
    }

    /// The share of the light around that reaches this place, from 0 to 1. The ground at a height of
    /// 0 is in the way too.
    pub(crate) fn light_at(&self, corner: Vec3, normal: Vec3) -> f32 {
        let from = corner + normal * OFF;
        let mut open = 0.0;
        for way in ways(normal) {
            let hit = self.hit(from, way);
            let mut far = if hit < SKIN { REACH } else { hit };
            if way.y < -1e-3 {
                far = far.min((from.y / -way.y).max(0.0));
            }
            open += (far / REACH).sqrt();
        }
        open / RAYS as f32
    }
}

fn grow(
    nodes: &mut Vec<Node>,
    triangles: &mut [[Vec3; 3]],
    first: usize,
    count: usize,
    depth: usize,
) -> usize {
    let mine = &mut triangles[first..first + count];
    let corners = || mine.iter().flatten().copied();
    let (low, high) = (corners().fold(Vec3::MAX, Vec3::min), corners().fold(Vec3::MIN, Vec3::max));
    let at = nodes.len();
    let is_leaf = count <= LEAF || depth + 3 > DEEPEST;
    nodes.push(Node { low, high, leaf: is_leaf.then_some((first, count)), second: 0 });
    if !is_leaf {
        let axis = (high - low).max_position();
        let middle = |it: &[Vec3; 3]| it[0][axis] + it[1][axis] + it[2][axis];
        let half = count / 2;
        mine.select_nth_unstable_by(half, |one, other| middle(one).total_cmp(&middle(other)));
        grow(nodes, triangles, first, half, depth + 1);
        let second = grow(nodes, triangles, first + half, count - half, depth + 1);
        nodes[at].second = second;
    }
    at
}

/// How far a ray goes to a triangle, from either side, or infinity.
fn meets(&[a, b, c]: &[Vec3; 3], from: Vec3, way: Vec3) -> f32 {
    let (one, other) = (b - a, c - a);
    let across = way.cross(other);
    let volume = one.dot(across);
    if volume.abs() < 1e-9 {
        return f32::INFINITY;
    }
    let start = from - a;
    let u = start.dot(across) / volume;
    let turned = start.cross(one);
    let v = way.dot(turned) / volume;
    let far = other.dot(turned) / volume;
    if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && far > 1e-4 { far } else { f32::INFINITY }
}

/// Rays all around a normal, more of them along it. They are always the same.
fn ways(normal: Vec3) -> impl Iterator<Item = Vec3> {
    const GOLDEN: f32 = 2.399_963;
    let side = normal.any_orthonormal_vector();
    let up = normal.cross(side);
    (0..RAYS).map(move |ray| {
        let share = (ray as f32 + 0.5) / RAYS as f32;
        let (sin, cos) = (ray as f32 * GOLDEN).sin_cos();
        let flat = share.sqrt();
        (side * cos + up * sin) * flat + normal * (1.0 - share).sqrt()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall() -> Tree {
        let (a, b) = (Vec3::new(-5.0, 0.0, 0.0), Vec3::new(5.0, 0.0, 0.0));
        let up = Vec3::Y * 4.0;
        Tree::new(vec![[a, b, b + up], [a, b + up, a + up]])
    }

    #[test]
    fn nothing_darkens_open_ground() {
        let far_away = Vec3::new(0.0, 0.0, 9.0);
        assert!(wall().light_at(far_away, Vec3::Y) > 0.999);
        assert!(Tree::new(Vec::new()).light_at(Vec3::ZERO, Vec3::Y) > 0.999);
    }

    #[test]
    fn the_foot_of_a_wall_is_darker_than_its_middle() {
        let light = |up: f32| wall().light_at(Vec3::new(0.0, up, 0.0), Vec3::Z);
        assert!(light(0.0) < 0.7 && light(2.0) > 0.95, "{} {}", light(0.0), light(2.0));
    }

    #[test]
    fn a_tree_of_boxes_finds_what_a_plain_search_finds() {
        let ball = Sphere::new(1.0).mesh().ico(4).unwrap();
        let triangles: Vec<_> = ball.triangles().unwrap().map(|it| it.vertices).collect();
        let tree = Tree::new(triangles.clone());
        for way in ways(Vec3::Y).chain(ways(Vec3::NEG_X)) {
            let from = Vec3::new(0.2, -0.1, 0.3);
            let plain = triangles.iter().map(|it| meets(it, from, way)).fold(REACH, f32::min);
            assert_eq!(tree.hit(from, way), plain);
        }
    }
}
