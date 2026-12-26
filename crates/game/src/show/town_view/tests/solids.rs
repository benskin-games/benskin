//! A bike stops at what the player sees, and at nothing else.

use std::collections::VecDeque;

use avian3d::prelude::Collider;
use benskin_sim::{breakage::gives_way, map::BuildingKind};

use super::*;
use crate::town::solids;

/// Between the ground that a wheel climbs and the head of a rider, in metres.
const IN_THE_WAY: std::ops::Range<f32> = 0.5..1.6;
/// The size of a square of the plan that the test draws, in metres.
const SQUARE: f32 = 0.1;
/// How far from anything the player sees a rider may stop, in metres.
const AIR: f32 = 0.6;
/// How deep a wheel may go into what the player sees, in metres.
const DEEP: f32 = 0.35;
/// Room around a building on its plan, in squares.
const AROUND: usize = 8;

/// What stops a rider at each kind of house, with its look. Whatever flies apart is not here.
fn houses() -> impl Iterator<Item = (Look, Collider, Vec<Vec3>)> {
    MADE.looks.iter().filter_map(|(&look, details)| {
        let solids = match look {
            Look::Building(kind, _) if gives_way(kind) => return None,
            Look::Building(kind, edition) => solids::of(kind, edition, kind.size().2),
            Look::Workshop => solids::workshop(),
            _ => return None,
        };
        // The meshes of the workshop have the front of its model.
        let place = place_of(look);
        let seen = points(&details[0]).into_iter().map(|it| place * it).collect();
        Some((look, Collider::compound(solids), seen))
    })
}

/// Points all over a mesh, close to each other.
fn points(mesh: &Mesh) -> Vec<Vec3> {
    let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
    let order: Vec<usize> = mesh.indices().unwrap().iter().collect();
    let mut points = Vec::new();
    for triangle in order.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|it| Vec3::from(corners[triangle[it]]));
        let longest = a.distance(b).max(b.distance(c)).max(c.distance(a));
        let steps = (longest / (SQUARE / 2.0)).ceil().max(1.0) as u32;
        for one in 0..=steps {
            for other in 0..=steps - one {
                let [one, other] = [one, other].map(|it| it as f32 / steps as f32);
                points.push(a + (b - a) * one + (c - a) * other);
            }
        }
    }
    points
}

/// A building from above, square by square.
struct Plan {
    low: Vec2,
    wide: usize,
    /// Whether something is in the way there.
    taken: Vec<bool>,
}

impl Plan {
    fn of(kind: Vec2, seen: &[Vec3]) -> Self {
        let low = -kind / 2.0 - AROUND as f32 * SQUARE;
        let [wide, deep] = (-2.0 * low / SQUARE).to_array().map(|it| it.ceil() as usize);
        let mut plan = Self { low, wide, taken: vec![false; wide * deep] };
        for it in seen {
            let at = ((it.xz() - low) / SQUARE).floor();
            if at.min_element() >= 0.0 && at.x < wide as f32 && at.y < deep as f32 {
                plan.taken[at.y as usize * wide + at.x as usize] = true;
            }
        }
        plan
    }

    fn middle(&self, square: usize) -> Vec2 {
        let at = Vec2::new((square % self.wide) as f32, (square / self.wide) as f32);
        self.low + (at + 0.5) * SQUARE
    }

    /// The squares that somebody reaches from outside.
    fn open(&self) -> Vec<usize> {
        let mut seen = self.taken.clone();
        let mut next = VecDeque::from([0]);
        let mut open = Vec::new();
        while let Some(square) = next.pop_front() {
            if std::mem::replace(&mut seen[square], true) {
                continue;
            }
            open.push(square);
            let (column, last) = (square % self.wide, self.wide - 1);
            let beside = [
                (column > 0).then(|| square - 1),
                (column < last).then_some(square + 1),
                square.checked_sub(self.wide),
                (square + self.wide < seen.len()).then_some(square + self.wide),
            ];
            next.extend(beside.into_iter().flatten());
        }
        open
    }
}

#[test]
fn nothing_stops_a_rider_where_the_player_sees_only_air() {
    let mut wrong = Vec::new();
    for (look, solid, seen) in houses() {
        let in_the_way: Vec<Vec3> =
            seen.into_iter().filter(|it| IN_THE_WAY.contains(&height_in(look, *it))).collect();
        let size = look.size().max(in_the_way.iter().fold(Vec3::ZERO, |a, b| a.max(2.0 * b.abs())));
        let plan = Plan::of(size.xz(), &in_the_way);
        let taken: Vec<Vec2> =
            (0..plan.taken.len()).filter(|&it| plan.taken[it]).map(|it| plan.middle(it)).collect();
        let level = place_of(look).translation.y + 1.0;
        let furthest = plan
            .open()
            .into_iter()
            .map(|square| plan.middle(square))
            .filter(|at| solid.contains_point(Vec3::ZERO, Quat::IDENTITY, at.extend(level).xzy()))
            .map(|at| (taken.iter().map(|it| it.distance(at)).fold(f32::MAX, f32::min), at))
            .max_by(|one, other| one.0.total_cmp(&other.0));
        if let Some((air, at)) = furthest.filter(|it| it.0 > AIR) {
            wrong.push(format!("{look:?}: {air:.2} m of air at {at}"));
        }
    }
    assert!(wrong.is_empty(), "say what is solid in `town/solids/plans.rs`: {wrong:#?}");
}

#[test]
fn nobody_rides_through_what_the_player_sees() {
    let mut wrong = Vec::new();
    // The leaves of a tree brush a rider, as those of every other plant do.
    let is_leafy = |look: Look| {
        matches!(look, Look::Building(BuildingKind::CocoaTree | BuildingKind::BananaTree, _))
    };
    for (look, solid, seen) in houses().filter(|it| !is_leafy(it.0)) {
        let deepest = seen
            .into_iter()
            .filter(|it| IN_THE_WAY.contains(&height_in(look, *it)))
            .map(|it| (solid.distance_to_point(Vec3::ZERO, Quat::IDENTITY, it, true), it))
            .max_by(|one, other| one.0.total_cmp(&other.0));
        if let Some((deep, at)) = deepest.filter(|it| it.0 > DEEP) {
            wrong.push(format!("{look:?}: {deep:.2} m from anything solid at {at}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// How high over the ground a point of this look is.
fn height_in(look: Look, at: Vec3) -> f32 {
    at.y - place_of(look).translation.y
}
