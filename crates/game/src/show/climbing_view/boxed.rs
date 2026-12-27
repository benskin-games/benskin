//! How a client gets into the box of a tricycle: they stand on the step, face it, bring
//! one leg over the edge and then the other, turn to the front and sit down on the bench. To get out, they do the same backwards.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use super::{
    body::Body,
    moves::{ramp, sides, through, turn_the_rest},
};

/// How far the step and the edge are from the middle of the box, in metres.
const STEP: f32 = 0.64;
const EDGE: f32 = 0.62;
/// How far each foot is from the middle of the step, along the box, in metres.
const APART: f32 = 0.09;
/// How high an ankle is on the step and over the edge, from the hips on the bench, in metres.
const ON_THE_STEP: f32 = -0.65;
const OVER_THE_EDGE: f32 = 0.28;
/// The same for the hips on the way: how far aside, and how high.
const STANDS: (f32, f32) = (0.94, 0.12);
const OVER: (f32, f32) = (0.5, 0.26);
const INSIDE: (f32, f32) = (0.2, 0.22);
/// How far they bend forward as they climb, in radians.
const BENDS: f32 = 0.3;
/// How far a foot comes up on its way to the step, in metres.
const LIFTS: f32 = 0.08;

/// How far aside and how high the far foot hangs while the near one carries them on the step.
const HANGS: (f32, f32) = (0.95, -0.45);

/// When each foot is on its way to the step, over the edge and on the floor, as a share of the whole way.
type Times = [(f32, f32); 3];
const NEAR: Times = [(0.04, 0.18), (0.65, 0.79), (0.79, 0.93)];
const FAR: Times = [(0.2, 0.34), (0.34, 0.48), (0.49, 0.64)];

