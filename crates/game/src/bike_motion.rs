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
    bike_view::{BikeLook, HasParts, Seated},
    client::{self, Client},
    weather::Day,
};

/// Radius of a wheel of the model, in metres.
const WHEEL_RADIUS: f32 = 0.31;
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

/// Something that swings around a place and calms down.
struct Spring {
    /// How fast it swings, in radians per second.
    swing: f32,
    /// How fast it calms down: at 1, it no longer swings.
    calm: f32,
    /// It never goes further.
    most: f32,
}

/// Where a spring is, and how fast it moves.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Swinging {
    at: f32,
    rate: f32,
}

impl Spring {
    /// The spring a moment later, pulled to `target` and pushed at once by `push`.
    fn later(&self, from: Swinging, target: f32, push: f32, seconds: f32) -> Swinging {
        let pull = self.swing * self.swing * (target - from.at);
        let rate = from.rate + push + (pull - 2.0 * self.calm * self.swing * from.rate) * seconds;
        let wanted = from.at + rate * seconds;
        let at = wanted.clamp(-self.most, self.most);
        Swinging { at, rate: if at == wanted { rate } else { 0.0 } }
    }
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
        }
    }

    /// Where everything drawn of the bike is, around the ground below it.
    pub(crate) fn look(self) -> Transform {
        let lean = Quat::from_rotation_z(self.lean);
        let ground = Vec3::NEG_Y * bike::SIZE.y / 2.0;
        Transform::from_translation(ground + lean * Vec3::Y * self.body).with_rotation(lean)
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
            Part::Mudguard => Quat::IDENTITY,
        };
        // The wheels stay on the ground while the body moves.
        let slide = match moving.part {
            Part::Wheel | Part::Mudguard => Vec3::NEG_Y * self.body * moving.slide,
            Part::Handlebar | Part::Stand => Vec3::ZERO,
        };
        let rest = moving.rest;
        rest.with_translation(rest.translation + slide).with_rotation(rest.rotation * turn)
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
        let hands = steering_angle(&ride.handling, ride.speed, ride.steer) - self.handlebar;
        let lean = LEAN_SHARE * (ride.speed * ride.turning / GRAVITY).atan();
        let jolt = ride.climb - self.climb;
        let stand = if ride.on_stand { 0.0 } else { FOLDED };
        let fold = FOLDING * seconds;
        Self {
            roll: (self.roll + rolled).rem_euclid(TAU),
            handlebar: self.handlebar + hands * (1.0 - (-STEERING_RATE * seconds).exp()),
            lean: LEANING.later(self.lean, lean, 0.0, seconds),
            // The body goes on as before while the wheels jump.
            body: SUSPENSION.later(self.body, 0.0, -jolt, seconds),
            sway: SWAYING.later(self.sway, 0.0, SWAY * (self.speed - ride.speed), seconds),
            hop: thrown_up(self.hop, jolt, seconds),
            stand: self.stand + (stand - self.stand).clamp(-fold, fold),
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
            lean: self.lean.at,
            body: self.body.at,
            sway: self.sway.at,
            hop: self.hop.at,
            stand: self.stand,
        }
    }
}

/// People leave their seat at a hard jolt, and fall back on it.
fn thrown_up(from: Swinging, jolt: f32, seconds: f32) -> Swinging {
    let throw = (THROWN * (jolt.abs() - FIRM_SEAT)).clamp(0.0, FASTEST_THROW);
    let rate = from.rate.max(throw) - GRAVITY * seconds;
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

/// A part that moves, of the model or of the boxes.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct MovingPart {
    part: Part,
    rest: Transform,
    /// How far the part slides along what holds it to go up by one metre: the fork is tilted.
    slide: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    /// It also holds the fork, the front wheel and the front mudguard.
    Handlebar,
    Wheel,
    Mudguard,
    Stand,
}

impl Part {
    fn named(name: &str) -> Option<Self> {
        match name {
            "handlebar" => Some(Self::Handlebar),
            "wheel_front" | "wheel_rear" => Some(Self::Wheel),
            "mudguard_front" => Some(Self::Mudguard),
            "stand" => Some(Self::Stand),
            _ => None,
        }
    }
}

