//! How the bike and the people on it move, for the eyes only.
//!
//! [`Motion`] reads the bike and never writes to it, so what the player sees changes neither the
//! ride nor what the client feels. It moves on at the fixed rate of the rules, and each frame
//! shows a pose between the last two: the same movement at 30, 60 and 120 frames per second.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use avian3d::prelude::*;
use benskin_sim::riding::Handling;
use bevy::{prelude::*, transform::TransformSystems};

use crate::{
    bike::{self, Bike, Controls, Feel, Fitted, Hands, WHEELBASE, Wobbling, heading},
    bike_view::Seated,
    climbing::Climbs,
    knock::Knocked,
    on_foot::OnFoot,
    weather::Day,
};

mod feet;
mod hit;
mod parts;
mod spring;

pub(crate) use feet::foot_later;
use feet::rests_on;
pub use hit::Hit;
pub(crate) use hit::falls_over;
use hit::{CRUSHING, FLOPS, lifts_off};
pub(crate) use parts::{MovingPart, move_the_parts, move_the_people};
use parts::{Part, find_the_parts, lean, seat_the_clients};
use spring::Spring;

/// Radius of a wheel of the model, in metres.
const WHEEL_RADIUS: f32 = 0.31;
/// Length of the swingarm, from the frame to the rear axle, in metres.
const SWINGARM: f32 = 0.434;
/// Length of a spring at rest, and how far its foot moves for each metre of the rear axle.
const SHOCK: f32 = 0.324;
const SHOCK_SHARE: f32 = 0.8;
/// A brake held at least this far locks the wheels, from 0 to 1.
const HARD_BRAKE: f32 = 0.9;
/// A bike slower than this is not braking any more, in metres per second.
const STOPPED: f32 = 0.1;
/// Below this speed, the handlebar turns as it does at this speed, in metres per second.
const SLOWEST_STEERING: f32 = 0.5;
/// How fast the handlebar follows the hands, per second.
const STEERING_RATE: f32 = 14.0;
const GRAVITY: f32 = 9.81;
/// Share of the lean of a real bike in the same turn. All of it would lay the bike down.
const LEAN_SHARE: f32 = 0.45;
const LEANING: Spring = Spring { swing: 8.0, calm: 0.8, most: 0.6 };
/// The body goes up and down on its wheels, in metres.
const SUSPENSION: Spring = Spring { swing: 14.0, calm: 0.35, most: 0.07 };
/// How far people sway for each metre per second that the bike loses at once, in radians per
/// second.
const SWAY: f32 = 1.3;
const SWAYING: Spring = Spring { swing: 8.0, calm: 0.6, most: 0.35 };
/// A jolt under this one throws nobody up, in metres per second.
const FIRM_SEAT: f32 = 0.8;
/// Share of a jolt that throws people up.
const THROWN: f32 = 0.5;
/// Nobody is thrown up faster, in metres per second.
const FASTEST_THROW: f32 = 1.5;
/// Angle of the stand once it is folded, towards the back, in radians.
const FOLDED: f32 = FRAC_PI_2;
/// How fast the stand folds, in radians per second.
const FOLDING: f32 = 6.0;

/// A bike whose driver got off. It rests on its stand.
#[derive(Component)]
pub struct OnStand;

/// Where a spring is, and how fast it moves.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Swinging {
    pub(crate) at: f32,
    rate: f32,
}

/// What the motion reads of a bike.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ride {
    /// Forward speed, in metres per second.
    pub speed: f32,
    /// Upward speed, in metres per second.
    pub climb: f32,
    /// How fast the bike turns, in radians per second. Left is positive.
    pub turning: f32,
    /// Where the hands turn the handlebar, between -1 and 1. Left is positive.
    pub steer: f32,
    /// How the bike answers them.
    pub handling: Handling,
    /// How far the throttle is open, between -1 and 1. Backwards is negative.
    pub throttle: f32,
    /// Whether the driver got off.
    pub on_stand: bool,
    /// Whether he gets off it or on it now, so his foot holds it.
    pub climbed: bool,
    /// What the last crash still does to the bike.
    pub hit: Hit,
}

/// Where each part of the bike is, compared to its place at rest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// How far the wheels rolled forward, in radians, within one turn.
    pub roll: f32,
    /// Angle of the handlebar, in radians. Left is positive.
    pub handlebar: f32,
    /// Angle of the bike, in radians. Left is positive.
    pub lean: f32,
    /// How high the body is above its place on the suspension, in metres.
    pub body: f32,
    /// How far people bend forward, in radians.
    pub sway: f32,
    /// How high people are above their seat, in metres.
    pub hop: f32,
    /// Angle of the stand, in radians: 0 when the bike rests on it.
    pub stand: f32,
    /// How far the front wheel is pushed back, in metres.
    pub crush: f32,
    /// How far the bike stands on its front wheel, in radians.
    pub dive: f32,
    /// How far the left foot of the driver is on its way: from 0, on its peg, to 1, on the ground.
    pub foot: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Motion::default().pose()
    }
}

