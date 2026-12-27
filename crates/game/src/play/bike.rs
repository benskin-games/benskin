//! Arcade handling: on dry ground the bike goes where it points. On wet ground it also slides, and in
//! grass it is slow.

use avian3d::prelude::*;
use benskin_sim::{
    contact::Wobble,
    crash::Obstacle,
    moving, pair,
    riding::{Handling, RUBS},
    shop::Kit,
    slip,
    weather::Weather,
};
use bevy::prelude::*;

use crate::{
    client::Client,
    climbing::Climbs,
    deep_water::Sinks,
    flight::{Flight, Stance},
    footing::Footing,
    gearbox::{Engine, Gearbox},
    ground::Shape,
    ground::Town,
    hazard::Puddle,
    headlamp::HeadlampSwitch,
    knock::Knocked,
    moving::Moves,
    parts::{Damage, Obstructs},
    power::PLAYER_LAYER,
    reaction::{self, Reactions},
    soiled::Soiled,
    springs::{self, Sprung, Swallowed},
    theft::Lent,
    travel,
    travel::Stays,
    turbo::Turbo,
    weather::Day,
};

/// How long a held brake keeps the bike still before it reverses, in seconds.
const STILL_BEFORE_REVERSE: f32 = 0.5;

/// Distance between the wheels, in metres.
pub const WHEELBASE: f32 = 1.3;
/// How fast the bike takes the slope of the ground, per second.
const PITCH_RATE: f32 = 15.0;
/// The bike never pitches further, in radians.
const MAX_PITCH: f32 = 0.35;

/// A bike this far under the ground fell through it, in metres. Beside the road, the triangles of
/// the ground are up to half as far from its rule.
const FELL_THROUGH: f32 = 0.6;

/// Size of the grey-box bike, in metres.
pub const SIZE: Vec3 = Vec3::new(0.6, 1.0, 1.9);

/// Height and length of what touches another bike in a load wider than the bike, in metres. It is
/// low on purpose: a bike only touches another one at the height of its own collider.
const LOAD: Vec3 = Vec3::new(0.0, 0.3, 0.5);

/// Any moto-taxi on the street.
#[derive(Component, Default)]
#[require(Wobbling, Driven, HeldStill, Sprung, Obstructs(Obstacle::Bike))]
pub struct Motorbike;

/// The player's bike.
#[derive(Component)]
#[require(Motorbike, Damage, Fitted, Lent, Soiled, Hands, HeadlampSwitch, Stays, Swallowed, Flight)]
pub struct Bike;

/// What the player fitted to the bike.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fitted(pub Kit);

/// Where the hands of the player turn the handlebar, between -1 and 1. Left is positive.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct Hands(pub f32);

/// How the player's bike rides. The other bikes always ride as [`Handling::OTHERS`].
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Feel(pub Handling);

impl Default for Feel {
    fn default() -> Self {
        Self(Handling::PLAYER)
    }
}

impl Feel {
    /// How the bike rides with this kit, in this weather.
    pub(crate) fn with(&self, kit: Fitted, weather: Weather) -> Handling {
        kit.0.rides().tunes(self.0).with_grip(kit.0.grip(weather))
    }
}

/// What another rider asks of their bike. The player's bike follows the [`Controls`] instead.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct Asked {
    /// Forward speed to reach, in metres per second.
    pub speed: f32,
    /// Whether to brake to get there.
    pub brakes: bool,
    /// Left is positive.
    pub steer: f32,
}

/// The handlebars of a bike that was just touched.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct Wobbling(pub Wobble);

/// The velocity of a bike before the physics stops it at an obstacle.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Driven(pub(crate) Vec3);

/// How long the brake has kept the bike still, in seconds.
#[derive(Component, Default)]
pub(crate) struct HeldStill(f32);

/// What the player asks for, each between -1 and 1.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct Controls {
    /// Forward is positive.
    pub throttle: f32,
    /// Left is positive.
    pub steer: f32,
}

/// Spawns the bike and applies the controls.
pub struct BikePlugin;

impl Plugin for BikePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Controls>()
            .init_resource::<Feel>()
            .init_resource::<Turbo>()
            .init_resource::<Gearbox>()
            .init_resource::<Stance>()
            .add_systems(Startup, spawn.in_set(crate::Builds::Bike))
            .add_systems(
                FixedUpdate,
                (springs::come_with_the_bike, climb_back, drive, pitch).chain(),
            );
        reaction::add(app);
    }
}

/// Rounded front and back, like wheels: a box would stop dead at a speed bump.
pub(crate) fn collider() -> Collider {
    let radius = SIZE.x / 2.0;
    let front = Vec3::new(0.0, radius - SIZE.y / 2.0, radius - SIZE.z / 2.0);
    Collider::capsule_endpoints(radius, front, front.with_z(-front.z))
}

