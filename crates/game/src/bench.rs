//! The ride that `just bench` measures: the real street, alone, the same way each time.

use avian3d::prelude::*;
use benskin_bench::{Scene, StillLoading};
use bevy::prelude::*;

use crate::{
    bike::{Bike, Controls},
    clouds::Models,
    light::TimeOfDay,
};

/// The seed of the ride. Another seed gives another path, so runs would not compare.
pub const SEED: u64 = 16;

/// Where the rider turns back, in metres. The last goat is before the far end.
const FAR_END: f32 = -275.0;
/// Before the wooden bench: a turn at 0 runs into it, and the bike stays there.
const NEAR_END: f32 = -25.0;
/// How far a target is from the one before it, along the street, in metres.
const STRIDE: f32 = 25.0;
/// How far a target may be from the middle of the street, in metres.
const SWAY: f32 = 3.5;
/// The rider aims at the next target from here, in metres.
const REACHED: f32 = 6.0;
/// How hard the rider steers for each radian between where the bike points and the target.
const GRIP: f32 = 2.0;
/// Throttle in a sharp turn: at full speed the circle is wider than the road.
const TURNING_THROTTLE: f32 = 0.4;

/// Rides up and down the street for as long as the app runs.
pub struct RidePlugin {
    /// Chooses the path.
    pub seed: u64,
}

impl Default for RidePlugin {
    fn default() -> Self {
        Self { seed: SEED }
    }
}

impl Plugin for RidePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Rider::new(self.seed))
            .insert_resource(Scene {
                name: "street".into(),
                notes: vec!["no chase: the game has none yet, so the rider is alone".into()],
                seed: Some(self.seed),
                ..default()
            })
            // Each fixed step, not each frame: the frame rate must not change the path.
            .add_systems(FixedPreUpdate, steer)
            .add_systems(PostUpdate, wait_for_models);
    }
}

/// The light may cost more at night, so a report says when its ride starts. Call it after
/// `choose_start_time`, on an app with the `RidePlugin`.
///
/// Not a system: one more system in `Startup` changes the order in which the street spawns, and
/// with it the path of the ride.
pub fn note_the_time(app: &mut App) {
    let hours = app.world().resource::<TimeOfDay>().hours();
    let minutes = (hours * 60.0).round() as u32;
    let note = format!("the street starts at {:02}:{:02}", minutes / 60, minutes % 60);
    app.world_mut().resource_mut::<Scene>().notes.push(note);
}

/// Aims at one target after another.
#[derive(Resource)]
struct Rider {
    dice: u64,
    target: Vec2,
    /// Down the street is negative, as in the scene.
    stride: f32,
}

impl Rider {
    fn new(seed: u64) -> Self {
        let mut rider = Self { dice: seed, target: Vec2::ZERO, stride: -STRIDE };
        rider.aim_further();
        rider
    }

    fn aim_further(&mut self) {
        if self.target.y + self.stride < FAR_END || self.target.y + self.stride > NEAR_END {
            self.stride = -self.stride;
        }
        self.target = Vec2::new(self.roll() * SWAY, self.target.y + self.stride);
    }

    /// The next number between -1 and 1, by `SplitMix64`.
    fn roll(&mut self) -> f32 {
        self.dice = self.dice.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut bits = self.dice;
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        bits ^= bits >> 31;
        // The top 16 bits fit in an `f32` without rounding.
        let [.., low, high] = bits.to_le_bytes();
        f32::from(u16::from_le_bytes([low, high])) / f32::from(u16::MAX) * 2.0 - 1.0
    }

    fn controls(&mut self, bike: &Transform) -> Controls {
        if bike.translation.xz().distance(self.target) < REACHED {
            self.aim_further();
        }
        let wanted = self.target - bike.translation.xz();
        // `angle_to` is positive to the right here, because Z points at the camera.
        let turn = -bike.forward().xz().angle_to(wanted);
        let steer = (turn * GRIP).clamp(-1.0, 1.0);
        let throttle = if turn.abs() > 1.0 { TURNING_THROTTLE } else { 1.0 };
        Controls { throttle, steer }
    }
}

/// Without this, a model could appear during the measured ride. A model that cannot load does not
/// hold the ride back: the game shows a grey box, or no clouds.
fn wait_for_models(
    mut commands: Commands,
    assets: Option<Res<AssetServer>>,
    models: Query<&WorldAssetRoot>,
    clouds: Option<Res<Models>>,
) {
    let Some(assets) = assets else { return };
    let settled = |model: &WorldAssetRoot| {
        let state = assets.recursive_dependency_load_state(model.id());
        state.is_loaded() || state.is_failed()
    };
    let clouds_settled = clouds.is_none_or(|clouds| clouds.missing(&assets));
    if clouds_settled && models.iter().all(settled) {
        commands.remove_resource::<StillLoading>();
    } else {
        commands.insert_resource(StillLoading);
    }
}

fn steer(
    mut rider: ResMut<Rider>,
    mut scene: ResMut<Scene>,
    mut controls: ResMut<Controls>,
    bike: Single<(&Transform, &Position), With<Bike>>,
) {
    let (transform, position) = *bike;
    scene.passes_through(position.0);
    *controls = rider.controls(transform);
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use benskin_bench::{BenchOptions, BenchPlugin, Finished};
    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::{SimulationPlugin, light::TimeOfDay};

    /// The report of a short ride that starts at `hours`.
    fn report_at(hours: f32) -> Result<String> {
        let options = BenchOptions {
            warm_up: Duration::from_secs(1),
            measured: Duration::from_secs(1),
            output: None,
            ..default()
        };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, RidePlugin::default()))
            .add_plugins(BenchPlugin::new(options)?)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(50)))
            .insert_resource(TimeOfDay::new(hours));
        note_the_time(&mut app);
        app.finish();
        app.cleanup();
        for _ in 0..10_000 {
            app.update();
            if let Some(finished) = app.world().get_resource::<Finished>() {
                return Ok(finished.0.table());
            }
        }
        Err("the ride never ends".into())
    }

    /// Or a report of the night could be taken for one of the day.
    #[test]
    fn the_report_says_at_what_time_the_ride_starts() -> Result {
        assert!(report_at(21.0)?.contains("starts at 21:00"), "{}", report_at(21.0)?);
        assert!(report_at(8.5)?.contains("starts at 08:30"));
        Ok(())
    }
}
