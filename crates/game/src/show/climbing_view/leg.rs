//! A leg, told by the angles of its hip and its knee, as a doctor would.

use bevy::prelude::*;

use super::body::{Body, Limb};

/// How a leg is bent, seen from the hips, in degrees. Someone who stands straight has zero everywhere.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Leg {
    /// How far the thigh goes ahead, or back below zero.
    pub(super) ahead: f32,
    /// How far it goes out to its own side.
    pub(super) out: f32,
    /// How far it turns around itself, so that the bent knee brings the foot to the other leg.
    pub(super) turned: f32,
    pub(super) knee: f32,
}

/// 1 for a left limb, which is at `x` of the hips, and -1 for a right one.
fn hand(limb: Limb) -> f32 {
    if limb[0].starts_with("Left") { 1.0 } else { -1.0 }
}

impl Leg {
    /// Bends this leg of a body so.
    pub(super) fn shape(self, body: &mut Body<'_>, limb: Limb) -> Option<()> {
        let [ahead, out, turned, knee] =
            [self.ahead, self.out, self.turned, self.knee].map(f32::to_radians);
        let hand = hand(limb);
        let thigh = Vec3::new(hand * out.sin(), -out.cos() * ahead.cos(), out.cos() * ahead.sin());
        let points = Quat::from_axis_angle(thigh, -hand * turned)
            * Quat::from_rotation_arc(Vec3::NEG_Y, thigh)
            * Vec3::Z;
        let shin = thigh * knee.cos() - points * knee.sin();
        let hips = body.seen("Hips")?.rotation;
        let [hip, old_knee, ankle] = [0, 1, 2].map(|bone| body.seen(limb[bone]));
        let (hip, old_knee, ankle) = (hip?.translation, old_knee?.translation, ankle?);
        let goal = hip
            + hips * (thigh * hip.distance(old_knee) + shin * old_knee.distance(ankle.translation));
        body.reach(limb, ankle.with_translation(goal), hips * points);
        Some(())
    }
}
