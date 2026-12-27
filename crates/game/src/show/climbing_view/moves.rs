//! How someone gets on a bike. A client steps on a footrest, holds the driver, rises, and brings the other
//! leg over the seat with a bent knee. The driver stands on the ground and bends over the handlebar for
//! it. Whoever wears a long skirt turns around and sits down sideways. To get off, they do the same
//! backwards.
//!
//! The leg that goes over is given by the angles of its hip and its knee, never by the way of its foot.
//! So it only does what a person can do.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::{
    body::{Bent, Body, Limb},
    leg::Leg,
};

const LEFT_LEG: Limb = ["LeftUpLeg", "LeftLeg", "LeftFoot"];
const RIGHT_LEG: Limb = ["RightUpLeg", "RightLeg", "RightFoot"];
const LEFT_ARM: Limb = ["LeftArm", "LeftForeArm", "LeftHand"];
const RIGHT_ARM: Limb = ["RightArm", "RightForeArm", "RightHand"];

/// How far from the middle of the bike the foot of the driver stands that carries him, in metres.
const STANDS: f32 = 0.42;
/// The same for both feet of someone who sits down sideways.
const STANDS_ASIDE: f32 = 0.52;
/// How far a foot comes up in a step on the ground, and on the way to the footrest, in metres.
const STEP: f32 = 0.07;
const STEP_UP: f32 = 0.12;
/// Share of the length of a leg that carries someone, from the hip to the ankle.
const STRAIGHT: f32 = 0.97;

/// How this one gets on.
#[derive(Debug, Clone, Copy)]
pub(super) struct Way {
    /// The side where they stand: 1 on the right, and -1 on the left.
    pub(super) side: f32,
    /// Whether the leg goes over in front of them, because someone sits behind.
    pub(super) in_front: bool,
    /// Where the near hand holds on until they sit. Without a place, it goes where it is on the seat.
    pub(super) holds: Option<Vec3>,
    /// Whether both hands then hold the handlebar.
    pub(super) drives: bool,
}

/// How the body goes over the seat.
struct Over {
    /// How far the hips are from the middle of the bike while the leg goes up, and as it goes over, in metres.
    hips: [f32; 2],
    /// How far they bend forward, and away from the leg that goes up, in degrees.
    bends: f32,
    tips: f32,
    /// The leg as it leaves the ground, over the seat, and on its way down.
    leg: [Leg; 3],
}

const fn leg(ahead: f32, out: f32, turned: f32, knee: f32) -> Leg {
    Leg { ahead, out, turned, knee }
}

const CLIENT: Over = Over {
    hips: [0.34, 0.2],
    bends: 14.0,
    tips: 16.0,
    leg: [leg(-5.0, 0.0, 0.0, 88.0), leg(-12.0, 44.0, 0.0, 95.0), leg(40.0, 52.0, 0.0, 95.0)],
};
/// The same with someone behind.
const CLIENT_IN_FRONT: Over = Over {
    hips: [0.36, 0.24],
    bends: -4.0,
    tips: 12.0,
    leg: [leg(94.0, 0.0, 10.0, 112.0), leg(100.0, 30.0, 40.0, 112.0), leg(70.0, 48.0, 0.0, 110.0)],
};
const DRIVER: Over = Over {
    hips: [0.36, 0.26],
    bends: 46.0,
    tips: 16.0,
    leg: [leg(-5.0, 0.0, 0.0, 90.0), leg(-15.0, 48.0, 0.0, 95.0), leg(50.0, 52.0, 0.0, 90.0)],
};
const DRIVER_IN_FRONT: Over = Over {
    hips: [0.4, 0.28],
    bends: -14.0,
    tips: 18.0,
    leg: [leg(118.0, 0.0, 15.0, 100.0), leg(120.0, 36.0, 42.0, 85.0), leg(85.0, 50.0, 0.0, 95.0)],
};

