//! How much of the sky each corner of a model sees. Corners, undersides and the foot of a wall are
//! darker, so a thing stands on its ground, whatever the hour.

use std::sync::LazyLock;

use bevy::{math::Vec3A, prelude::*};

use crate::work;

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
/// How many places along each side the tree tries before it cuts a group in two.
const SLICES: usize = 12;
/// Deeper than any tree of a model.
const DEEPEST: usize = 48;
/// From this far above that, each group is cut in two halves. No model has more triangles than fit then.
const LAST_HALVES: usize = 24;

/// Triangles in a tree of boxes, so that a ray meets few of them.
pub(crate) struct Tree {
    nodes: Vec<Node>,
    leaves: Vec<Leaf>,
}

struct Node {
    low: Vec3A,
    high: Vec3A,
    below: Below,
}

/// What a box of the tree holds.
enum Below {
    /// The number of a leaf.
    Leaf(usize),
    /// Two smaller boxes, cut across this axis. The first one comes right after its parent, and this is
    /// the number of the second.
    Two { axis: usize, second: usize },
}

/// Places or ways side by side, their `x` first: a chip works on four numbers at once.
type Four = [Vec4; 3];

/// Up to four triangles: a corner of each, and the two sides that leave it.
struct Leaf {
    corner: Four,
    sides: [Four; 2],
}

impl Tree {
    #[cfg(test)]
    pub(crate) fn new(triangles: Vec<[Vec3; 3]>) -> Self {
        work::now(Self::grow(triangles))
    }

    /// Puts these triangles into boxes in boxes, with pauses.
    pub(crate) async fn grow(mut triangles: Vec<[Vec3; 3]>) -> Self {
        let mut tree = Self { nodes: Vec::new(), leaves: Vec::new() };
        // From where to where, how deep, and the node that has it as its second child.
        let mut waiting = vec![(0..triangles.len(), 0, None::<usize>)];
        while let Some((range, depth, parent)) = waiting.pop() {
            if range.is_empty() {
                continue;
            }
            work::pause().await;
            let at = tree.nodes.len();
            if let Some(parent) = parent
                && let Below::Two { second, .. } = &mut tree.nodes[parent].below
            {
                *second = at;
            }
            let ours = &mut triangles[range.clone()];
            let (low, high) = around(ours.iter().flatten().copied());
            let below = if ours.len() <= LEAF {
                tree.leaves.push(Leaf::new(ours));
                Below::Leaf(tree.leaves.len() - 1)
            } else {
                // Too deep, or all at the same place: two halves.
                let cut = if depth + LAST_HALVES > DEEPEST { None } else { divide(ours) };
                let (axis, first) = cut.unwrap_or((0, ours.len() / 2));
                let middle = range.start + first;
                waiting.push((middle..range.end, depth + 1, Some(at)));
                waiting.push((range.start..middle, depth + 1, None));
                Below::Two { axis, second: 0 }
            };
            tree.nodes.push(Node { low: low.into(), high: high.into(), below });
        }
        tree
    }

    /// The two corners of the box around all of it.
    pub(crate) fn bounds(&self) -> Option<(Vec3, Vec3)> {
        self.nodes.first().map(|all| (all.low.into(), all.high.into()))
    }

