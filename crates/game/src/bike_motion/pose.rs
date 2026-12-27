//! Where everything drawn of the bike is at one moment.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{Frame, Motion, MovingPart, parts::Part};
use crate::{
    bike::{self, WHEELBASE},
    bike_view::Seated,
};

/// Where each part of the bike is, compared to its place at rest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// How far the front wheel rolled forward, in radians, within one turn.
    pub roll: f32,
    /// The same of the rear wheel, which can be smaller.
    pub rear_roll: f32,
    /// Angle of the handlebar, in radians. Left is positive.
    pub handlebar: f32,
    /// Angle of the bike, in radians. Left is positive.
    pub lean: f32,
    /// How high the body is above its place on the suspension, in metres.
    pub body: f32,
    /// How much higher its front is than its back because of the springs, as an angle in radians.
    pub nod: f32,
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
    /// The lengths of the bike that takes this pose.
    pub frame: Frame,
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
        let rolled = |from: f32, to: f32| from + ((to - from + PI).rem_euclid(TAU) - PI) * share;
        Self {
            roll: rolled(self.roll, next.roll),
            rear_roll: rolled(self.rear_roll, next.rear_roll),
            handlebar: mix(self.handlebar, next.handlebar),
            lean: mix(self.lean, next.lean),
            body: mix(self.body, next.body),
            nod: mix(self.nod, next.nod),
            sway: mix(self.sway, next.sway),
            hop: mix(self.hop, next.hop),
            stand: mix(self.stand, next.stand),
            crush: mix(self.crush, next.crush),
            dive: mix(self.dive, next.dive),
            foot: mix(self.foot, next.foot),
            frame: next.frame,
        }
    }

    /// How high the body is above its place over the front wheel and over the rear one, in metres.
    fn over_the_wheels(self) -> [f32; 2] {
        let ahead = [WHEELBASE / 2.0, -WHEELBASE / 2.0 - self.frame.longer];
        ahead.map(|ahead| self.body + ahead * self.nod.sin())
    }

    /// Where everything drawn of the bike is, around the ground below it.
    pub(crate) fn look(self) -> Transform {
        let lean = Quat::from_rotation_z(self.lean);
        let ground = Vec3::NEG_Y * bike::SIZE.y / 2.0;
        // The front wheel stays on the ground, and the whole bike goes on over it.
        let front = Vec3::NEG_Z * WHEELBASE / 2.0;
        let dive = Quat::from_rotation_x(-self.dive);
        let forward = Vec3::NEG_Z * self.crush;
        let at = ground
            + lean * (front + dive * (Vec3::Y * (self.body + self.frame.lift) - front) + forward);
        let nod = Quat::from_rotation_x(self.nod);
        Transform::from_translation(at).with_rotation(lean * dive * nod)
    }

    /// Where the middle of someone who sits on the bike is.
    pub(super) fn person(self, Seated { seat, height }: Seated) -> Transform {
        let bent = Transform::from_translation(seat + Vec3::Y * self.hop)
            .with_rotation(Quat::from_rotation_x(-self.sway));
        self.look() * bent * Transform::from_xyz(0.0, height / 2.0, 0.0)
    }

    /// Where a part of the bike is, inside what holds it.
    pub(super) fn part(self, moving: &MovingPart) -> Transform {
        let [front, rear] = self.over_the_wheels();
        let frame = self.frame;
        let turn = match moving.part {
            Part::Handlebar => Quat::from_rotation_y(self.handlebar),
            Part::Wheel => Quat::from_rotation_z(self.roll),
            Part::RearWheel => Quat::from_rotation_z(self.rear_roll),
            Part::Stand => Quat::from_rotation_z(self.stand),
            // The rear axle is behind, towards `x`.
            Part::Swingarm => Quat::from_rotation_z(-frame.arm_turns(rear)),
            Part::Slider | Part::Mudguard | Part::Shock => Quat::IDENTITY,
        };
        // The wheels stay on the ground while the body moves.
        let slide = match moving.part {
            Part::Mudguard if !frame.mudguard_slides => Vec3::ZERO,
            Part::Wheel | Part::Slider | Part::Mudguard => {
                Vec3::NEG_Y * front * moving.slide + moving.back * self.crush
            }
            Part::RearWheel => Vec3::NEG_Y * rear * moving.slide + moving.back * self.crush,
            Part::Handlebar | Part::Stand | Part::Swingarm | Part::Shock => Vec3::ZERO,
        };
        let long = if moving.part == Part::Shock { 1.0 + frame.pulls(rear) } else { 1.0 };
        let rest = moving.rest;
        rest.with_translation(rest.translation + slide)
            .with_rotation(rest.rotation * turn)
            .with_scale(rest.scale * Vec3::new(1.0, long, 1.0))
    }
}
