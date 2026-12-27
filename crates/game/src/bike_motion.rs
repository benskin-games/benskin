//! How the bike and the people on it move, for the eyes only.
//!
//! [`Motion`] reads the bike and never writes to it, so what the player sees changes neither the
//! ride nor what the client feels. It moves on at the fixed rate of the rules, and each frame
//! shows a pose between the last two: the same movement at 30, 60 and 120 frames per second.

use std::f32::consts::{FRAC_PI_2, TAU};

use avian3d::prelude::*;
use benskin_sim::riding::Handling;
use bevy::{prelude::*, transform::TransformSystems};

use crate::{
    bike::{Bike, Controls, Feel, Fitted, Hands, WHEELBASE, Wobbling, heading},
    climbing::Climbs,
    flight::Flight,
    knock::Knocked,
    on_foot::OnFoot,
    springs::{Sprung, Swallowed},
    weather::Day,
};

mod feet;
mod frame;
mod hit;
mod parts;
mod pose;
mod spring;
mod suspension;

pub(crate) use feet::foot_later;
use feet::rests_on;
pub use frame::Frame;
pub use hit::Hit;
pub(crate) use hit::falls_over;
use hit::{CRUSHING, FLOPS, lifts_off};
pub(crate) use parts::{MovingPart, move_the_parts, move_the_people};
use parts::{find_the_parts, lean, seat_the_clients};
pub use pose::Pose;
use spring::Spring;
use suspension::{Struts, Suspended};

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

/// How the bike and the people on it move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    roll: f32,
    rear_roll: f32,
    handlebar: f32,
    lean: Swinging,
    struts: Struts,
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
    /// The bike itself.
    sprung: Suspended,
}

impl Default for Motion {
    fn default() -> Self {
        let still = Swinging::default();
        Self {
            roll: 0.0,
            rear_roll: 0.0,
            handlebar: 0.0,
            lean: still,
            struts: Struts::default(),
            sway: still,
            hop: still,
            stand: FOLDED,
            crush: still,
            dive: still,
            fall: still,
            foot: 0.0,
            speed: 0.0,
            climb: 0.0,
            sprung: Suspended::default(),
        }
    }
}

/// The angle that points the front wheel along the path of the usual bike.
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
        let rolled = if locks_the_wheels(ride) { 0.0 } else { ride.speed * seconds };
        let roll = |from: f32, radius: f32| (from + rolled / radius).rem_euclid(TAU);
        let [front, rear] = self.sprung.frame.wheels;
        // Nobody holds the handlebar of a bike on its side.
        let flops = FLOPS * ride.hit.lies;
        let turned = steering_angle(&ride.handling, ride.speed, ride.steer);
        let turned = self.sprung.frame.steers(turned);
        let hands = turned + flops - self.handlebar;
        let lean = LEAN_SHARE * (ride.speed * ride.turning / GRAVITY).atan();
        let balances = self.sprung.frame.balances;
        let lean = if balances { lean } else { 0.0 };
        let rides = balances && (!ride.on_stand || ride.climbed) && ride.hit.lies == 0.0;
        let foot = foot_later(self.foot, ride.speed, rides, seconds);
        let jolt = ride.climb - self.climb;
        let stand = if ride.on_stand { 0.0 } else { FOLDED };
        let fold = FOLDING * seconds;
        Self {
            roll: roll(self.roll, front),
            rear_roll: roll(self.rear_roll, rear),
            handlebar: self.handlebar + hands * (1.0 - (-STEERING_RATE * seconds).exp()),
            lean: LEANING.later(self.lean, lean + rests_on(foot), 0.0, seconds),
            struts: self.struts.later(&self.sprung, (self.speed, ride.speed), jolt, seconds),
            sway: SWAYING.later(self.sway, 0.0, SWAY * (self.speed - ride.speed), seconds),
            hop: thrown_up(self.hop, jolt, seconds),
            stand: self.stand + (stand - self.stand).clamp(-fold, fold),
            crush: CRUSHING.later(self.crush, ride.hit.crush, 0.0, seconds),
            dive: lifts_off(self.dive, ride.hit.struck, seconds),
            // It is too wide to fall on its side.
            fall: falls_over(self.fall, if balances { ride.hit.lies } else { 0.0 }, seconds),
            foot,
            speed: ride.speed,
            climb: ride.climb,
            sprung: self.sprung,
        }
    }

    /// The same motion of a bike with these springs and lengths, now in the air or not.
    #[must_use]
    pub(crate) fn of(self, sprung: Suspended) -> Self {
        Self { sprung, ..self }
    }

    /// Where each part is now.
    #[must_use]
    pub fn pose(self) -> Pose {
        Pose {
            roll: self.roll,
            rear_roll: self.rear_roll,
            handlebar: self.handlebar,
            lean: self.lean.at + self.fall.at,
            body: self.struts.body(),
            nod: self.struts.nod(),
            sway: self.sway.at,
            hop: self.hop.at,
            stand: self.stand,
            crush: self.crush.at.max(0.0),
            dive: self.dive.at,
            foot: self.foot,
            frame: self.sprung.frame,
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
        commands.entity(bike).insert(Moving::default()).insert_if_new(Frame::TAXI);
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
    Suspension,
    &'static mut Moving,
);
/// What the springs of a bike do.
type Suspension = (&'static Sprung, &'static Swallowed, &'static Flight, &'static Frame);

fn step(
    time: Res<Time>,
    controls: Res<Controls>,
    feel: Res<Feel>,
    day: Res<Day>,
    walkers: Query<&Climbs, With<OnFoot>>,
    mut bikes: Query<Ridden, With<Bike>>,
) {
    let climbed = walkers.iter().any(|climbs| climbs.share().is_some());
    for (
        place,
        velocity,
        spin,
        wobbling,
        hands,
        fitted,
        on_stand,
        knocked,
        suspension,
        mut moving,
    ) in &mut bikes
    {
        let (sprung, swallowed, flight, &frame) = suspension;
        let seconds = time.delta_secs();
        let ride = Ride {
            speed: velocity.dot(heading(place)),
            // The springs show what they swallow.
            climb: swallowed.of_the_wheels(velocity).y,
            turning: spin.y,
            steer: hands.0 + wobbling.0.turn(),
            handling: feel.with(*fitted, day.weather()),
            throttle: controls.throttle,
            on_stand,
            climbed,
            hit: knocked.map(|it| Hit::of(it, heading(place), seconds)).unwrap_or_default(),
        };
        let sprung = Suspended { springs: sprung.0, frame, flies: flight.is_on() };
        let now = moving.now.of(sprung).later(&ride, seconds);
        *moving = Moving { before: moving.now.pose(), now };
    }
}

#[cfg(test)]
use {
    crate::{bike, bike_view::Seated},
    frame::{SHOCK, SWINGARM, WHEEL_RADIUS},
    std::f32::consts::PI,
    suspension::SUSPENSION,
};

#[cfg(test)]
mod tests;
