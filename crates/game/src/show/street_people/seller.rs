//! The seller whose stall the player hits.

use avian3d::prelude::*;
use benskin_sim::noise::{Reaction, Source};
use bevy::prelude::*;

use super::{AtWork, Worker};
use crate::{
    bike::{Bike, Driven},
    noise::{self, Hears},
    town::{Beside, Built},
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
    mut goods: RemovedComponents<Beside>,
    sellers: Sellers,
    models: Calm,
) {
    for stall in gone.read().chain(goods.read()) {
        anger(&mut commands, stall, &sellers, &models);
    }
}

/// She throws her arms up when a crash near her makes her start.
pub(super) fn start(
    mut commands: Commands,
    time: Res<Time>,
    sellers: Query<(&AtWork, &Children, &Hears)>,
    models: Calm,
) {
    for (work, children, hears) in &sellers {
        let starts = noise::begins([hears], time.delta_secs()).is_some_and(|alert| {
            alert.source == Source::Crash && alert.reaction >= Reaction::Starts
        });
        if starts && work.post.who == Worker::StallOwner {
            throw_the_arms_up(&mut commands, children, &models);
        }
    }
}

fn anger(commands: &mut Commands, stall: Entity, sellers: &Sellers, models: &Calm) {
    let hers = |work: &AtWork| work.post.who == Worker::StallOwner && work.workplace == stall;
    for (_, children) in sellers.iter().filter(|(work, _)| hers(work)) {
        throw_the_arms_up(commands, children, models);
    }
}

fn throw_the_arms_up(commands: &mut Commands, children: &Children, models: &Calm) {
    for model in children.iter().filter(|&child| models.contains(child)) {
        // After a jump across the town, she goes away together with her stall.
        commands.entity(model).try_insert((Angry(SHOUTS_FOR), Standing(ANGER)));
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
