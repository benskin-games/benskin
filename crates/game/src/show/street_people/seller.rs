//! The seller whose stall the player hits.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::{AtWork, Worker};
use crate::{
    bike::{Bike, Driven},
    town::Built,
    walking::{ANGER, Model, Standing},
};

/// Slower than this, a touch is not worth a shout, in metres per second.
const FAST: f32 = 2.5;
/// How long she throws her arms up, in seconds: the length of the clip.
const SHOUTS_FOR: f32 = 4.3;

/// She shouts for this long still, in seconds.
#[derive(Component)]
pub(super) struct Angry(f32);

type Sellers<'w, 's> = Query<'w, 's, (&'static AtWork, &'static Children)>;
type Calm<'w, 's> = Query<'w, 's, (), (With<Model>, Without<Angry>)>;

/// She shouts when the bike hits her stall. Runs before `drive`, which forgets how fast it came.
pub(super) fn shout(
    mut commands: Commands,
    collisions: Collisions,
    bike: Single<(Entity, &Driven), With<Bike>>,
    sellers: Sellers,
    models: Calm,
) {
    let (bike, came) = *bike;
    if came.0.length() < FAST {
        return;
    }
    for pair in collisions.collisions_with(bike) {
        let hit = if pair.collider1 == bike { pair.collider2 } else { pair.collider1 };
        anger(&mut commands, hit, &sellers, &models);
    }
}

/// She also shouts when her stall breaks. It leaves the town in the same step.
pub(super) fn shout_at_the_pieces(
    mut commands: Commands,
    mut gone: RemovedComponents<Built>,
    sellers: Sellers,
    models: Calm,
) {
    for stall in gone.read() {
        anger(&mut commands, stall, &sellers, &models);
    }
}

fn anger(commands: &mut Commands, stall: Entity, sellers: &Sellers, models: &Calm) {
    let hers = |work: &AtWork| work.post.who == Worker::StallOwner && work.workplace == stall;
    for (_, children) in sellers.iter().filter(|(work, _)| hers(work)) {
        for model in children.iter().filter(|&child| models.contains(child)) {
            // After a jump across the town, she goes away together with her stall.
            commands.entity(model).try_insert((Angry(SHOUTS_FOR), Standing(ANGER)));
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
