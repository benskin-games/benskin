//! The ride that `just bench` measures: the real street, alone, the same way each time.

use avian3d::prelude::*;
use benskin_bench::{Scene, StillLoading};
use bevy::prelude::*;

use crate::{
    bike::{Bike, Controls},
    ground::{self, Town},
    parts::Damage,
    town_view::{Loading, Veil},
};

/// The seed of the ride. Another seed gives another path, so runs would not compare.
pub const SEED: u64 = 16;

/// Where the rider turns back, in metres. The last goat is before the far end.
const FAR_END: f32 = -275.0;
/// Before the wooden bench: a turn at 0 runs into it, and the bike stays there.
const NEAR_END: f32 = -25.0;
/// How far before the end of a shorter main street, in metres.
const BEFORE_THE_END: f32 = 15.0;
/// The same in the street of the large market, where the ride starts at the near end.
const MARKET: (f32, f32) = (310.0, 420.0);
/// How far a target is from the one before it, along the street, in metres.
const STRIDE: f32 = 25.0;
/// How far a target may be from the middle of the street, in metres.
const SWAY: f32 = 3.5;
/// The same between the goods of a market, which leave less room.
const SWAY_IN_THE_MARKET: f32 = 1.2;
/// The rider aims at the next target from here, in metres.
const REACHED: f32 = 6.0;
/// How hard the rider steers for each radian between where the bike points and the target.
const GRIP: f32 = 2.0;
/// Throttle in a sharp turn: at full speed the circle is wider than the road.
const TURNING_THROTTLE: f32 = 0.4;

/// Whoever is slower than this for so many steps stands before something, such as a car that comes the
/// other way: in metres per second.
const STANDS: f32 = 1.0;
const PATIENCE: u16 = 2 * 64;
/// Then the rider goes back for so many steps.
const GOES_BACK: u16 = 2 * 64;
/// From then on the ride stays this close to the middle, between the two rows of cars, in metres.
const BETWEEN_THE_CARS: f32 = 0.4;

/// Rides up and down the street for as long as the app runs.
pub struct RidePlugin {
    /// Chooses the path.
    pub seed: u64,
    /// Rides in the large market, in place of the main street.
    pub in_the_market: bool,
}

impl Default for RidePlugin {
    fn default() -> Self {
        Self { seed: SEED, in_the_market: false }
    }
}

impl Plugin for RidePlugin {
    fn build(&self, app: &mut App) {
        if self.in_the_market {
            app.add_systems(PostStartup, go_to_the_market.before(ground::load_around_the_bike));
        }
        let mut rider = Rider::new(self.seed, self.in_the_market);
        // In another town, the main street may be shorter.
        if let Some(Town(map)) = app.world().get_resource().filter(|_| !self.in_the_market) {
            let main = map.streets.iter().filter(|it| it.main);
            let end = main.map(|it| it.from.1.min(it.to.1)).fold(0.0, f32::min);
            rider.ends.0 = rider.ends.0.max(end + BEFORE_THE_END);
        }
        app.insert_resource(rider)
            .insert_resource(Scene {
                name: if self.in_the_market { "market" } else { "street" }.into(),
                notes: vec![
                    "no chase: the bike never stops, so no client flees, and the rider is alone"
                        .into(),
                ],
                seed: Some(self.seed),
                ..default()
            })
            // Each fixed step, not each frame: the frame rate must not change the path.
            .add_systems(FixedPreUpdate, steer)
            .add_systems(PostUpdate, wait_for_models);
    }
}

/// Aims at one target after another.
#[derive(Resource)]
struct Rider {
    dice: u64,
    target: Vec2,
    /// Down the street is negative, as in the scene.
    stride: f32,
    /// The far end and the near end of the ride.
    ends: (f32, f32),
    sway: f32,
    /// For how many steps the bike has stood.
    stood: u16,
}

impl Rider {
    fn new(seed: u64, in_the_market: bool) -> Self {
        let (start, ends, sway) = if in_the_market {
            (MARKET.1, MARKET, SWAY_IN_THE_MARKET)
        } else {
            (0.0, (FAR_END, NEAR_END), SWAY)
        };
        let target = Vec2::Y * start;
        let mut rider = Self { dice: seed, target, stride: -STRIDE, ends, sway, stood: 0 };
        rider.aim_further();
        rider
    }

    fn aim_further(&mut self) {
        if self.target.y + self.stride < self.ends.0 || self.target.y + self.stride > self.ends.1 {
            self.stride = -self.stride;
        }
        self.target = Vec2::new(self.roll() * self.sway, self.target.y + self.stride);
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

    fn controls(&mut self, bike: &Transform, speed: f32) -> Controls {
        let goes_back = self.stood >= PATIENCE;
        self.stood = if goes_back || speed < STANDS { self.stood + 1 } else { 0 };
        if self.stood == PATIENCE + GOES_BACK {
            self.stood = 0;
            self.sway = BETWEEN_THE_CARS.min(self.sway);
            self.target.x = 0.0;
        } else if goes_back {
            return Controls { throttle: -1.0, steer: 0.0 };
        }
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

fn go_to_the_market(mut bike: Single<(&mut Transform, &mut Position), With<Bike>>) {
    let (place, position) = &mut *bike;
    place.translation.z = MARKET.1;
    position.z = MARKET.1;
}

/// Without this, a model could appear during the measured ride. A model that cannot load does not
/// hold the ride back: the game shows a grey box.
fn wait_for_models(
    mut commands: Commands,
    assets: Option<Res<AssetServer>>,
    models: Query<&WorldAssetRoot>,
    (town, veil): (Option<Res<Loading>>, Option<Res<Veil>>),
) {
    let Some(assets) = assets else { return };
    let settled = |model: &WorldAssetRoot| {
        let state = assets.recursive_dependency_load_state(model.id());
        state.is_loaded() || state.is_failed()
    };
    let town_settled =
        town.is_none_or(|town| town.is_done()) && veil.is_none_or(|veil| veil.darkness() == 0.0);
    if town_settled && models.iter().all(settled) {
        commands.remove_resource::<StillLoading>();
    } else {
        commands.insert_resource(StillLoading);
    }
}

fn steer(
    mut rider: ResMut<Rider>,
    mut scene: ResMut<Scene>,
    mut controls: ResMut<Controls>,
    mut bike: Single<(&Transform, &Position, &LinearVelocity, &mut Damage), With<Bike>>,
) {
    let (transform, position, velocity, damage) = &mut *bike;
    scene.passes_through(position.0);
    if rider.stood >= PATIENCE {
        // A broken bike would creep for the rest of the ride.
        **damage = Damage::default();
    }
    *controls = rider.controls(transform, velocity.length());
}
