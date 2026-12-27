//! The ground beside and under the water, and the bridges: what one stands on and rides on there.
//! `banks_view.rs` shows it.

use avian3d::prelude::*;
use benskin_sim::{
    crash::Obstacle,
    relief::{Deck, Relief},
    water::{Bridge, Cell},
};
use bevy::prelude::*;

use super::{Shape, Town};
use crate::{
    parts::Obstructs,
    travel::{OfAMap, ThisMap},
};

/// How far a bridge goes down under its road, in metres.
const THICK: f32 = 0.4;
/// A bridge ends in a slope of this length, in metres, so that no wheel hits a step.
const SLOPE: f32 = 0.6;
/// How far the rails go down under the road, in metres.
const FOOT: f32 = 0.2;

/// The banks, the beds of the rivers and the beach. They are always there.
#[derive(Component)]
pub struct Banks;

/// A bridge, and how it lies. Its origin is the middle of its road, and it lies along `x`.
#[derive(Component, Debug, Clone, Copy)]
pub struct Span(pub Bridge, pub Deck);

impl Span {
    /// Where the bridge lies.
    #[must_use]
    pub fn place(&self) -> Transform {
        let Bridge { at: (x, z), ahead, .. } = self.0;
        let Deck { middle, climbs, leans, .. } = self.1;
        let turn = Quat::from_rotation_y((-ahead.1).atan2(ahead.0));
        let lies = Quat::from_rotation_z(climbs.atan())
            * Quat::from_rotation_x(-(leans * climbs.atan().cos()).atan());
        Transform::from_xyz(x, middle, z).with_rotation(turn * lies)
    }
}

/// The road of a bridge, with a slope at both ends.
fn road(Span(bridge, deck): &Span) -> Option<Collider> {
    let (long, wide) = (bridge.half_length, bridge.half_width + Bridge::RAIL);
    let rows = [(long, 0.0), (long + SLOPE, -deck.drops), (long + SLOPE, -THICK)];
    let corners = rows.into_iter().flat_map(|(x, y)| {
        [(x, wide), (x, -wide), (-x, wide), (-x, -wide)].map(|(x, z)| Vec3::new(x, y, z))
    });
    Collider::convex_hull(&corners.collect::<Vec<_>>())
}

/// Its two rails.
fn rails(bridge: &Bridge) -> Collider {
    let height = bridge.kind.rails() + FOOT;
    let across = bridge.half_width + Bridge::RAIL / 2.0;
    let rail = |side: f32| {
        let shape = Collider::cuboid(2.0 * bridge.half_length, height, Bridge::RAIL);
        (Vec3::new(0.0, height / 2.0 - FOOT, side * across), Quat::IDENTITY, shape)
    };
    Collider::compound(vec![rail(-1.0), rail(1.0)])
}

/// A corner of a cell where it is on the map: up on its hill.
pub(crate) fn on_its_hill(relief: &Relief, corner: [f32; 3]) -> Vec3 {
    let [x, y, z] = corner;
    Vec3::new(x, y + relief.lifted_flat(x, z), z)
}

/// The corners and the triangles of flat pieces of ground.
pub(crate) fn triangles<'a>(
    relief: &Relief,
    cells: impl Iterator<Item = &'a Cell>,
) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let (mut corners, mut triangles) = (Vec::new(), Vec::new());
    for cell in cells {
        let first = corners.len() as u32;
        corners.extend(cell.corners.iter().map(|&corner| on_its_hill(relief, corner)));
        let count = cell.corners.len() as u32;
        triangles.extend((2..count).map(|next| [first, first + next - 1, first + next]));
    }
    (corners, triangles)
}

/// What is solid beside and under the water, if a map has any.
pub(super) struct Shores(Option<Result<Collider>>);

impl OfAMap for Shores {
    fn of(town: &Town, shape: &Shape) -> Self {
        let waters = &town.0.shown().waters;
        let cells: Vec<Cell> =
            waters.squares().iter().flat_map(|square| shape.0.cells(waters, square)).collect();
        Self((!cells.is_empty()).then(|| {
            let (corners, triangles) = triangles(&shape.0, cells.iter());
            let flags = TrimeshFlags::MERGE_DUPLICATE_VERTICES | TrimeshFlags::FIX_INTERNAL_EDGES;
            Ok(Collider::try_trimesh_with_config(corners, triangles, flags)?)
        }))
    }
}

pub(super) fn spawn(mut commands: Commands, map: ThisMap, shape: Res<Shape>) -> Result {
    let waters = &map.town.0.shown().waters;
    if let Shores(Some(solid)) = map.part() {
        commands.spawn((
            Name::new("Banks"),
            Banks,
            RigidBody::Static,
            solid?,
            Transform::default(),
        ));
    }
    for bridge in &waters.bridges {
        let span = Span(*bridge, shape.0.deck(bridge));
        let place = span.place();
        let road = road(&span).ok_or("a bridge has no size")?;
        commands.spawn((Name::new("Bridge"), span, RigidBody::Static, road, place));
        commands.spawn((
            Name::new("Rails of a bridge"),
            Obstructs(Obstacle::Wall),
            RigidBody::Static,
            rails(bridge),
            place,
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::street;

    #[test]
    fn a_bridge_lies_where_the_rules_say() {
        for bridge in &street::map().waters.bridges {
            let place = Span(*bridge, street::relief().deck(bridge)).place();
            for (along, across) in [(0.0, 0.0), (5.0, 1.0), (-4.0, -1.5)] {
                let at = place.transform_point(Vec3::new(along, 0.0, across));
                let (x, z) = bridge.point(along, across);
                assert!(at.xz().distance(Vec2::new(x, z)) < 1e-3, "{at} is not {x}, {z}");
            }
        }
    }
}