impl Pose {
    /// The pose at this share of the way to `next`.
    #[must_use]
    pub fn towards(self, next: Self, share: f32) -> Self {
        let mix = |from: f32, to: f32| from + (to - from) * share;
        let rolled = (next.roll - self.roll + PI).rem_euclid(TAU) - PI;
        Self {
            roll: self.roll + rolled * share,
            handlebar: mix(self.handlebar, next.handlebar),
            lean: mix(self.lean, next.lean),
            body: mix(self.body, next.body),
            sway: mix(self.sway, next.sway),
            hop: mix(self.hop, next.hop),
            stand: mix(self.stand, next.stand),
            crush: mix(self.crush, next.crush),
            dive: mix(self.dive, next.dive),
            foot: mix(self.foot, next.foot),
        }
    }

    /// Where everything drawn of the bike is, around the ground below it.
    pub(crate) fn look(self) -> Transform {
        let lean = Quat::from_rotation_z(self.lean);
        let ground = Vec3::NEG_Y * bike::SIZE.y / 2.0;
        // The front wheel stays on the ground, and the whole bike goes on over it.
        let front = Vec3::NEG_Z * WHEELBASE / 2.0;
        let dive = Quat::from_rotation_x(-self.dive);
        let forward = Vec3::NEG_Z * self.crush;
        let at = ground + lean * (front + dive * (Vec3::Y * self.body - front) + forward);
        Transform::from_translation(at).with_rotation(lean * dive)
    }

    /// Where the middle of someone who sits on the bike is.
    fn person(self, Seated { seat, height }: Seated) -> Transform {
        let bent = Transform::from_translation(seat + Vec3::Y * self.hop)
            .with_rotation(Quat::from_rotation_x(-self.sway));
        self.look() * bent * Transform::from_xyz(0.0, height / 2.0, 0.0)
    }

    /// Where a part of the bike is, inside what holds it.
    fn part(self, moving: &MovingPart) -> Transform {
        let turn = match moving.part {
            Part::Handlebar => Quat::from_rotation_y(self.handlebar),
            Part::Wheel => Quat::from_rotation_z(self.roll),
            Part::Stand => Quat::from_rotation_z(self.stand),
            // The rear axle is behind, towards `x`.
            Part::Swingarm => Quat::from_rotation_z(-(self.body / SWINGARM).asin()),
            Part::Mudguard | Part::Shock => Quat::IDENTITY,
        };
        // The wheels stay on the ground while the body moves.
        let slide = match moving.part {
            Part::Wheel | Part::Mudguard => {
                Vec3::NEG_Y * self.body * moving.slide + moving.back * self.crush
            }
            Part::Handlebar | Part::Stand | Part::Swingarm | Part::Shock => Vec3::ZERO,
        };
        let long =
            if moving.part == Part::Shock { 1.0 + SHOCK_SHARE * self.body / SHOCK } else { 1.0 };
        let rest = moving.rest;
        rest.with_translation(rest.translation + slide)
            .with_rotation(rest.rotation * turn)
            .with_scale(rest.scale * Vec3::new(1.0, long, 1.0))
    }
}

/// How the bike and the people on it move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    roll: f32,
    handlebar: f32,
    lean: Swinging,
    body: Swinging,
    sway: Swinging,
    hop: Swinging,
    stand: f32,
    crush: Swinging,
    dive: Swinging,
    fall: Swinging,
    foot: f32,
    /// Forward and upward speed, a step ago.
    speed: f32,
    climb: f32,
}

impl Default for Motion {
    fn default() -> Self {
        let still = Swinging::default();
        Self {
            roll: 0.0,
            handlebar: 0.0,
            lean: still,
            body: still,
            sway: still,
            hop: still,
            stand: FOLDED,
            crush: still,
            dive: still,
            fall: still,
            foot: 0.0,
            speed: 0.0,
            climb: 0.0,
        }
    }
}

/// The angle that points the front wheel along the path of the bike.
fn steering_angle(handling: &Handling, speed: f32, steer: f32) -> f32 {
    let speed = speed.abs().max(SLOWEST_STEERING);
    (WHEELBASE * handling.turn_rate(speed, steer) / speed).atan()
}

fn locks_the_wheels(ride: &Ride) -> bool {
    ride.throttle <= -HARD_BRAKE && ride.speed > STOPPED
}

