//! The decks over a lake: the planks that one stands on and rides on. `decks_view.rs` shows them.

use std::collections::HashMap;

use avian3d::prelude::*;
use benskin_sim::water::{Board, Bridge, Edge};
use bevy::prelude::*;

use super::{Shape, Town};
use crate::travel::{OfAMap, ThisMap};

/// Where a deck meets the ground, it ends in a slope of this length, in metres, so that no wheel hits
/// a step.
pub(crate) const SLOPE: f32 = 0.6;
/// How far the slope goes down under the deck, in metres: a little into the ground beside it.
const SLOPES_DOWN: f32 = 0.16;
/// Over the water, the edge goes down so far, in metres: who fell in does not drift under the houses.
const SKIRT: f32 = 1.4;
/// Two corners this close are the same one, in metres.
const SAME: f32 = 0.002;
/// Twice the size of the smallest triangle, in square metres.
const NO_SURFACE: f32 = 1e-4;
/// Side of a square of the list of corners, in metres.
const SQUARE: f32 = 2.0;

/// The decks of a map: all of them are one thing.
#[derive(Component)]
pub struct Decks;

/// The corners of all boards, by where they are.
struct Corners(HashMap<IVec2, Vec<Vec2>>);

fn square(at: Vec2) -> IVec2 {
    (at / SQUARE).floor().as_ivec2()
}

impl Corners {
    fn of(boards: &[Board]) -> Self {
        let mut squares: HashMap<_, Vec<Vec2>> = HashMap::new();
        for corner in boards.iter().flat_map(|board| &board.corners) {
            let corner = Vec2::from(*corner);
            squares.entry(square(corner)).or_default().push(corner);
        }
        Self(squares)
    }

    /// The corners of other boards on the line between two corners, in order.
    fn between(&self, from: Vec2, to: Vec2) -> Vec<Vec2> {
        let (way, long) = (to - from, from.distance(to).max(SAME));
        let (low, high) = (square(from.min(to) - SAME), square(from.max(to) + SAME));
        let squares =
            (low.x..=high.x).flat_map(|x| (low.y..=high.y).map(move |z| IVec2::new(x, z)));
        let along = |at: Vec2| (at - from).dot(way) / long;
        let mut on_it: Vec<Vec2> = squares
            .filter_map(|it| self.0.get(&it))
            .flatten()
            .copied()
            .filter(|&at| {
                let aside = (at - from).perp_dot(way) / long;
                aside.abs() < SAME && (SAME..long - SAME).contains(&along(at))
            })
            .collect();
        on_it.sort_by(|one, other| along(*one).total_cmp(&along(*other)));
        on_it.dedup_by(|one, other| one.distance(*other) < SAME);
        on_it
    }
}

/// The corners and the triangles of what is solid. Neighbours share all corners between them, or a
/// wheel would trip where two boards meet.
fn solid(boards: &[Board], edges: &[Edge]) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let known = Corners::of(boards);
    let (mut corners, mut triangles) = (Vec::<Vec3>::new(), Vec::new());
    let top = |at: Vec2| Vec3::new(at.x, Bridge::HEIGHT, at.y);
    for board in boards {
        let around = board.corners.iter().zip(board.corners.iter().cycle().skip(1));
        let mut ring: Vec<Vec2> = Vec::new();
        for (from, to) in around {
            let (from, to) = (Vec2::from(*from), Vec2::from(*to));
            ring.push(from);
            ring.extend(known.between(from, to));
        }
        let count = ring.len() as u32;
        let middle = ring.iter().sum::<Vec2>() / count as f32;
        let first = corners.len() as u32;
        corners.push(top(middle));
        corners.extend(ring.into_iter().map(top));
        triangles
            .extend((0..count).map(|it| [first, first + 1 + it, first + 1 + (it + 1) % count]));
    }
    // Where two boards almost follow one line, a triangle can have no surface.
    triangles.retain(|it: &[u32; 3]| {
        let [one, two, three] = it.map(|corner| corners[corner as usize]);
        (two - one).cross(three - one).y > NO_SURFACE
    });
    for edge in edges {
        let (from, to, out) = (Vec2::from(edge.from), Vec2::from(edge.to), Vec2::from(edge.out));
        let (away, down) = if edge.is_on_land { (SLOPE, SLOPES_DOWN) } else { (0.0, SKIRT) };
        let foot = |at: Vec2| top(at + out * away) - Vec3::Y * down;
        let first = corners.len() as u32;
        corners.extend([top(from), foot(from), foot(to), top(to)]);
        triangles.extend([[first, first + 1, first + 2], [first, first + 2, first + 3]]);
    }
    (corners, triangles)
}

/// What is solid of the decks, if a map has any.
pub(super) struct Planks(Option<Result<Collider>>);

impl OfAMap for Planks {
    fn of(town: &Town, _: &Shape) -> Self {
        let waters = &town.0.waters;
        Self((!waters.decks().is_empty()).then(|| {
            let (corners, triangles) = solid(&waters.boards(), &waters.deck_edges());
            let flags = TrimeshFlags::MERGE_DUPLICATE_VERTICES
                | TrimeshFlags::DELETE_DEGENERATE_TRIANGLES
                | TrimeshFlags::FIX_INTERNAL_EDGES;
            Ok(Collider::try_trimesh_with_config(corners, triangles, flags)?)
        }))
    }
}

pub(super) fn spawn(mut commands: Commands, map: ThisMap) -> Result {
    if let Planks(Some(solid)) = map.part() {
        commands.spawn((
            Name::new("Decks"),
            Decks,
            RigidBody::Static,
            solid?,
            Transform::default(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use benskin_sim::region::Region;

    use super::*;
    use crate::travel::land;

    #[test]
    fn planks_look_up_and_edges_look_out() {
        let waters = land(Region::LakeTown).0.waters;
        let (boards, edges) = (waters.boards(), waters.deck_edges());
        let (corners, triangles) = solid(&boards, &edges);
        let normal = |it: &[u32; 3]| {
            let [one, two, three] = it.map(|corner| corners[corner as usize]);
            (two - one).cross(three - one)
        };
        let (walls, planks): (Vec<_>, Vec<_>) = triangles
            .iter()
            .partition(|it| it.iter().any(|&at| corners[at as usize].y < Bridge::HEIGHT));
        assert!(planks.len() > 10_000, "{}", planks.len());
        assert!(planks.iter().all(|it| normal(it).y > 0.0));
        for (wall, edge) in walls.chunks(2).zip(&edges) {
            let out = Vec2::from(edge.out);
            assert!(wall.iter().all(|it| normal(it).xz().dot(out) > 0.0), "{edge:?}");
        }
    }

    #[test]
    fn a_wheel_finds_planks_wherever_the_rules_have_a_deck() {
        let town = Town(land(Region::LakeTown).0);
        let Planks(Some(Ok(solid))) = Planks::of(&town, &Shape::default()) else {
            panic!("the town on the lake has decks")
        };
        for deck in town.0.waters.decks().iter().step_by(7) {
            for (x, z) in deck.area.grown(-0.05).corners().into_iter().chain([deck.area.middle()]) {
                let from = Vec3::new(x, 2.0, z);
                let hit = solid.cast_ray(Vec3::ZERO, Quat::IDENTITY, from, Vec3::NEG_Y, 5.0, false);
                let height = 2.0 - hit.expect("planks").0;
                assert!((height - Bridge::HEIGHT).abs() < 1e-3, "{height} at {x}, {z}");
            }
        }
    }
}
