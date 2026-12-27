//! The blocks and the sign of the unfinished dam, which stop a bike. `show/dam_view.rs` shows them.

use avian3d::prelude::*;
use benskin_sim::{crash::Obstacle, dam::Dam};
use bevy::prelude::*;

use super::{Shape, Town};
use crate::parts::Obstructs;

/// The dam. Seen from it, `x` is to the right of who looks down the river, and `z` is up the river.
#[derive(Component, Debug, Clone, Copy)]
pub struct Works;

pub(super) fn spawn(mut commands: Commands, town: Res<Town>, shape: Res<Shape>) {
    let Some(dam) = Dam::of(town.0.shown()) else { return };
    let ahead = Vec3::new(dam.ahead.0, 0.0, dam.ahead.1);
    // Its middle is over the river, so its end says how high the ground is.
    let (x, z) = dam.lot(&Dam::BLOCKS[0]).middle();
    let ground = shape.0.height(x, z);
    let place = Transform::from_xyz(dam.at.0, ground, dam.at.1).looking_to(ahead, Vec3::Y);
    let solid = Dam::BLOCKS.map(|block| {
        let ((from, to), high) = (block.across, block.top - Dam::FOOT);
        let middle = Vec3::new(from.midpoint(to), Dam::FOOT + high / 2.0, 0.0);
        (middle, Quat::IDENTITY, Collider::cuboid(to - from, high, 2.0 * block.half))
    });
    let ((aside, up), (wide, high, thick)) = (Dam::SIGN, Dam::SIGN_SIZE);
    let sign = (
        Vec3::new(aside, high / 2.0, up),
        Quat::from_rotation_y(Dam::SIGN_TURNS),
        Collider::cuboid(wide, high, thick),
    );
    commands.spawn((
        Name::new("Dam"),
        Works,
        Obstructs(Obstacle::Wall),
        RigidBody::Static,
        Collider::compound(solid.into_iter().chain([sign]).collect()),
        place,
    ));
}
