//! What every demo starts from: the hour, the weather, where the bike is and who is around.

use avian3d::prelude::{LinearVelocity, Position, Rotation};
use benskin_sim::{
    parts::Broken,
    quality::{Platform, Quality, initial_tier},
    region::Region,
    shop::Kit,
    wallet::Wallet,
    weather::{Sky, Weather},
};
use bevy::prelude::*;

use super::{place::Start, ready::is_ready};
use crate::{
    bike::{self, Bike, Fitted},
    cars::Cars,
    chase::Beasts,
    client::{Client, Passenger},
    crossing::Crossings,
    ground::Shape,
    parts::Damage,
    purse::Purse,
    riders::Traffic,
    townsfolk::Townsfolk,
    travel::{self, nights},
    watering::Watering,
    weather::{Day, DaysBefore, Wetness},
};

/// The bike waits this long before it rides off by itself, in seconds: the player can look first.
const LOOK_FIRST: f32 = 2.0;
/// How fast it gains speed, in metres per second, each second. A jump to its speed would scare the
/// client off.
const GAINS: f32 = 20.0;
/// Then it keeps its speed for this long, in seconds, and rolls on.
const RIDES_FOR: f32 = 1.5;
/// Something stopped the bike when it has less than this share of its last speed.
const STOPPED_UNDER: f32 = 0.8;

/// What a unit and the options of the command line choose.
#[derive(Resource, Debug, Clone, PartialEq)]
pub(super) struct Scene {
    pub(super) region: Region,
    /// So many nights have changed the town.
    pub(super) nights: u32,
    pub(super) hour: f32,
    /// Without one, the weather changes as on the first day.
    pub(super) weather: Option<Weather>,
    pub(super) start: Start,
    /// The bike rides off by itself at this speed, in metres per second.
    pub(super) speed: Option<f32>,
    /// The cash of the driver, in FCFA.
    pub(super) money: i64,
    pub(super) broken: Broken,
    pub(super) kit: Kit,
    /// Who sits behind the driver.
    pub(super) client: Option<Passenger>,
    /// Whether everybody of a normal game is in the street too.
    pub(super) busy: bool,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            region: Region::default(),
            nights: 0,
            hour: 10.0,
            weather: Some(Weather::Dry),
            start: Start::default(),
            speed: None,
            money: 20_000,
            broken: Broken::default(),
            kit: Kit::default(),
            client: Some(Passenger::LateStudent),
            busy: false,
        }
    }
}

/// The tier of a player who never picked one.
pub(super) fn usual_tier() -> Quality {
    initial_tier(None, Platform::of_this_build())
}

/// Sends everybody away, so that nothing disturbs what the player tries.
pub(super) fn empty_the_street(app: &mut App) {
    app.insert_resource(Crossings::EMPTY)
        .insert_resource(Traffic::EMPTY)
        .insert_resource(Beasts::EMPTY)
        .insert_resource(Cars { count: 0, ..default() })
        .insert_resource(Watering { seed: None })
        .insert_resource(Townsfolk::EMPTY);
}

pub(super) fn add(app: &mut App, scene: Scene) {
    if (scene.region, scene.nights) != (Region::default(), 0) {
        app.insert_resource(DaysBefore(scene.nights));
        travel::start_after(app, scene.region, nights::saved(scene.nights, None));
    }
    if scene.busy {
        app.insert_resource(Crossings::default())
            .insert_resource(Traffic::default())
            .insert_resource(Beasts::default())
            .insert_resource(Cars::default())
            .insert_resource(Watering::default())
            .insert_resource(Townsfolk::default());
    }
    if let Some(speed) = scene.speed {
        app.insert_resource(RidesOff { speed, since: 0.0, now: 0.0 }).add_systems(
            FixedUpdate,
            ride_off.run_if(resource_exists::<RidesOff>.and_then(is_ready)).before(bike::drive),
        );
    }
    app.insert_resource(scene);
}

type TheBike = (
    &'static mut Transform,
    &'static mut Position,
    &'static mut Rotation,
    &'static mut Damage,
    &'static mut Fitted,
);

/// Puts the scene in place of what the start of the game made.
pub(super) fn set(
    mut commands: Commands,
    scene: Res<Scene>,
    shape: Res<Shape>,
    bike: Single<TheBike, With<Bike>>,
    clients: Query<Entity, With<Client>>,
    (mut day, mut wetness, mut purse): (ResMut<Day>, ResMut<Wetness>, ResMut<Purse>),
) {
    let sky = scene.weather.map(Sky::always);
    *day = sky.map_or_else(|| day.clone(), Day::under).at_hour(scene.hour);
    // The rain of a demo fell for some time: the puddles are full.
    wetness.0 = if scene.weather == Some(Weather::Rain) { 1.0 } else { 0.0 };
    *purse = Purse::with(Wallet { cash: scene.money, mobile: 0 });

    let (mut place, mut position, mut rotation, mut damage, mut fitted) = bike.into_inner();
    let Start { at, towards } = scene.start;
    *place = bike::standing(&shape, at.x, at.y).with_rotation(bike::looking(towards));
    (position.0, *rotation) = (place.translation, place.rotation.into());
    (damage.0, fitted.0) = (scene.broken, scene.kit);

    for client in &clients {
        match scene.client {
            Some(who) => commands.entity(client).insert(who),
            None => {
                commands.entity(client).despawn();
                continue;
            }
        };
    }
}

/// The bike waits, then rides by itself until it hits something or some time has passed.
#[derive(Resource)]
struct RidesOff {
    speed: f32,
    /// How long the player sees it, in seconds.
    since: f32,
    /// Its speed at the last step, in metres per second.
    now: f32,
}

fn ride_off(
    mut commands: Commands,
    time: Res<Time>,
    mut plan: ResMut<RidesOff>,
    bike: Single<(&Transform, &mut LinearVelocity), With<Bike>>,
) {
    plan.since += time.delta_secs();
    if plan.since < LOOK_FIRST {
        return;
    }
    let (place, mut velocity) = bike.into_inner();
    let ahead = bike::heading(place);
    let speed = velocity.dot(ahead);
    let is_stopped = speed < STOPPED_UNDER * plan.now - 0.5;
    if is_stopped || plan.since > LOOK_FIRST + RIDES_FOR {
        commands.remove_resource::<RidesOff>();
        return;
    }
    // A bad road takes some speed each moment, and the crash must be as hard as asked.
    plan.now = plan.speed.min(plan.now + GAINS * time.delta_secs());
    velocity.0 += ahead * (plan.now - speed);
}
