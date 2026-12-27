//! A gamepad that shakes with the road: once for each jolt that a client would feel, and stronger for
//! a harder one.

use std::time::Duration;

use avian3d::prelude::LinearVelocity;
use benskin_sim::comfort;
use bevy::{
    input::gamepad::{GamepadRumbleIntensity, GamepadRumbleRequest},
    prelude::*,
    window::PrimaryWindow,
};

use crate::{
    bike::{self, Bike},
    bindings::Bindings,
    look::{Device, Pad},
    settings_page::{Page, riding},
    springs::Swallowed,
    travel::Over,
};

/// A jolt this hard shakes as strongly as the gamepad can, in metres per second.
const STRONGEST: f32 = 6.0;
/// How long one jolt shakes, in seconds.
const LASTS: f32 = 0.15;
/// The hands get a rest after each shake, so that a bad road never becomes one long shake.
const RESTS: f32 = 0.2;

/// Whether the player wants the gamepad to shake.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shakes(pub bool);

impl Default for Shakes {
    fn default() -> Self {
        Self(true)
    }
}

/// Lets the gamepad shake with the road.
pub struct ShakePlugin;

impl Plugin for ShakePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shakes>()
            .init_resource::<Bindings>()
            .add_message::<GamepadRumbleRequest>()
            .add_systems(FixedUpdate, shake.after(bike::drive));
    }
}

/// How strongly a jolt shakes the gamepad, from 0 to 1. The client's rule says which one counts.
fn strength(jolt: f32) -> Option<f32> {
    comfort::is_felt(jolt).then(|| (jolt.abs() / STRONGEST).min(1.0))
}

/// The light motor for a bump, and more and more of the heavy one for a harder hit.
fn motors(strength: f32) -> GamepadRumbleIntensity {
    GamepadRumbleIntensity { weak_motor: strength, strong_motor: strength * strength }
}

fn shake(
    // The next map turns the bike, and nobody feels that.
    (time, over): (Res<Time>, Option<Res<Over>>),
    bike: Single<(&LinearVelocity, &Swallowed), With<Bike>>,
    (page, device): (Option<Res<Page>>, Option<Res<Device>>),
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    (wanted, bindings, gamepads): (Res<Shakes>, Res<Bindings>, Query<(Entity, &Gamepad)>),
    (mut before, mut spared): (Local<Option<Vec3>>, Local<f32>),
    mut requests: MessageWriter<GamepadRumbleRequest>,
) {
    let velocity = bike.1.of_the_wheels(bike.0);
    let before = before.replace(velocity).filter(|_| over.is_none_or(|over| !over.is_changed()));
    let jolt = velocity.distance(before.unwrap_or(velocity));
    *spared = (*spared - time.delta_secs()).max(0.0);
    let holds = device.is_some_and(|device| *device == Device::Gamepad);
    let watches = window.is_none_or(|window| window.focused);
    if !wanted.0 || !holds || !watches || *spared > 0.0 || !riding(page) {
        return;
    }
    let Some(strength) = strength(jolt) else { return };
    // The one in the player's hands. Another one may lie on the table.
    let used = gamepads.iter().find(|(_, pad)| Pad::read(pad, &bindings).used());
    if let Some((gamepad, _)) = used.or_else(|| gamepads.iter().next()) {
        *spared = LASTS + RESTS;
        requests.write(GamepadRumbleRequest::Add {
            gamepad,
            duration: Duration::from_secs_f32(LASTS),
            intensity: motors(strength),
        });
    }
}

#[cfg(test)]
mod tests {
    use bevy::time::TimeUpdateStrategy;

    use super::*;

    const STEP: Duration = Duration::from_micros(15_625);

    /// A bike without physics, and a gamepad in the player's hands.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, ShakePlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
            .insert_resource(Device::Gamepad);
        app.world_mut().spawn((Bike, LinearVelocity::ZERO));
        app.world_mut().spawn(Gamepad::default());
        app.world_mut().spawn((PrimaryWindow, Window { focused: true, ..default() }));
        app.update();
        app.update();
        app
    }

    /// The strength of each shake, when the bike gets one of these jolts at each step.
    fn shakes(app: &mut App, jolts: &[f32]) -> Vec<f32> {
        let mut felt = Vec::new();
        for (at, jolt) in jolts.iter().enumerate() {
            let world = app.world_mut();
            let mut bikes = world.query_filtered::<&mut LinearVelocity, With<Bike>>();
            let side = if at % 2 == 0 { 1.0 } else { -1.0 };
            bikes.single_mut(world).unwrap().y += side * jolt;
            app.update();
            let mut asked = app.world_mut().resource_mut::<Messages<GamepadRumbleRequest>>();
            felt.extend(asked.drain().filter_map(|request| match request {
                GamepadRumbleRequest::Add { intensity, .. } => Some(intensity.weak_motor),
                GamepadRumbleRequest::Stop { .. } => None,
            }));
        }
        felt
    }

    #[test]
    fn a_harder_jolt_shakes_more_and_a_small_one_not_at_all() {
        assert_eq!(strength(0.5), None);
        let (bump, hole, crash) = (strength(1.5), strength(3.0), strength(20.0));
        assert!(bump.is_some() && bump < hole && hole < crash);
        assert_eq!(crash, Some(1.0));
        assert!(motors(0.25).strong_motor < 0.1 && motors(1.0).strong_motor == 1.0);
    }

    #[test]
    fn a_pothole_shakes_the_gamepad_once() {
        assert_eq!(shakes(&mut app(), &[3.0, 0.0, 0.0]), [0.5]);
    }

    #[test]
    fn a_bad_road_never_becomes_one_long_shake() {
        // A hard jolt at each of the 64 steps of one second.
        let felt = shakes(&mut app(), &[4.0; 64]).len();
        assert!((2..=3).contains(&felt), "{felt} shakes");
        assert!(felt as f32 * LASTS < 0.5);
    }

    #[test]
    fn nothing_shakes_when_the_player_does_not_ride_with_a_gamepad() {
        type Change = fn(&mut App);
        let changes: [Change; 4] = [
            |app| *app.world_mut().resource_mut::<Shakes>() = Shakes(false),
            |app| *app.world_mut().resource_mut::<Device>() = Device::Keys,
            |app| *app.world_mut().resource_mut::<Device>() = Device::Touch,
            |app| {
                let world = app.world_mut();
                world.query::<&mut Window>().single_mut(world).unwrap().focused = false;
            },
        ];
        for change in changes {
            let mut app = app();
            change(&mut app);
            assert!(shakes(&mut app, &[3.0, 3.0]).is_empty());
        }
    }

    #[test]
    fn nothing_shakes_behind_a_page() {
        let mut app = app();
        let mut page = Page::default();
        page.ask_first();
        app.insert_resource(page);
        assert!(shakes(&mut app, &[3.0]).is_empty());
    }
}