/// The same with a load of this width, this far behind the middle of the bike, in metres.
pub(crate) fn collider_with_a_load(width: f32, behind: f32) -> Collider {
    if width <= SIZE.x {
        return collider();
    }
    let load = Collider::cuboid(width, LOAD.y, LOAD.z);
    let bike = (Vec3::ZERO, Quat::IDENTITY, collider());
    Collider::compound(vec![bike, (Vec3::Z * behind, Quat::IDENTITY, load)])
}

/// Where a bike stands at `x`, `z` on the ground, pointing towards -z.
pub(crate) fn standing(shape: &Shape, x: f32, z: f32) -> Transform {
    Transform::from_xyz(x, shape.0.height(x, z) + SIZE.y / 2.0 + 0.05, z)
}

/// How the ground rubs on a bike that has this share of its dry grip.
fn rubbing(grip: f32) -> Friction {
    Friction::new(RUBS * grip).with_combine_rule(CoefficientCombine::Min)
}

pub(crate) fn motorbike(place: Transform, collider: Collider) -> impl Bundle {
    (
        Motorbike,
        RigidBody::Dynamic,
        collider,
        rubbing(slip::DRY),
        // Only `drive` and `pitch` turn the bike: a slope under one wheel never steers it.
        LockedAxes::ROTATION_LOCKED,
        place,
        Visibility::default(),
    )
}

fn spawn(mut commands: Commands, shape: Res<Shape>, town: Option<Res<Town>>) {
    let first = town.map_or_else(
        || standing(&shape, 0.0, 0.0),
        |town| travel::first_place(&town.0, &shape, None),
    );
    // Beside the usual layer, the one that the low wires of the lanes are in the way of.
    let layers = CollisionLayers::new(LayerMask::DEFAULT | PLAYER_LAYER, LayerMask::ALL);
    commands.spawn((Name::new("Bike"), Bike, motorbike(first, collider()), layers));
}

/// Turns something that looks towards `-z` to this direction, seen from above.
pub(crate) fn looking(towards: Vec2) -> Quat {
    Quat::from_rotation_y((-towards.x).atan2(-towards.y))
}

/// Where the bike goes: its forward direction without its pitch.
pub fn heading(bike: &Transform) -> Vec3 {
    Vec3::Y.cross(*bike.right())
}

/// The parts of a bike that `drive` reads and writes.
type Ridden = (
    Entity,
    &'static Transform,
    Option<&'static Asked>,
    Option<&'static Damage>,
    Option<&'static Fitted>,
    Option<&'static Lent>,
    &'static mut LinearVelocity,
    &'static mut AngularVelocity,
    &'static mut Friction,
    &'static mut Wobbling,
    &'static mut Driven,
    &'static mut HeldStill,
    Option<&'static mut Hands>,
    Option<&'static Flight>,
);
/// A bike far from the player only slides along the street.
type WithPhysics = (With<Motorbike>, Without<RigidBodyDisabled>);

impl HeldStill {
    /// Next forward speed under the brake: first a stop, then a short wait, then the reverse.
    fn brake(&mut self, ride: Handling, current: f32, throttle: f32, seconds: f32) -> f32 {
        if self.0 >= STILL_BEFORE_REVERSE {
            return ride.next_speed(current, throttle, seconds);
        }
        let speed = ride.speed_towards(current, 0.0, true, seconds);
        if speed == 0.0 {
            self.0 += seconds;
        }
        speed
    }
}

/// Puts a bike that fell through the ground back on it. Nothing holds a bike that rides exactly
/// along the line where two pieces of ground meet.
fn climb_back(
    shape: Res<Shape>,
    mut bikes: Query<(&mut Transform, &mut LinearVelocity), WithPhysics>,
) {
    for (mut bike, mut velocity) in &mut bikes {
        let Vec3 { x, y, z } = bike.translation;
        let stands = standing(&shape, x, z).translation.y;
        if y < stands - FELL_THROUGH {
            warn!("a bike fell through the ground at {x}, {z}: it is back on it");
            bike.translation.y = stands;
            velocity.y = 0.0;
        }
    }
}

type Climbers<'w, 's> = Query<'w, 's, (), With<Climbs>>;