    /// How far a ray goes before it hits something, up to `REACH`.
    fn hit(&self, from: Vec3, way: Vec3) -> f32 {
        let mut nearest = REACH;
        if self.nodes.is_empty() {
            return nearest;
        }
        let (start, over) = (Vec3A::from(from), Vec3A::from(way).recip());
        let mut waiting = [0; DEEPEST];
        let mut left = 1;
        while left > 0 {
            left -= 1;
            let at = waiting[left];
            let node = &self.nodes[at];
            let (one, other) = ((node.low - start) * over, (node.high - start) * over);
            let enters = one.min(other).max_element().max(0.0);
            if enters > one.max(other).min_element().min(nearest) {
                continue;
            }
            match node.below {
                Below::Leaf(leaf) => nearest = nearest.min(self.leaves[leaf].hit(from, way)),
                Below::Two { axis, second } => {
                    // The nearer one goes first: what it hits often hides the other.
                    let (near, far) =
                        if way[axis] < 0.0 { (second, at + 1) } else { (at + 1, second) };
                    waiting[left] = far;
                    waiting[left + 1] = near;
                    left += 2;
                }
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

/// Sorts the triangles into two groups whose boxes are small, for few rays meet a small box. Says
/// across which axis, and how many are in the first group. Two halves of the same size would take a
/// ray three times as long.
fn divide(triangles: &mut [[Vec3; 3]]) -> Option<(usize, usize)> {
    let middle = |it: &[Vec3; 3]| (it[0] + it[1] + it[2]) / 3.0;
    let count = triangles.len();
    let (low, high) = around(triangles.iter().map(middle));
    // Cuts at a few places along each side are nearly as good as cuts at every triangle.
    let step = (high - low).max(Vec3::splat(1e-6)) / SLICES as f32;
    let slice =
        |it: &[Vec3; 3], axis: usize| (((middle(it) - low) / step)[axis] as usize).min(SLICES - 1);
    // Rays meet a box as often as its sides are large.
    let cost = |&(low, high, count): &Group| {
        if count == 0 { 0.0 } else { (high - low).dot((high - low).yzx()) * count as f32 }
    };
    let mut best = (f32::INFINITY, 0, 0);
    for axis in 0..3 {
        let mut slices = [NOTHING; SLICES];
        for triangle in triangles.iter() {
            let (low, high) = around(triangle.iter().copied());
            let group = &mut slices[slice(triangle, axis)];
            *group = join(*group, (low, high, 1));
        }
        let mut after = [NOTHING; SLICES];
        for at in (1..SLICES).rev() {
            after[at - 1] = join(after[at], slices[at]);
        }
        let mut before = NOTHING;
        for at in 0..SLICES - 1 {
            before = join(before, slices[at]);
            let both = cost(&before) + cost(&after[at]);
            if before.2 > 0 && after[at].2 > 0 && both < best.0 {
                best = (both, axis, at);
            }
        }
    }
    let (least, axis, last) = best;
    if least.is_infinite() {
        return None;
    }
    let mut first = 0;
    for at in 0..count {
        if slice(&triangles[at], axis) <= last {
            triangles.swap(first, at);
            first += 1;
        }
    }
    Some((axis, first))
}

/// A box around some triangles, and how many they are.
type Group = (Vec3, Vec3, usize);

const NOTHING: Group = (Vec3::MAX, Vec3::MIN, 0);

fn join(one: Group, other: Group) -> Group {
    (one.0.min(other.0), one.1.max(other.1), one.2 + other.2)
}

/// The two corners of the box around these places.
fn around(places: impl Iterator<Item = Vec3>) -> (Vec3, Vec3) {
    places.fold((Vec3::MAX, Vec3::MIN), |(low, high), it| (low.min(it), high.max(it)))
}

/// Four times the same place or way.
fn same(it: Vec3) -> Four {
    it.to_array().map(Vec4::splat)
}

fn minus(one: &Four, other: &Four) -> Four {
    [0, 1, 2].map(|at| one[at] - other[at])
}

fn cross(one: &Four, other: &Four) -> Four {
    [(1, 2), (2, 0), (0, 1)].map(|(a, b)| one[a] * other[b] - one[b] * other[a])
}

fn dot(one: &Four, other: &Four) -> Vec4 {
    one[0] * other[0] + one[1] * other[1] + one[2] * other[2]
}

impl Leaf {
    /// Where there are fewer than four triangles, the last one comes again.
    fn new(triangles: &[[Vec3; 3]]) -> Self {
        let four = |of: &dyn Fn(&[Vec3; 3]) -> Vec3| {
            let four = [0, 1, 2, 3].map(|at| of(&triangles[at.min(triangles.len() - 1)]));
            [0, 1, 2].map(|axis| Vec4::from_array(four.map(|it| it[axis])))
        };
        Self {
            corner: four(&|it| it[0]),
            sides: [four(&|it| it[1] - it[0]), four(&|it| it[2] - it[0])],
        }
    }

    /// How far a ray goes to the nearest triangle, from either side, or infinity.
    fn hit(&self, from: Vec3, way: Vec3) -> f32 {
        let (way, [one, other]) = (same(way), &self.sides);
        let across = cross(&way, other);
        let volume = dot(one, &across);
        let start = minus(&same(from), &self.corner);
        let turned = cross(&start, one);
        let (u, v) = (dot(&start, &across) / volume, dot(&way, &turned) / volume);
        let far = dot(other, &turned) / volume;
        let is_inside = u.cmpge(Vec4::ZERO) & v.cmpge(Vec4::ZERO) & (u + v).cmple(Vec4::ONE);
        let meets =
            is_inside & far.cmpgt(Vec4::splat(1e-4)) & volume.abs().cmpge(Vec4::splat(1e-9));
        Vec4::select(meets, far, Vec4::INFINITY).min_element()
    }
}

/// The rays around `Z`, more of them along it.
static WAYS: LazyLock<[Vec3; RAYS]> = LazyLock::new(|| {
    const GOLDEN: f32 = 2.399_963;
    std::array::from_fn(|ray| {
        let share = (ray as f32 + 0.5) / RAYS as f32;
        let (sin, cos) = (ray as f32 * GOLDEN).sin_cos();
        let flat = share.sqrt();
        Vec3::new(cos * flat, sin * flat, (1.0 - share).sqrt())
    })
});

/// Rays all around a normal. They are always the same.
fn ways(normal: Vec3) -> impl Iterator<Item = Vec3> {
    let side = normal.any_orthonormal_vector();
    let up = normal.cross(side);
    WAYS.iter().map(move |way| side * way.x + up * way.y + normal * way.z)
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
            let plain =
                triangles.iter().map(|it| Leaf::new(&[*it]).hit(from, way)).fold(REACH, f32::min);
            assert_eq!(tree.hit(from, way), plain);
        }
    }
}
