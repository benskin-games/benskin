//! The gears of the player's bike. `benskin_sim::gears` says what each one does.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{gears::Gear, quality::Platform, riding::Handling};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    bike::{self, Bike, Controls},
    bindings::Bindings,
    turbo::Turbo,
};

/// Whether this build lets the player shift. A phone has no room for it under the thumbs.
pub const OFFERED: bool = matches!(Platform::of_this_build(), Platform::Computer);

/// Whether the player wants to shift. Otherwise the bike does it by itself.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ManualGears(pub bool);

/// The gear that the player chose, or `None` while the bike shifts by itself.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Gearbox(pub Option<Gear>);

impl Gearbox {
    /// How the bike rides in this gear, at this speed.
    pub(crate) fn hold(self, ride: Handling, speed: f32) -> Handling {
        self.0.map_or(ride, |gear| ride.in_gear(gear, speed))
    }

    /// The player shifts one gear up or down.
    pub(crate) fn shift(&mut self, up: bool) {
        self.0 = self.0.map(|gear| if up { gear.up() } else { gear.down() });
    }
}

/// What the player asks of the engine beside the throttle.
#[derive(SystemParam)]
pub(crate) struct Engine<'w> {
    turbo: Res<'w, Turbo>,
    gearbox: Res<'w, Gearbox>,
}

impl Engine<'_> {
    /// How the bike rides at this speed.
    pub(crate) fn drives(&self, ride: Handling, speed: f32) -> Handling {
        self.gearbox.hold(self.turbo.push(ride), speed)
    }
}

/// Follows the choice of the player. `BikePlugin` holds the [`Gearbox`] itself, since it drives with it.
pub struct GearboxPlugin;

impl Plugin for GearboxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ManualGears>()
            .init_resource::<Bindings>()
            .add_systems(PreUpdate, follow.run_if(resource_changed::<ManualGears>))
            .add_systems(
                PreUpdate,
                make_room
                    .run_if(resource_changed::<ManualGears>.or_else(resource_changed::<Bindings>)),
            )
            .add_systems(FixedUpdate, rest.before(bike::drive));
    }
}

fn follow(manual: Res<ManualGears>, mut gearbox: ResMut<Gearbox>) {
    if gearbox.0.is_some() != manual.0 {
        gearbox.0 = manual.0.then(Gear::default);
    }
}

/// Gives the gears their buttons on the gamepad, also after the player went back to the first controls.
fn make_room(manual: Res<ManualGears>, mut bindings: ResMut<Bindings>) {
    if let Some(suited) = bindings.suited_to_gears(manual.0) {
        *bindings = suited;
    }
}

fn rest(
    controls: Res<Controls>,
    bike: Single<&LinearVelocity, With<Bike>>,
    mut gearbox: ResMut<Gearbox>,
) {
    let next = gearbox.0.map(|gear| gear.later(bike.length(), controls.throttle));
    gearbox.set_if_neq(Gearbox(next));
}
