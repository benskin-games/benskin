//! How someone gets on a bike: a step to its side, a hand on it, one leg over the seat, then they sit.
//! Whoever wears a long skirt turns around and sits down sideways. To get off, they do the same
//! backwards.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::body::{Body, Limb};

const LEFT_LEG: Limb = ["LeftUpLeg", "LeftLeg", "LeftFoot"];
const RIGHT_LEG: Limb = ["RightUpLeg", "RightLeg", "RightFoot"];
const LEFT_ARM: Limb = ["LeftArm", "LeftForeArm", "LeftHand"];
const RIGHT_ARM: Limb = ["RightArm", "RightForeArm", "RightHand"];

/// How far from the middle of the bike the foot stands that carries them, in metres.
const STANDS: f32 = 0.36;
/// The same for both feet of someone who sits down sideways.
const STANDS_ASIDE: f32 = 0.52;
/// How far from the middle the hips are while one leg goes up, in metres.
const HIPS: f32 = 0.3;
/// How high the hips go over the seat, in metres.
const OVER_THE_SEAT: f32 = 0.09;
/// How far they bend forward and to the side while the leg goes over, in radians.
const BENDS: f32 = 0.4;
const TIPS: f32 = 0.3;
/// How far a foot comes up in the step to the bike, in metres.
const STEP: f32 = 0.07;
/// The way of the ankle over the seat: from the middle to the side where they stand, up from the
/// ground, and back from the hips, in metres.
const BEHIND: [Vec3; 3] =
    [Vec3::new(0.42, 0.62, 0.48), Vec3::new(0.0, 1.08, 0.52), Vec3::new(-0.42, 0.85, 0.36)];
/// The same in front of them, when someone sits behind.
const IN_FRONT: [Vec3; 3] =
    [Vec3::new(0.38, 0.72, -0.28), Vec3::new(0.0, 1.14, -0.36), Vec3::new(-0.4, 0.8, -0.28)];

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