/// The body at this share of the way from `on_foot`, at 0, to `seated`, at 1. The step is this far behind the
/// middle of the bike, in metres.
pub(super) fn climb_in<'a>(
    seated: &Body<'a>,
    on_foot: &Body<'_>,
    side: f32,
    step: f32,
    share: f32,
) -> Option<Body<'a>> {
    let mut body = turn_the_rest(seated, on_foot, share);
    let (sits, stands) = (seated.seen("Hips")?, on_foot.seen("Hips")?);
    let bench = sits.translation;
    let at = |(aside, up): (f32, f32), behind: f32| {
        Vec3::new(side * aside, bench.y + up, step.lerp(bench.z, behind))
    };
    let hips = through(
        stands.translation,
        [
            (at(STANDS, 0.0), 0.12, 0.36),
            (at(OVER, 0.2), 0.48, 0.62),
            (at(INSIDE, 0.7), 0.62, 0.8),
            (bench, 0.8, 1.0),
        ],
        share,
    );
    let much = ramp(share, 0.05, 0.3) * ramp(-share, -0.98, -0.75);
    let to_the_box = Quat::from_rotation_y(side * FRAC_PI_2) * sits.rotation;
    let turned = stands
        .rotation
        .slerp(to_the_box, ramp(share, 0.0, 0.2))
        .slerp(sits.rotation, ramp(share, 0.66, 0.9));
    let bent = Quat::from_rotation_x(-BENDS * much);
    body.put("Hips", Transform::from_translation(hips).with_rotation(bent * turned));

    let ([near, far], _) = sides(side);
    let on_the_step = at((STEP, ON_THE_STEP), 0.0);
    for (limb, first, along, times) in
        [(far, at(HANGS, 0.0), APART, FAR), (near, on_the_step, -APART, NEAR)]
    {
        let along = Vec3::Z * along;
        let (from, to) = (on_foot.seen(limb[2])?, seated.seen(limb[2])?);
        let [up, over, down] = times;
        let above = at((EDGE, OVER_THE_EDGE), 0.1) + along;
        let lifted = Vec3::Y * LIFTS * (PI * ramp(share, up.0, up.1)).sin();
        let there = lifted
            + through(
                from.translation,
                [
                    (first + along, up.0, up.1),
                    (above, over.0, over.1),
                    (to.translation, down.0, down.1),
                ],
                share,
            );
        let turned = from.rotation.slerp(to.rotation, ramp(share, up.0, down.1));
        let ahead = (body.seen("Hips")?.rotation * Vec3::Z).with_y(0.0);
        let points = on_foot
            .points(limb)
            .unwrap_or(ahead)
            .lerp(ahead, ramp(share, 0.0, 0.2))
            .lerp(seated.points(limb).unwrap_or(ahead), ramp(share, 0.75, 1.0));
        body.reach(limb, Transform::from_translation(there).with_rotation(turned), points);
    }
    Some(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GROUND: f32 = -0.5;
    /// The edge of `player-cargo.glb`: how far it is from the middle, and how high, in metres.
    const WALL: (f32, f32) = (0.64, GROUND + 1.23);
    const DOOR: f32 = 0.84;
    /// How long the thigh and the shin are, in metres.
    const BONE: f32 = 0.42;
    const FEET: [&str; 2] = ["LeftFoot", "RightFoot"];

    fn body(hips: Vec3, foot: Vec3) -> Body<'static> {
        let hip = |side: f32| hips + Vec3::new(side * 0.09, -0.08, 0.0);
        let foot = |side: f32| hips + foot * Vec3::new(side, 1.0, 1.0);
        let knee = |side: f32| {
            let half = (foot(side) - hip(side)) / 2.0;
            let ahead = Vec3::NEG_Z.reject_from(half).normalize();
            hip(side) + half + ahead * (BONE * BONE - half.length_squared()).max(0.0).sqrt()
        };
        Body::of(&[
            ("Hips", None, hips),
            ("LeftUpLeg", Some(0), hip(-1.0)),
            ("LeftLeg", Some(1), knee(-1.0)),
            ("LeftFoot", Some(2), foot(-1.0)),
            ("RightUpLeg", Some(0), hip(1.0)),
            ("RightLeg", Some(4), knee(1.0)),
            ("RightFoot", Some(5), foot(1.0)),
        ])
    }

    fn on_the_way(side: f32, share: f32) -> Body<'static> {
        let seated = body(Vec3::new(0.0, GROUND + 1.145, 1.17), Vec3::new(0.09, -0.35, -0.42));
        let stands = Vec3::new(side * 1.05, GROUND + 0.92, DOOR);
        let on_foot = body(stands, Vec3::new(0.09, -0.83, 0.0));
        let body = climb_in(&seated, &on_foot, side, DOOR, share);
        body.expect("it has every bone")
    }

    fn feet(side: f32, share: f32) -> [Vec3; 2] {
        let body = on_the_way(side, share);
        FEET.map(|foot| body.seen(foot).expect("it has two feet").translation)
    }

    #[test]
    fn it_starts_on_the_ground_and_ends_on_the_floor_of_the_box() {
        for side in [-1.0, 1.0] {
            for (share, ankle) in [(0.0, 0.09), (1.0, 0.795)] {
                for foot in feet(side, share) {
                    assert!((foot.y - GROUND - ankle).abs() < 0.02, "{share}: {foot}");
                }
            }
        }
    }

    #[test]
    fn no_foot_goes_through_the_wall_of_the_box() {
        for side in [-1.0, 1.0] {
            let mut before = feet(side, 0.0);
            for step in 1..=400_u16 {
                let now = feet(side, f32::from(step) / 400.0);
                for (from, to) in before.into_iter().zip(now) {
                    let crosses = (from.x.abs() - WALL.0) * (to.x.abs() - WALL.0) < 0.0;
                    // Under the box, the step is as far out as its wall.
                    let below = to.y < GROUND + 0.6;
                    assert!(!crosses || below || to.y > WALL.1, "{side}: {to} at step {step}");
                    assert!(from.distance(to) < 0.03, "{side}: a jump at step {step}");
                }
                before = now;
            }
        }
    }

    #[test]
    fn one_foot_always_carries_them_until_they_sit() {
        for side in [-1.0, 1.0] {
            for step in 0..380_u16 {
                let share = f32::from(step) / 400.0;
                let (now, next) = (feet(side, share), feet(side, share + 0.0025));
                let rests = now.into_iter().zip(next).any(|(now, next)| now.distance(next) < 0.004);
                assert!(rests, "{side}: both feet move at {share}");
            }
        }
    }
}
