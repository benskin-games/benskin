//! The ride that `just bench` measures: the real street, alone, the same way each time.

use avian3d::prelude::*;
use benskin_bench::{Scene, StillLoading};
use benskin_sim::{
    map::{Map, PlaceKind, Street},
    riding::TOWN_THROTTLE,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Controls},
    ground::{self, Shape, Town},
    parts::Damage,
    street,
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
/// How far the ride in the large market goes to each side of its middle, along its lane, in metres.
const AROUND_THE_MARKET: f32 = 60.0;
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
        let town = app.world().get_resource::<Town>();
        let first = || Map::first(street::SEED);
        let market = self.in_the_market.then(|| {
            Rider::in_the_market(self.seed, &town.map_or_else(first, |Town(map)| map.clone()))
        });
        let market = market.flatten();
        let in_the_market = market.is_some();
        if in_the_market {
            app.add_systems(PostStartup, go_to_the_market.before(ground::load_around_the_bike));
        } else if self.in_the_market {
            warn!("this map has no large market: the ride is on its main street");
        }
        let mut rider = market.unwrap_or_else(|| Rider::new(self.seed));
        // In another town, the main street may be shorter.
        if let Some(Town(map)) = app.world().get_resource().filter(|_| !in_the_market) {
            let main = map.streets.iter().filter(|it| it.main);
            let end = main.map(|it| it.from.1.min(it.to.1)).fold(0.0, f32::min);
            rider.ends.0 = rider.ends.0.max(end + BEFORE_THE_END);
        }
        app.insert_resource(rider)
            .insert_resource(Scene {
                name: if in_the_market { "market" } else { "street" }.into(),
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
    /// How far from the middle of the street, then how far along it. On the main street, these are `x` and `z`.
    target: Vec2,
    /// The parts of the lane that it rides on, or none on the main street.
    lane: Vec<Street>,
    /// Down the street is negative, as in the scene.
    stride: f32,
    /// The far end and the near end of the ride.
    ends: (f32, f32),
    sway: f32,
    /// For how many steps the bike has stood.
    stood: u16,
}

impl Rider {
    fn new(seed: u64) -> Self {
        Self::on(Vec::new(), seed, 0.0, (FAR_END, NEAR_END), SWAY)
    }

    /// On the lane of the large market, wherever the map puts it.
    fn in_the_market(seed: u64, map: &Map) -> Option<Self> {
        let market = map.places.iter().find(|it| it.kind == PlaceKind::Market);
        let at = market?.at;
        // The lane with the best road, where the goods stand.
        let here = map.streets.iter().filter(|it| it.passes(at));
        let best = here.max_by(|one, other| one.quality.total_cmp(&other.quality))?;
        let middle = best.before + best.locate(at.0, at.1).along;
        let mut lane: Vec<_> =
            map.streets.iter().filter(|it| it.lane == best.lane).cloned().collect();
        lane.sort_by(|one, other| one.before.total_cmp(&other.before));
        let long = lane.last().map_or(0.0, |it| it.before + it.length());
        let ends = ((middle - AROUND_THE_MARKET).max(0.0), (middle + AROUND_THE_MARKET).min(long));
        Some(Self::on(lane, seed, ends.1, ends, SWAY_IN_THE_MARKET))
    }

    fn on(lane: Vec<Street>, seed: u64, start: f32, ends: (f32, f32), sway: f32) -> Self {
        let target = Vec2::Y * start;
        let mut rider = Self { dice: seed, target, lane, stride: -STRIDE, ends, sway, stood: 0 };
        rider.aim_further();
        rider
    }

    /// Where a target is on the map, as `x` and `z`.
    fn place(&self, target: Vec2) -> Vec2 {
        let part = self.lane.iter().rev().find(|it| it.before <= target.y);
        part.or(self.lane.first())
            .map_or(target, |it| it.point(target.y - it.before, target.x).into())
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
        if bike.translation.xz().distance(self.place(self.target)) < REACHED {
            self.aim_further();
        }
        let wanted = self.place(self.target) - bike.translation.xz();
        // `angle_to` is positive to the right here, because Z points at the camera.
        let turn = -bike.forward().xz().angle_to(wanted);
        let steer = (turn * GRIP).clamp(-1.0, 1.0);
        let throttle = if turn.abs() > 1.0 { TURNING_THROTTLE } else { TOWN_THROTTLE };
        Controls { throttle, steer }
    }
}

fn go_to_the_market(
    (rider, shape): (Res<Rider>, Res<Shape>),
    mut bike: Single<(&mut Transform, &mut Position, &mut Rotation), With<Bike>>,
) {
    let start = rider.place(Vec2::Y * rider.ends.1);
    let ahead = (rider.place(rider.target) - start).normalize();
    let (place, position, rotation) = &mut *bike;
    **place = bike::standing(&shape, start.x, start.y).with_rotation(bike::looking(ahead));
    (position.0, **rotation) = (place.translation, place.rotation.into());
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