/// From 0 before `from` to 1 after `to`, slow at both ends.
pub(super) fn ramp(share: f32, from: f32, to: f32) -> f32 {
    let share = ((share - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// Goes through these places, one after the other, and cuts the corners.
pub(super) fn through<const N: usize>(
    from: Vec3,
    places: [(Vec3, f32, f32); N],
    share: f32,
) -> Vec3 {
    places.into_iter().fold(from, |at, (to, starts, ends)| at.lerp(to, ramp(share, starts, ends)))
}

/// The same for the bones of a leg.
fn bends<const N: usize>(from: Bent, bent: [(Bent, f32, f32); N], share: f32) -> Bent {
    bent.into_iter().fold(from, |at, (to, starts, ends)| {
        let share = ramp(share, starts, ends);
        std::array::from_fn(|bone| at[bone].slerp(to[bone], share))
    })
}

/// Whether this one sits with both legs on one side.
fn sits_aside(seated: &Body) -> bool {
    let at = |foot| seated.seen(foot).map_or(0.0, |it: Transform| it.translation.x);
    at("LeftFoot") * at("RightFoot") > 0.0
}

/// The legs and the arms, those near to where they stand first.
pub(super) fn sides(side: f32) -> ([Limb; 2], [Limb; 2]) {
    if side < 0.0 {
        ([LEFT_LEG, RIGHT_LEG], [LEFT_ARM, RIGHT_ARM])
    } else {
        ([RIGHT_LEG, LEFT_LEG], [RIGHT_ARM, LEFT_ARM])
    }
}

/// The seated body with all of its joints on their way from those of the one on foot.
pub(super) fn turn_the_rest<'a>(seated: &Body<'a>, on_foot: &Body<'_>, share: f32) -> Body<'a> {
    let mut body = seated.clone();
    body.turn_towards(on_foot, |bone| {
        let is_arm =
            ["Arm", "Hand", "Finger", "Thumb", "Shoulder"].iter().any(|it| bone.contains(it));
        1.0 - if is_arm { ramp(share, 0.0, 0.5) } else { ramp(share, 0.1, 0.7) }
    });
    body
}

/// The body at this share of the way from `on_foot`, at 0, to `seated`, at 1.
pub(super) fn climb<'a>(
    seated: &Body<'a>,
    on_foot: &Body<'_>,
    way: Way,
    share: f32,
) -> Option<Body<'a>> {
    let mut body = turn_the_rest(seated, on_foot, share);
    if sits_aside(seated) {
        sit_down_aside(&mut body, seated, on_foot, way.side, share)?;
    } else {
        go_over(&mut body, seated, on_foot, way, share)?;
    }

    let (_, [near, far]) = sides(way.side);
    let hold = |body: &mut Body<'a>, limb: Limb, at: Transform, share: f32| {
        let Some((now, elbow)) = body.seen(limb[2]).zip(body.points(limb)) else { return };
        let goal = Transform::from_translation(now.translation.lerp(at.translation, share))
            .with_rotation(now.rotation.slerp(at.rotation, share));
        body.reach(limb, goal, elbow);
    };
    if way.drives {
        hold(&mut body, near, seated.seen(near[2])?, ramp(share, 0.05, 0.3));
        hold(&mut body, far, seated.seen(far[2])?, ramp(share, 0.1, 0.4));
    } else if let Some(at) = way.holds {
        let now = body.seen(near[2])?;
        let holds = ramp(share, 0.02, 0.2) * ramp(-share, -1.0, -0.8);
        hold(&mut body, near, now.with_translation(at), holds);
    }
    Some(body)
}

