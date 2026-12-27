//! How someone gets into the cabin of a tricycle: they bend under the roof, put one foot on the floor and
//! then the other, and sit down. To get out, they do the same backwards.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::{
    body::Body,
    moves::{ramp, sides, through, turn_the_rest},
};

/// How far from the middle their hips are in the door, and how much higher than on the seat, in metres.
const DOOR: (f32, f32) = (0.52, 0.12);
/// Share of the way from the door to the seat where they turn to the back.
const INSIDE: f32 = 0.35;
/// How far they bend forward and inwards below the roof, in radians.
const BENDS: f32 = 0.78;
const TIPS: f32 = 0.38;
/// How far a foot comes up over the sill, in metres.
const STEP: f32 = 0.12;

/// The body at this share of the way from `on_foot`, at 0, to `seated`, at 1. The door is this far behind
/// the middle of the bike, in metres.
pub(super) fn step_in<'a>(
    seated: &Body<'a>,
    on_foot: &Body<'_>,
    side: f32,
    door: f32,
    share: f32,
) -> Option<Body<'a>> {
    let mut body = turn_the_rest(seated, on_foot, share);
    let (sits, stands) = (seated.seen("Hips")?, on_foot.seen("Hips")?);
    let in_the_door = Vec3::new(side * DOOR.0, sits.translation.y + DOOR.1, door);
    let inside = in_the_door.lerp(sits.translation, INSIDE).with_y(in_the_door.y);
    let hips = through(
        stands.translation,
        [(in_the_door, 0.12, 0.5), (inside, 0.4, 0.75), (sits.translation, 0.6, 1.0)],
        share,
    );
    let much = ramp(share, 0.05, 0.35) * ramp(-share, -0.95, -0.6);
    let bent = Quat::from_rotation_z(side * TIPS * much) * Quat::from_rotation_x(-BENDS * much);
    let turned = stands.rotation.slerp(sits.rotation, ramp(share, 0.0, 0.5));
    body.put("Hips", Transform::from_translation(hips).with_rotation(bent * turned));

    // The foot next to the bike goes first, and the outer one follows.
    let ([near, far], _) = sides(side);
    for (limb, starts, ends) in [(far, 0.1, 0.45), (near, 0.45, 0.85)] {
        let (from, to) = (on_foot.seen(limb[2])?, seated.seen(limb[2])?);
        let on_the_sill = Vec3::new(side * DOOR.0, to.translation.y, door);
        let way = [(on_the_sill, starts, ends), (to.translation, starts + 0.1, ends + 0.1)];
        let lifted = Vec3::Y * STEP * (PI * ramp(share, starts, ends)).sin();
        let at = lifted + through(from.translation, way, share);
        let turned = from.rotation.slerp(to.rotation, ramp(share, starts, ends));
        let ahead = (body.seen("Hips")?.rotation * Vec3::Z).with_y(0.0);
        let points = on_foot
            .points(limb)
            .unwrap_or(ahead)
            .lerp(ahead, ramp(share, 0.0, 0.2))
            .lerp(seated.points(limb).unwrap_or(ahead), ramp(share, 0.7, 1.0));
        body.reach(limb, Transform::from_translation(at).with_rotation(turned), points);
    }
    Some(body)
}
