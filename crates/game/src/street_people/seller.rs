//! The seller whose stall the player hits.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::{AtWork, Worker};
use crate::{
    bike::{Bike, Driven},
    walking::{ANGER, Model, Standing},
};

/// Slower than this, a touch is not worth a shout, in metres per second.
const FAST: f32 = 2.5;
/// How long she throws her arms up, in seconds: the length of the clip.
const SHOUTS_FOR: f32 = 4.3;

/// She shouts for this long still, in seconds.
#[derive(Component)]
pub(super) struct Angry(f32);

/// Runs before `drive`, which forgets how fast the bike came.
pub(super) fn shout(
    mut commands: Commands,
    collisions: Collisions,
    bike: Single<(Entity, &Driven), With<Bike>>,
    sellers: Query<(&AtWork, &ChildOf, &Children)>,
    models: Query<(), (With<Model>, Without<Angry>)>,
) {
    let (bike, came) = *bike;
    if came.0.length() < FAST {
        return;
    }
    for pair in collisions.collisions_with(bike) {
        let hit = if pair.collider1 == bike { pair.collider2 } else { pair.collider1 };
        for (_, _, children) in sellers
            .iter()
            .filter(|(work, stall, _)| work.0.who == Worker::StallOwner && stall.parent() == hit)
        {
            for model in children.iter().filter(|&child| models.contains(child)) {
                commands.entity(model).insert((Angry(SHOUTS_FOR), Standing(ANGER)));
            }
        }
    }
}

pub(super) fn calm_down(
    mut commands: Commands,
    time: Res<Time>,
    mut angry: Query<(Entity, &mut Angry)>,
) {
    for (model, mut angry) in &mut angry {
        angry.0 -= time.delta_secs();
        if angry.0 <= 0.0 {
            commands.entity(model).remove::<(Angry, Standing)>();
        }
    }
}