impl Motion {
    /// The motion a moment later, on a bike that rides like this.
    #[must_use]
    pub fn later(self, ride: &Ride, seconds: f32) -> Self {
        let rolled = if locks_the_wheels(ride) { 0.0 } else { ride.speed * seconds / WHEEL_RADIUS };
        // Nobody holds the handlebar of a bike on its side.
        let flops = FLOPS * ride.hit.lies;
        let hands = steering_angle(&ride.handling, ride.speed, ride.steer) + flops - self.handlebar;
        let lean = LEAN_SHARE * (ride.speed * ride.turning / GRAVITY).atan();
        let rides = (!ride.on_stand || ride.climbed) && ride.hit.lies == 0.0;
        let foot = foot_later(self.foot, ride.speed, rides, seconds);
        let jolt = ride.climb - self.climb;
        let stand = if ride.on_stand { 0.0 } else { FOLDED };
        let fold = FOLDING * seconds;
        Self {
            roll: (self.roll + rolled).rem_euclid(TAU),
            handlebar: self.handlebar + hands * (1.0 - (-STEERING_RATE * seconds).exp()),
            lean: LEANING.later(self.lean, lean + rests_on(foot), 0.0, seconds),
            // The body goes on as before while the wheels jump.
            body: SUSPENSION.later(self.body, 0.0, -jolt, seconds),
            sway: SWAYING.later(self.sway, 0.0, SWAY * (self.speed - ride.speed), seconds),
            hop: thrown_up(self.hop, jolt, seconds),
            stand: self.stand + (stand - self.stand).clamp(-fold, fold),
            crush: CRUSHING.later(self.crush, ride.hit.crush, 0.0, seconds),
            dive: lifts_off(self.dive, ride.hit.struck, seconds),
            fall: falls_over(self.fall, ride.hit.lies, seconds),
            foot,
            speed: ride.speed,
            climb: ride.climb,
        }
    }

    /// Where each part is now.
    #[must_use]
    pub fn pose(self) -> Pose {
        Pose {
            roll: self.roll,
            handlebar: self.handlebar,
            lean: self.lean.at + self.fall.at,
            body: self.body.at,
            sway: self.sway.at,
            hop: self.hop.at,
            stand: self.stand,
            crush: self.crush.at.max(0.0),
            dive: self.dive.at,
            foot: self.foot,
        }
    }
}

/// People leave their seat at a hard jolt, and fall back on it. Only the seat throws them: in the
/// air, they feel no jolt.
fn thrown_up(from: Swinging, jolt: f32, seconds: f32) -> Swinging {
    let sits = from.at <= 0.0;
    let throw = (THROWN * (jolt.abs() - FIRM_SEAT)).clamp(0.0, FASTEST_THROW);
    let rate = if sits { throw } else { from.rate } - GRAVITY * seconds;
    let at = from.at + rate * seconds;
    if at > 0.0 { Swinging { at, rate } } else { Swinging::default() }
}

/// The last two steps of the motion of a bike.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct Moving {
    before: Pose,
    now: Motion,
}

impl Moving {
    /// What a frame shows at this share of the way from the last step to the next.
    #[must_use]
    pub fn shown(&self, share: f32) -> Pose {
        self.before.towards(self.now.pose(), share)
    }
}

/// Moves what `BikeViewPlugin` shows, and the clients.
pub struct BikeMotionPlugin;

impl Plugin for BikeMotionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (watch, find_the_parts, seat_the_clients))
            // After the physics, so the motion sees where the bike really went.
            .add_systems(FixedLast, step)
            .add_systems(
                PostUpdate,
                (lean, move_the_people, move_the_parts).before(TransformSystems::Propagate),
            );
    }
}

fn watch(mut commands: Commands, bikes: Query<Entity, Added<Bike>>) {
    for bike in &bikes {
        commands.entity(bike).insert(Moving::default());
    }
}

type Ridden = (
    &'static Transform,
    &'static LinearVelocity,
    &'static AngularVelocity,
    &'static Wobbling,
    &'static Hands,
    &'static Fitted,
    Has<OnStand>,
    Option<&'static Knocked>,
    &'static mut Moving,
);

fn step(
    time: Res<Time>,
    controls: Res<Controls>,
    feel: Res<Feel>,
    day: Res<Day>,
    walkers: Query<&Climbs, With<OnFoot>>,
    mut bikes: Query<Ridden, With<Bike>>,
) {
    let climbed = walkers.iter().any(|climbs| climbs.share().is_some());
    for (place, velocity, spin, wobbling, hands, fitted, on_stand, knocked, mut moving) in
        &mut bikes
    {
        let seconds = time.delta_secs();
        let ride = Ride {
            speed: velocity.dot(heading(place)),
            climb: velocity.y,
            turning: spin.y,
            steer: hands.0 + wobbling.0.turn(),
            handling: feel.with(*fitted, day.weather()),
            throttle: controls.throttle,
            on_stand,
            climbed,
            hit: knocked.map(|it| Hit::of(it, heading(place), seconds)).unwrap_or_default(),
        };
        *moving = Moving { before: moving.now.pose(), now: moving.now.later(&ride, seconds) };
    }
}

#[cfg(test)]
mod tests;