/// One leg carries them, and the other one goes over the seat.
fn go_over(
    body: &mut Body<'_>,
    seated: &Body<'_>,
    on_foot: &Body<'_>,
    way: Way,
    share: f32,
) -> Option<()> {
    let Way { side, in_front, drives, .. } = way;
    let over = match (drives, in_front) {
        (true, false) => DRIVER,
        (true, true) => DRIVER_IN_FRONT,
        (false, false) => CLIENT,
        (false, true) => CLIENT_IN_FRONT,
    };
    let (sits, stands) = (seated.seen("Hips")?, on_foot.seen("Hips")?);
    let ([near, far], _) = sides(side);
    let (ground, rest) = (on_foot.seen(near[2])?, seated.seen(near[2])?);

    // The foot that carries them.
    let carries = if drives {
        Vec3::new(side * STANDS, ground.translation.y, sits.translation.z - 0.03)
    } else {
        rest.translation
    };
    let steps = if drives { STEP } else { STEP_UP };
    let near_foot = Vec3::Y * steps * (PI * ramp(share, 0.13, 0.32)).sin()
        + through(
            ground.translation,
            [(carries, 0.13, 0.32), (rest.translation, 0.82, 1.0)],
            share,
        );

    // The hips: beside the bike, up on the leg that carries them, over the seat, and down.
    let hip = seated.seen(near[0])?.translation;
    let long = hip.distance(seated.seen(near[1])?.translation)
        + seated.seen(near[1])?.translation.distance(rest.translation);
    let bent = |much: f32| {
        Quat::from_rotation_x(-over.bends.to_radians() * much)
            * Quat::from_rotation_z(-side * over.tips.to_radians() * much)
    };
    let joint = bent(1.0) * (hip - sits.translation);
    let up = |x: f32| {
        let at = Vec3::new(side * x, 0.0, sits.translation.z);
        let aside = (at + joint - carries).with_y(0.0);
        let tall = (long * STRAIGHT).powi(2) - aside.length_squared();
        at.with_y(carries.y + tall.max(0.0).sqrt() - joint.y)
    };
    let away = if drives { 0.4 } else { 0.46 };
    let beside = Vec3::new(side * away, stands.translation.y - 0.02, sits.translation.z + 0.02);
    let hips = through(
        stands.translation,
        [
            (beside, 0.0, 0.24),
            (up(over.hips[0]), 0.26, 0.5),
            (up(over.hips[1]), 0.46, 0.68),
            (sits.translation, 0.62, 1.0),
        ],
        share,
    );
    let much = ramp(share, 0.05, 0.47) * ramp(-share, -0.98, -0.62);
    let turned = stands.rotation.slerp(sits.rotation, ramp(share, 0.0, 0.3));
    body.put("Hips", Transform::from_translation(hips).with_rotation(bent(much) * turned));

    // The leg that carries them. The knee points ahead.
    let ahead = (body.seen("Hips")?.rotation * Vec3::Z).with_y(0.0);
    let points = on_foot
        .points(near)?
        .lerp(ahead + Vec3::X * side * 0.2, ramp(share, 0.0, 0.2))
        .lerp(seated.points(near)?, ramp(share, 0.7, 1.0));
    let turned = ground.rotation.slerp(rest.rotation, ramp(share, 0.13, 0.32));
    body.reach(near, Transform::from_translation(near_foot).with_rotation(turned), points);

    // The other leg takes the first step, and stands until they rise.
    let from = on_foot.seen(far[2])?;
    let stays = Vec3::new(side * (away - 0.06), from.translation.y, sits.translation.z + 0.1);
    let at = Vec3::Y * STEP * (PI * ramp(share, 0.0, 0.16)).sin()
        + from.translation.lerp(stays, ramp(share, 0.0, 0.16));
    let points = on_foot.points(far)?.lerp(ahead, ramp(share, 0.0, 0.12));
    body.reach(far, from.with_translation(at), points);
    let on_the_ground = body.bent(far)?;
    let foot = on_foot.bent(far)?[2];
    let mut shaped = [on_the_ground; 3];
    for (shape, leg) in shaped.iter_mut().zip(over.leg) {
        leg.shape(body, far)?;
        let [upper, lower, _] = body.bent(far)?;
        *shape = [upper, lower, foot];
    }
    let [leaves, above, down] = shaped;
    let now = bends(
        on_the_ground,
        [
            (leaves, 0.25, 0.5),
            (above, 0.45, 0.64),
            (down, 0.6, 0.82),
            (seated.bent(far)?, 0.76, 1.0),
        ],
        share,
    );
    body.bend(far, now);
    Some(())
}

/// They turn their back to the bike and sit down, and both feet come up after.
fn sit_down_aside(
    body: &mut Body<'_>,
    seated: &Body<'_>,
    on_foot: &Body<'_>,
    side: f32,
    share: f32,
) -> Option<()> {
    let (sits, stands) = (seated.seen("Hips")?, on_foot.seen("Hips")?);
    let beside = Vec3::new(side * 0.3, stands.translation.y - 0.03, sits.translation.z);
    let hips = through(
        stands.translation,
        [
            (beside, 0.0, 0.4),
            (sits.translation + Vec3::Y * 0.03, 0.3, 0.8),
            (sits.translation, 0.65, 1.0),
        ],
        share,
    );
    let turned = stands.rotation.slerp(sits.rotation, ramp(share, 0.0, 0.4));
    let much = ramp(share, 0.1, 0.5) * ramp(-share, -0.9, -0.5);
    let bent = Quat::from_rotation_z(side * 0.24 * much);
    body.put("Hips", Transform::from_translation(hips).with_rotation(bent * turned));
    let faces = turned * sits.rotation.inverse() * Vec3::X * side;

    let ([near, far], _) = sides(side);
    for (limb, late) in [(near, 0.0), (far, 0.06)] {
        let (from, to) = (on_foot.seen(limb[2])?, seated.seen(limb[2])?);
        // On the ground until the hips are on the seat. One foot comes up after the other.
        let apart = (to.translation.z - sits.translation.z).clamp(-0.1, 0.1);
        let spot = Vec3::new(side * STANDS_ASIDE, from.translation.y, sits.translation.z + apart);
        let at = Vec3::Y * STEP * (PI * ramp(share, 0.0, 0.3)).sin()
            + through(
                from.translation,
                [(spot, late, 0.3 + late), (to.translation, 0.62 + late, 0.94 + late)],
                share,
            );
        let goal = Transform::from_translation(at)
            .with_rotation(from.rotation.slerp(to.rotation, ramp(share, 0.0, 0.5)));
        let points = on_foot
            .points(limb)
            .unwrap_or(faces)
            .lerp(faces, ramp(share, 0.0, 0.25))
            .lerp(seated.points(limb).unwrap_or(faces), ramp(share, 0.75, 1.0));
        body.reach(limb, goal, points);
    }
    Some(())
}

#[cfg(test)]
mod tests;