/// From 0 before `from` to 1 after `to`, slow at both ends.
fn ramp(share: f32, from: f32, to: f32) -> f32 {
    let share = ((share - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// From 0 up to 1 in the middle, and down again.
fn swell(share: f32, from: f32, to: f32) -> f32 {
    ramp(share, from, f32::midpoint(from, to)) * ramp(-share, -to, -f32::midpoint(from, to))
}

/// Goes through these places, one after the other, and cuts the corners.
fn through<const N: usize>(from: Vec3, places: [(Vec3, f32, f32); N], share: f32) -> Vec3 {
    places.into_iter().fold(from, |at, (to, starts, ends)| at.lerp(to, ramp(share, starts, ends)))
}

fn mirrored(at: Vec3, side: f32) -> Vec3 {
    Vec3::new(at.x * side, at.y, at.z)
}

/// Whether this one sits with both legs on one side.
fn sits_aside(seated: &Body) -> bool {
    let at = |foot| seated.seen(foot).map_or(0.0, |it: Transform| it.translation.x);
    at("LeftFoot") * at("RightFoot") > 0.0
}

/// The body at this share of the way from `on_foot`, at 0, to `seated`, at 1.
pub(super) fn climb<'a>(
    seated: &Body<'a>,
    on_foot: &Body<'_>,
    way: Way,
    share: f32,
) -> Option<Body<'a>> {
    let (sits, stands) = (seated.seen("Hips")?, on_foot.seen("Hips")?);
    let Way { side, in_front, .. } = way;
    let aside = sits_aside(seated);
    let mut body = seated.clone();
    body.turn_towards(on_foot, |bone| {
        let is_arm =
            ["Arm", "Hand", "Finger", "Thumb", "Shoulder"].iter().any(|it| bone.contains(it));
        1.0 - if is_arm { ramp(share, 0.0, 0.5) } else { ramp(share, 0.1, 0.7) }
    });

    // The hips.
    let beside = Vec3::new(side * HIPS, stands.translation.y - 0.03, sits.translation.z);
    let over = sits.translation + Vec3::Y * if aside { 0.03 } else { OVER_THE_SEAT };
    let hips = through(
        stands.translation,
        [(beside, 0.0, 0.4), (over, 0.3, 0.8), (sits.translation, 0.65, 1.0)],
        share,
    );
    let turned = stands.rotation.slerp(sits.rotation, ramp(share, 0.0, 0.4));
    let much = swell(share, 0.1, 0.9);
    // They bend over the bike, away from the leg that goes up. Its front is at `-z`.
    let bends = if aside {
        Quat::from_rotation_z(side * 0.6 * BENDS * much)
    } else {
        let forward = match (in_front, way.drives) {
            (true, _) => -0.4 * BENDS,
            (_, true) => BENDS,
            // The back of the one who drives is right in front of them.
            (_, false) => 0.0,
        };
        Quat::from_rotation_x(-forward * much) * Quat::from_rotation_z(-side * TIPS * much)
    };
    body.put("Hips", Transform::from_translation(hips).with_rotation(bends * turned));

    let (near_leg, far_leg) =
        if side < 0.0 { (LEFT_LEG, RIGHT_LEG) } else { (RIGHT_LEG, LEFT_LEG) };
    let (near_arm, far_arm) =
        if side < 0.0 { (LEFT_ARM, RIGHT_ARM) } else { (RIGHT_ARM, LEFT_ARM) };
    // Where they look: ahead, or away from the bike.
    let faces = if aside { Vec3::X * side } else { Vec3::NEG_Z };
    let faces = turned * sits.rotation.inverse() * faces;

    for (limb, is_near) in [(near_leg, true), (far_leg, false)] {
        let (from, to) = (on_foot.seen(limb[2])?, seated.seen(limb[2])?);
        let step = Vec3::Y * STEP * (PI * ramp(share, 0.0, 0.3)).sin();
        let at = if aside {
            // On the ground until the hips are on the seat. One foot comes up after the other.
            let apart = (to.translation.z - sits.translation.z).clamp(-0.1, 0.1);
            let spot =
                Vec3::new(side * STANDS_ASIDE, from.translation.y, sits.translation.z + apart);
            let late = if is_near { 0.0 } else { 0.06 };
            let ends = 0.94 + late;
            step + through(
                from.translation,
                [(spot, late, 0.3 + late), (to.translation, 0.62 + late, ends)],
                share,
            )
        } else if is_near {
            let spot = Vec3::new(side * STANDS, from.translation.y, sits.translation.z - 0.03);
            step + through(from.translation, [(spot, 0.0, 0.3), (to.translation, 0.78, 1.0)], share)
        } else {
            let ground = from.translation.y - 0.12;
            let base = Vec3::new(0.0, ground, sits.translation.z);
            let [up, across, down] =
                if in_front { IN_FRONT } else { BEHIND }.map(|at| base + mirrored(at, side));
            through(
                from.translation,
                [
                    (up, 0.14, 0.42),
                    (across, 0.32, 0.58),
                    (down, 0.5, 0.78),
                    (to.translation, 0.68, 1.0),
                ],
                share,
            )
        };
        let goal = Transform::from_translation(at)
            .with_rotation(from.rotation.slerp(to.rotation, ramp(share, 0.0, 0.5)));
        // The knee of the leg that goes over points out and down behind them, and up in front of them.
        let out = match (is_near || aside, in_front) {
            (true, _) => faces,
            (_, true) => faces + Vec3::Y,
            (_, false) => faces + Vec3::new(-side, -0.3, 0.0) * much,
        };
        let points = on_foot
            .points(limb)
            .unwrap_or(faces)
            .lerp(out.normalize(), ramp(share, 0.0, 0.25))
            .lerp(seated.points(limb).unwrap_or(faces), ramp(share, 0.75, 1.0));
        body.reach(limb, goal, points);
    }

    let hold = |body: &mut Body<'a>, limb: Limb, at: Transform, share: f32| {
        let Some((now, elbow)) = body.seen(limb[2]).zip(body.points(limb)) else { return };
        let goal = Transform::from_translation(now.translation.lerp(at.translation, share))
            .with_rotation(now.rotation.slerp(at.rotation, share));
        body.reach(limb, goal, elbow);
    };
    if way.drives {
        hold(&mut body, near_arm, seated.seen(near_arm[2])?, ramp(share, 0.05, 0.35));
        hold(&mut body, far_arm, seated.seen(far_arm[2])?, ramp(share, 0.4, 0.7));
    } else if let Some(at) = way.holds {
        let now = body.seen(near_arm[2])?;
        let holds = ramp(share, 0.05, 0.3) * ramp(-share, -1.0, -0.75);
        hold(&mut body, near_arm, now.with_translation(at), holds);
    }
    Some(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GROUND: f32 = -0.5;
    /// How long the thigh and the shin are, in metres.
    const BONE: f32 = 0.4;

    /// A plain body with these ankles, whose knees point ahead.
    fn body(hips: Vec3, feet: [Vec3; 2]) -> Body<'static> {
        let hip = |side: f32| hips + Vec3::new(side * 0.09, -0.09, 0.0);
        let knee = |foot: Vec3, side: f32| {
            let half = (foot - hip(side)) / 2.0;
            let ahead = Vec3::NEG_Z.reject_from(half).normalize();
            hip(side) + half + ahead * (BONE * BONE - half.length_squared()).max(0.0).sqrt()
        };
        Body::of(&[
            ("Hips", None, hips),
            ("LeftUpLeg", Some(0), hip(-1.0)),
            ("LeftLeg", Some(1), knee(feet[0], -1.0)),
            ("LeftFoot", Some(2), feet[0]),
            ("RightUpLeg", Some(0), hip(1.0)),
            ("RightLeg", Some(4), knee(feet[1], 1.0)),
            ("RightFoot", Some(5), feet[1]),
        ])
    }

    fn astride() -> Body<'static> {
        let foot = |side: f32| Vec3::new(side * 0.21, GROUND + 0.43, 0.2);
        body(Vec3::new(0.0, GROUND + 0.95, 0.27), [foot(-1.0), foot(1.0)])
    }

    fn standing(side: f32) -> Body<'static> {
        let foot = |aside: f32| Vec3::new(side * 0.75 + aside * 0.12, GROUND + 0.12, 0.2);
        body(Vec3::new(side * 0.75, GROUND + 0.9, 0.2), [foot(-1.0), foot(1.0)])
    }

    fn way(side: f32, in_front: bool) -> Way {
        Way { side, in_front, holds: None, drives: false }
    }

    fn ankles(body: &Body) -> [Vec3; 2] {
        ["LeftFoot", "RightFoot"].map(|foot| body.seen(foot).unwrap_or_default().translation)
    }

    #[test]
    fn it_starts_on_their_feet_and_ends_on_the_seat() {
        for side in [-1.0, 1.0] {
            for (share, end) in [(0.0, standing(side)), (1.0, astride())] {
                let now = climb(&astride(), &standing(side), way(side, false), share).unwrap();
                for (now, end) in ankles(&now).into_iter().zip(ankles(&end)) {
                    assert!(now.distance(end) < 0.03, "{now} is not {end} at {share}");
                }
            }
        }
    }

    #[test]
    fn the_far_foot_passes_over_the_seat_and_the_near_one_stays() {
        for (side, in_front) in [(-1.0, false), (1.0, false), (-1.0, true)] {
            for step in 0..=100_u8 {
                let share = f32::from(step) / 100.0;
                let now = climb(&astride(), &standing(side), way(side, in_front), share).unwrap();
                let feet = ankles(&now);
                let (near, far) = if side < 0.0 { (feet[0], feet[1]) } else { (feet[1], feet[0]) };
                if far.x.abs() < 0.12 {
                    assert!(far.y > GROUND + 0.9, "{far} goes through the seat at {share}");
                }
                assert!(near.x * side > 0.15, "{near} changes sides at {share}");
            }
        }
    }

    #[test]
    fn nothing_jumps() {
        for in_front in [false, true] {
            let at = |step: u8| {
                let share = f32::from(step) / 100.0;
                ankles(&climb(&astride(), &standing(-1.0), way(-1.0, in_front), share).unwrap())
            };
            for step in 1..=100_u8 {
                for (before, now) in at(step - 1).into_iter().zip(at(step)) {
                    assert!(before.distance(now) < 0.08, "{before} to {now} at {step}");
                }
            }
        }
    }
}