pub(crate) fn drive(
    (controls, feel, day): (Res<Controls>, Res<Feel>, Res<Day>),
    (engine, stance, mut reactions): (Engine, Res<Stance>, ResMut<Reactions>),
    (time, shape): (Res<Time>, Res<Shape>),
    // Nobody drives a bike that was just hit, nor one that sinks.
    mut bikes: Query<Ridden, (WithPhysics, Without<Knocked>, Without<Sinks>)>,
    puddles: Query<&CollidingEntities, With<Puddle>>,
    footing: Footing,
    (clients, climbers, movers): (Query<(), With<Client>>, Climbers, Query<&Moves>),
) {
    let load = pair::braking(clients.iter().count());
    let seconds = time.delta_secs();
    // What the player asked a moment ago, when the driver is tired or drunk.
    let controls = reactions.pass(*controls, seconds);
    let hands_of_the_driver = reactions.now().hands();
    let ground = footing.now();
    for (
        bike,
        transform,
        asked,
        damage,
        fitted,
        lent,
        mut velocity,
        mut spin,
        mut friction,
        mut wobbling,
        mut driven,
        mut still,
        hands,
        flight,
    ) in &mut bikes
    {
        let broken = damage.map(|damage| damage.0).unwrap_or_default();
        let forward = heading(transform);
        let right = *transform.right();
        let current = velocity.dot(forward);
        let Vec3 { x, z, .. } = transform.translation;
        // The other riders all ride the usual bike.
        let kind = fitted.map(|fitted| fitted.0.rides()).unwrap_or_default();
        let loan = lent.map(|lent| lent.0.on(kind)).unwrap_or_default();
        let grip = kind.bites(ground.grip(transform.translation));
        friction.set_if_neq(rubbing(grip));
        let ride = match asked {
            Some(_) => Handling::OTHERS,
            // The turbo comes first, so a bad engine weakens it too.
            None => engine
                .drives(feel.with(fitted.copied().unwrap_or_default(), day.weather()), current)
                .with_braking(load * broken.braking())
                .with_hands(hands_of_the_driver)
                .with_pickup(broken.pickup() * loan.pickup())
                .with_top_speed(broken.top_speed() * loan.top_speed()),
        };
        let ride = match movers.iter().next().filter(|_| asked.is_none()) {
            Some(moves) => moving::loaded(ride, moves.on_the_rack()),
            None => ride,
        }
        .through_grass(kind.feels_grass(ground.grass(transform.translation)))
        .uphill(shape.0.steep_with_banks(x, z, (forward.x, forward.z)))
        .on_ground(grip);
        let ride = flight.map_or(ride, |flight| flight.hold(ride, *stance));
        let speed = match asked {
            Some(asked) => ride.speed_towards(current, asked.speed, asked.brakes, seconds),
            // It waits for whoever gets on or off.
            None if !climbers.is_empty() => ride.speed_towards(current, 0.0, true, seconds),
            None if controls.throttle < 0.0 => {
                still.brake(ride, current, controls.throttle, seconds)
            }
            None => {
                still.0 = 0.0;
                let pull = if broken.chain_holds(time.elapsed_secs()) { 1.0 } else { 0.0 };
                ride.next_speed(current, controls.throttle * pull, seconds)
            }
        };
        let steer = match (asked, hands) {
            (Some(asked), _) => asked.steer,
            (None, Some(mut hands)) => {
                hands.0 = ride.next_steer(hands.0, controls.steer, seconds);
                hands.0
            }
            (None, None) => controls.steer,
        };
        let fall = velocity.y;
        let in_a_puddle = puddles.iter().any(|touching| touching.contains(&bike));
        let sideways = slip::sideways(velocity.dot(right), grip, in_a_puddle, seconds);
        velocity.0 = forward * speed + right * sideways;
        velocity.y = fall;
        let animal: f32 = movers.iter().filter(|_| asked.is_none()).map(Moves::pull).sum();
        let turn = steer + wobbling.0.turn() + broken.pull(speed) + animal;
        spin.0 = Vec3::Y * ride.turn_rate(speed, turn);
        wobbling.0 = wobbling.0.later(seconds);
        driven.0 = velocity.0;
    }
}

/// Lays both wheels on the ground. Only the pitch changes, so the bike never falls over.
fn pitch(
    (shape, time, stance): (Res<Shape>, Res<Time>, Res<Stance>),
    mut bikes: Query<(&mut Transform, Option<&Flight>), WithPhysics>,
) {
    for (mut bike, flight) in &mut bikes {
        let rate = flight.map_or(PITCH_RATE, |flight| flight.levels(*stance, PITCH_RATE));
        let blend = 1.0 - (-rate * time.delta_secs()).exp();
        let (yaw, pitch, _) = bike.rotation.to_euler(EulerRot::YXZ);
        let Vec3 { x, z, .. } = bike.translation;
        let ahead = heading(&bike);
        let slope = shape.0.climb(x, z, (ahead.x, ahead.z), WHEELBASE);
        let next = pitch + (slope.clamp(-MAX_PITCH, MAX_PITCH) - pitch) * blend;
        if next != pitch {
            bike.rotation = Quat::from_euler(EulerRot::YXZ, yaw, next, 0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::riding::{TOP_SPEED, next_speed};

    use super::*;

    #[test]
    fn a_bike_that_pitches_still_heads_along_the_street() {
        let pitched = Transform::from_rotation(Quat::from_rotation_x(MAX_PITCH));
        assert!(heading(&pitched).distance(Vec3::NEG_Z) < 1e-6, "{}", heading(&pitched));
    }

    #[test]
    fn full_throttle_never_exceeds_top_speed() {
        let speed = (0..1_000).fold(0.0, |speed, _| next_speed(speed, 1.0, 0.1));
        assert!((speed - TOP_SPEED).abs() < f32::EPSILON, "speed is {speed}");
    }

    #[test]
    fn releasing_the_throttle_slows_the_bike() {
        assert!(next_speed(10.0, 0.0, 0.1) < 10.0);
    }
}