impl MovingPart {
    /// Where the part is at rest, inside what holds it.
    pub(crate) fn rest(&self) -> Transform {
        self.rest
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

/// A part that a model does not have simply does not move.
fn find_the_parts(
    mut commands: Commands,
    looks: Query<Entity, Added<HasParts>>,
    children: Query<&Children>,
    parts: Query<(&Name, &Transform, &ChildOf)>,
    holders: Query<&Transform>,
) {
    for look in &looks {
        for entity in children.iter_descendants(look) {
            let Ok((name, &rest, holder)) = parts.get(entity) else { continue };
            let Some(part) = Part::named(name) else { continue };
            let up = holders.get(holder.parent()).map_or(1.0, |holder| holder.up().y);
            commands.entity(entity).insert(MovingPart { part, rest, slide: up.recip() });
        }
    }
}

fn seat_the_clients(mut commands: Commands, clients: Query<(Entity, &Transform), Added<Client>>) {
    for (client, place) in &clients {
        let seat = place.translation + Vec3::Y * (bike::SIZE.y - client::SIZE.y) / 2.0;
        commands.entity(client).insert(Seated { seat, height: client::SIZE.y });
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
    &'static mut Moving,
);

fn step(
    time: Res<Time>,
    controls: Res<Controls>,
    feel: Res<Feel>,
    day: Res<Day>,
    mut bikes: Query<Ridden, With<Bike>>,
) {
    for (place, velocity, spin, wobbling, hands, fitted, on_stand, mut moving) in &mut bikes {
        let ride = Ride {
            speed: velocity.dot(heading(place)),
            climb: velocity.y,
            turning: spin.y,
            steer: hands.0 + wobbling.0.turn(),
            handling: feel.with(*fitted, day.weather()),
            throttle: controls.throttle,
            on_stand,
        };
        *moving =
            Moving { before: moving.now.pose(), now: moving.now.later(&ride, time.delta_secs()) };
    }
}

fn lean(
    time: Res<Time<Fixed>>,
    bikes: Query<&Moving>,
    mut looks: Query<(&mut Transform, &ChildOf), With<BikeLook>>,
) {
    for (mut look, bike) in &mut looks {
        let Ok(moving) = bikes.get(bike.parent()) else { continue };
        *look = moving.shown(time.overstep_fraction()).look();
    }
}

pub(crate) fn move_the_people(
    time: Res<Time<Fixed>>,
    bikes: Query<&Moving>,
    mut people: Query<(&mut Transform, &Seated, &ChildOf)>,
) {
    for (mut person, seated, bike) in &mut people {
        let Ok(moving) = bikes.get(bike.parent()) else { continue };
        *person = moving.shown(time.overstep_fraction()).person(*seated);
    }
}

pub(crate) fn move_the_parts(
    time: Res<Time<Fixed>>,
    bikes: Query<&Moving>,
    holders: Query<&ChildOf>,
    mut parts: Query<(Entity, &MovingPart, &mut Transform)>,
) {
    for (entity, part, mut place) in &mut parts {
        let bike = holders.iter_ancestors(entity).find_map(|holder| bikes.get(holder).ok());
        let Some(moving) = bike else { continue };
        *place = moving.shown(time.overstep_fraction()).part(part);
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::riding::{TOP_SPEED, turn_rate};

    use super::*;

    const OTHERS: Handling = Handling::OTHERS;
    const STEP: f32 = 1.0 / 64.0;
    const FAST: Ride = Ride {
        speed: TOP_SPEED,
        climb: 0.0,
        turning: 0.0,
        steer: 0.0,
        handling: OTHERS,
        throttle: 1.0,
        on_stand: false,
    };

    /// The motion once the bike has ridden like this for some seconds.
    fn after(from: Motion, ride: Ride, seconds: f32) -> Motion {
        (0..(seconds / STEP) as u32).fold(from, |motion, _| motion.later(&ride, STEP))
    }

    fn riding() -> Motion {
        after(Motion::default(), FAST, 5.0)
    }

    fn in_a_turn(speed: f32, steer: f32) -> Ride {
        Ride { speed, steer, turning: turn_rate(speed, steer), ..FAST }
    }

    /// The poses that follow a change of ride.
    fn poses(ride: Ride, seconds: f32) -> Vec<Pose> {
        let mut motion = riding();
        (0..(seconds / STEP) as u32)
            .map(|_| {
                motion = motion.later(&ride, STEP);
                motion.pose()
            })
            .collect()
    }

    #[test]
    fn a_wheel_turns_once_for_each_length_of_its_edge() {
        let ride = Ride { speed: TAU * WHEEL_RADIUS / 4.0, ..FAST };
        let quarter = after(Motion::default(), ride, 1.0).pose().roll;
        assert!((quarter - TAU / 4.0).abs() < 1e-3, "{quarter}");
    }

    #[test]
    fn a_wheel_rolls_back_in_reverse() {
        let back = after(Motion::default(), Ride { speed: -0.1, throttle: -1.0, ..FAST }, 1.0);
        assert!(back.pose().roll > PI, "{}", back.pose().roll);
    }

    #[test]
    fn a_hard_brake_locks_the_wheels() {
        let before = riding();
        let after = after(before, Ride { throttle: -1.0, ..FAST }, 0.5);
        assert_eq!(before.pose().roll, after.pose().roll);
    }

    #[test]
    fn a_soft_brake_lets_the_wheels_roll() {
        let before = riding();
        let after = before.later(&Ride { throttle: -0.5, ..FAST }, STEP);
        assert!(before.pose().roll != after.pose().roll);
    }

    #[test]
    fn the_front_wheel_points_along_the_path() {
        for speed in [2.0, 6.0, TOP_SPEED] {
            let ride = in_a_turn(speed, 1.0);
            let angle = after(Motion::default(), ride, 2.0).pose().handlebar;
            let path = (WHEELBASE * ride.turning / speed).atan();
            assert!((angle - path).abs() < 1e-3, "{angle} is not {path} at {speed} m/s");
        }
    }

    #[test]
    fn the_handlebar_turns_the_same_way_in_reverse() {
        assert!(
            steering_angle(&OTHERS, -3.0, 1.0) > 0.0 && steering_angle(&OTHERS, -3.0, -1.0) < 0.0
        );
    }

    #[test]
    fn the_handlebar_turns_before_the_bike_moves() {
        assert!(steering_angle(&OTHERS, 0.0, 1.0) > 0.3);
    }

    #[test]
    fn the_bike_leans_into_a_turn_and_more_at_speed() {
        let lean =
            |speed, steer| after(Motion::default(), in_a_turn(speed, steer), 2.0).pose().lean;
        assert!(lean(5.0, 1.0) > 0.1 && lean(TOP_SPEED, 1.0) > lean(5.0, 1.0));
        assert!((lean(5.0, 1.0) + lean(5.0, -1.0)).abs() < 1e-6);
        assert!(lean(TOP_SPEED, 1.0) < LEANING.most);
    }

    #[test]
    fn a_left_lean_tips_the_bike_to_the_left_around_its_wheels() {
        let look = Pose { lean: 0.3, ..Pose::default() }.look();
        assert!((look * Vec3::Y).x < -0.2);
        assert_eq!(look.translation, Vec3::NEG_Y * bike::SIZE.y / 2.0);
    }

    #[test]
    fn a_landing_presses_the_body_down_then_the_bike_calms() {
        let landing = Motion { climb: -2.0, ..riding() };
        let landed = after(landing, FAST, 0.1);
        assert!(landed.pose().body < -0.02, "{}", landed.pose().body);
        let calm = after(landed, FAST, 2.0).pose();
        assert!(calm.body.abs() < 1e-3 && calm.hop == 0.0, "{calm:?}");
    }

    #[test]
    fn the_hardest_landing_stays_inside_the_suspension() {
        let mut motion = Motion { climb: -20.0, ..riding() };
        for _ in 0..200 {
            motion = motion.later(&FAST, STEP);
            assert!(motion.pose().body.abs() <= SUSPENSION.most);
            assert!(motion.pose().hop < 0.12, "{} m", motion.pose().hop);
        }
    }

    #[test]
    fn people_jump_on_a_bump_and_land_on_their_seat() {
        let jump = poses(Ride { climb: 2.0, ..FAST }, 1.0);
        assert!(jump.iter().any(|pose| pose.hop > 0.01));
        assert!(jump.iter().all(|pose| pose.hop >= 0.0));
        assert_eq!(jump.last().map(|pose| pose.hop), Some(0.0));
    }

    #[test]
    fn nobody_jumps_on_a_small_bump() {
        let ride = poses(Ride { climb: 0.6, ..FAST }, 1.0);
        assert!(ride.iter().all(|pose| pose.hop == 0.0));
    }

    #[test]
    fn people_bend_forward_under_the_brakes_and_sit_up_after() {
        let mut motion = riding();
        let mut ride = Ride { throttle: -1.0, ..FAST };
        while ride.speed > 0.0 {
            ride.speed = benskin_sim::riding::next_speed(ride.speed, -1.0, STEP).max(0.0);
            motion = motion.later(&ride, STEP);
        }
        assert!(motion.pose().sway > 0.1, "{}", motion.pose().sway);
        assert!(after(motion, ride, 3.0).pose().sway.abs() < 1e-3);
    }

    #[test]
    fn a_bent_head_is_ahead_of_its_seat() {
        let seated = Seated { seat: Vec3::Y, height: 1.0 };
        let person = Pose { sway: 0.3, ..Pose::default() }.person(seated);
        assert!((person * (Vec3::Y / 2.0)).z < -0.2);
        assert!((person * (Vec3::NEG_Y / 2.0)).distance(Vec3::Y * 0.5) < 1e-6);
    }

    #[test]
    fn people_lean_with_the_bike() {
        let pose = Pose { lean: 0.3, body: 0.02, ..Pose::default() };
        let person = pose.person(Seated { seat: Vec3::Y, height: 1.0 });
        assert!((person * (Vec3::NEG_Y / 2.0)).distance(pose.look() * Vec3::Y) < 1e-6);
        assert!(person.rotation.angle_between(pose.look().rotation) < 1e-3);
    }

    #[test]
    fn the_stand_goes_down_when_the_driver_gets_off_and_up_again() {
        let parked = Ride { speed: 0.0, throttle: 0.0, on_stand: true, ..FAST };
        let down = after(Motion::default(), parked, 1.0);
        assert_eq!(down.pose().stand, 0.0);
        assert_eq!(after(down, Ride { on_stand: false, ..parked }, 1.0).pose().stand, FOLDED);
    }

    #[test]
    fn a_wheel_never_rolls_back_between_two_steps() {
        let last = Pose { roll: TAU - 0.1, ..Pose::default() };
        let next = Pose { roll: 0.3, ..Pose::default() };
        let halfway = last.towards(next, 0.5).roll;
        assert!((halfway - TAU - 0.1).abs() < 1e-5, "{halfway}");
    }
}
