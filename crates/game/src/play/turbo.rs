//! The turbo of the player's bike. `benskin_sim::turbo` says how long it lasts.

use benskin_sim::{riding::Handling, turbo};
use bevy::prelude::*;

use crate::bike::{self, Controls};

/// Whether the player holds the turbo now. It only pushes a bike whose throttle is open.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TurboAsked(pub bool);

/// The turbo of the player's bike.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Turbo(pub turbo::Turbo);

impl Turbo {
    /// How the bike rides now.
    pub(crate) fn push(&self, ride: Handling) -> Handling {
        if self.0.is_on() { ride.with_turbo() } else { ride }
    }
}

/// Uses the turbo, and fills it again. `BikePlugin` holds the [`Turbo`] itself, since it drives with it.
pub struct TurboPlugin;

impl Plugin for TurboPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TurboAsked>().add_systems(FixedUpdate, burn.before(bike::drive));
    }
}

fn burn(
    time: Res<Time>,
    asked: Res<TurboAsked>,
    controls: Res<Controls>,
    mut turbo: ResMut<Turbo>,
) {
    let next = turbo.0.later(asked.0 && controls.throttle > 0.0, time.delta_secs());
    turbo.set_if_neq(Turbo(next));
}
