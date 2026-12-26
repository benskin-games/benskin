//! The quays and their ships: what one stands on, and what stops one at the edge. The town view gives
//! them their models.

use avian3d::prelude::*;
use benskin_sim::{
    crash::Obstacle,
    water::{LEVEL, Quay, WallPiece},
};
use bevy::prelude::*;

use super::Town;
use crate::{parts::Obstructs, standing::facing};

/// The back of a quay ends in a slope of this length, in metres, so that no wheel hits a step.
const SLOPE: f32 = 0.6;
/// How far the wall goes down under the quay, in metres.
pub(crate) const WALL_DOWN: f32 = 3.2;
/// The edge of the wall that stops a wheel: where it is from the middle of the wall, how thick it is and
/// how high.
const KERB: (f32, f32, f32) = (1.25, 0.4, 0.5);
/// How deep the ship lies in the water, and how high it is without what stands on its deck.
const SHIP: (f32, f32) = (2.4, 8.0);

/// A quay. Its origin is that of the map.
#[derive(Component, Debug, Clone, Copy)]
pub struct Berth(pub Quay);

impl Berth {
    /// Where the foot of this piece of the wall is. Its outer side looks towards `+z` there.
    #[must_use]
    pub fn wall(piece: &WallPiece) -> Transform {
        let (x, z) = piece.at;
        Transform::from_xyz(x, Quay::HEIGHT - WALL_DOWN, z).with_rotation(facing(piece.towards))
    }

    /// Where the lowest point of the ship is.
    #[must_use]
    pub fn ship(&self) -> Transform {
        let (x, z) = self.0.ship().middle();
        Transform::from_xyz(x, LEVEL - SHIP.0, z)
    }
}

/// The ground of a quay, down to the foot of its wall.
fn ground(quay: &Quay) -> Option<Collider> {
    let (low, high) = (quay.area.low, quay.area.high);
    let (top, foot) = (Quay::HEIGHT, Quay::HEIGHT - WALL_DOWN);
    let rows = [(low.1 - SLOPE, 0.0), (low.1, top), (high.1, top), (low.1 - SLOPE, foot)];
    let corners = rows.into_iter().chain([(high.1, foot)]);
    let corners = corners.flat_map(|(z, y)| [low.0, high.0].map(|x| Vec3::new(x, y, z)));
    Collider::convex_hull(&corners.collect::<Vec<_>>())
}

/// The edge on top of the walls. At both ends it goes on to the front, past the end of its wall.
fn kerbs(quay: &Quay) -> Collider {
    let (out, thick, height) = KERB;
    let kerb = |piece: &WallPiece| {
        let wall = Berth::wall(piece);
        let more = if piece.towards.0 == 0.0 { 0.0 } else { Quay::PIECE.1 };
        let at = wall * Vec3::new(0.0, WALL_DOWN + height / 2.0, out) + Vec3::Z * more / 2.0;
        (at, wall.rotation, Collider::cuboid(piece.length + more, height, thick))
    };
    Collider::compound(quay.walls().iter().map(kerb).collect())
}

pub(super) fn spawn(mut commands: Commands, town: Res<Town>) -> Result {
    for quay in &town.0.waters.quays {
        let berth = Berth(*quay);
        let ground = ground(quay).ok_or("a quay has no size")?;
        commands.spawn((Name::new("Quay"), berth, RigidBody::Static, ground, Transform::default()));
        commands.spawn((
            Name::new("Edge of a quay"),
            Obstructs(Obstacle::Wall),
            RigidBody::Static,
            kerbs(quay),
            Transform::default(),
        ));
        let (long, wide) = Quay::SHIP;
        let ship = berth.ship().translation + Vec3::Y * SHIP.1 / 2.0;
        commands.spawn((
            Name::new("Ship"),
            Obstructs(Obstacle::Wall),
            RigidBody::Static,
            Collider::cuboid(long, SHIP.1, wide),
            Transform::from_translation(ship),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::street;

    #[test]
    fn the_walls_of_a_quay_look_out_from_its_edge() {
        let waters = street::map().waters;
        assert!(!waters.quays.is_empty());
        for quay in &waters.quays {
            for piece in quay.walls() {
                let out = Berth::wall(&piece) * Vec3::new(0.0, 0.0, Quay::PIECE.1 / 2.0 + 0.1);
                let inside = Berth::wall(&piece) * Vec3::new(0.0, 0.0, 0.0);
                assert!(waters.has_a_quay_at(inside.x, inside.z), "{piece:?}");
                assert!(!waters.has_a_quay_at(out.x, out.z), "{piece:?}");
            }
        }
    }

    #[test]
    fn the_edge_of_a_quay_has_no_gap() {
        for quay in &street::map().waters.quays {
            let kerbs = kerbs(quay);
            let ((west, back), (east, front)) = (quay.area.low, quay.area.high);
            let height = Quay::HEIGHT + KERB.2 / 2.0;
            let stops = |x: f32, z: f32, out: Vec3| {
                let from = Vec3::new(x, height, z);
                kerbs.cast_ray(Vec3::ZERO, Quat::IDENTITY, from, out, 6.0, true).is_some()
            };
            for step in 0..=100_u8 {
                let share = f32::from(step) / 100.0;
                let z = back + 0.1 + (front - back - 0.8) * share;
                assert!(stops(west + 5.0, z, Vec3::NEG_X), "a gap in the west at {z}");
                assert!(stops(east - 5.0, z, Vec3::X), "a gap in the east at {z}");
                let x = west + 0.7 + (east - west - 1.4) * share;
                assert!(stops(x, front - 5.0, Vec3::Z), "a gap in the front at {x}");
            }
        }
    }
}
