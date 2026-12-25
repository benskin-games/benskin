//! How a leg bends so that its foot reaches the ground. Everything is seen from the bike, which looks
//! towards `-z`, so its left is at `-x`.

use std::f32::consts::PI;

use bevy::prelude::*;

/// Where the front of the foot stands, from the middle of the bike to its left, in metres.
const ASIDE: f32 = 0.34;
/// How far behind its peg, in metres: the leg passes behind the peg.
const BEHIND_THE_PEG: f32 = 0.1;
/// Height of the bone at the front of a foot that stands on the ground, in metres.
const SOLE: f32 = 0.025;
/// How far the heel comes up, in radians: a rider stands on the front of the foot.
const HEEL_UP: f32 = 0.2;
/// How far the foot swings out on its way, around the peg, in metres.
const AROUND: f32 = 0.08;
/// Share of its length that a leg never passes, so its knee never snaps.
const LONGEST: f32 = 0.995;
/// How far the hip comes down for ground that the leg does not reach, in metres.
const HIP_DROPS: f32 = 0.05;
/// Where the knee of a leg that stands points: ahead, and a little out.
const KNEE: Vec3 = Vec3::new(-0.3, 0.0, -1.0);

/// Where a foot goes.
pub(super) struct Step<'a> {
    /// From 0, on its peg, to 1, on the ground.
    pub(super) share: f32,
    /// Height of the ground at a place beside the bike.
    pub(super) ground: &'a dyn Fn(Vec3) -> f32,
}

/// A left leg as the clip holds it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Leg {
    /// What holds it.
    hips: Transform,
    /// The thigh, the shin, the foot and the front of the foot, each inside the one before.
    bones: [Transform; 4],
}

impl Leg {
    pub(super) fn new(hips: Transform, bones: [Transform; 4]) -> Self {
        Self { hips, bones }
    }

    /// Each bone, seen from the bike.
    fn seen(&self) -> [Transform; 4] {
        let mut holder = self.hips;
        self.bones.map(|bone| {
            holder = holder * bone;
            holder
        })
    }

    /// The thigh, the shin and the foot, each inside what holds it, during this step.
    pub(super) fn stepped(&self, step: &Step) -> [Transform; 3] {
        let [thigh, shin, foot, toes] = self.seen();
        let [hip, knee, ankle] = [thigh, shin, foot].map(|it| it.translation);
        let share = step.share.clamp(0.0, 1.0);
        let smooth = share * share * (3.0 - 2.0 * share);

        let level = Quat::from_rotation_x(-HEEL_UP * smooth) * foot.rotation;
        let sole = level * foot.rotation.inverse() * (toes.translation - ankle);
        let beside = Vec3::new(-ASIDE, 0.0, toes.translation.z + BEHIND_THE_PEG);
        let stands = beside.with_y((step.ground)(beside) + SOLE) - sole;
        let around = Vec3::NEG_X * AROUND * (PI * smooth).sin();
        let goal = ankle.lerp(stands, smooth) + around;

        let (upper, lower) = (hip.distance(knee), knee.distance(ankle));
        let longest = (upper + lower) * LONGEST;
        let misses = (goal - hip).length() - longest;
        let new_hip = hip + (goal - hip).normalize_or_zero() * misses.clamp(0.0, HIP_DROPS);
        let reach = (goal - new_hip).clamp_length_max(longest);
        let bends =
            |towards: Vec3, along: Vec3| towards.reject_from(along).normalize_or(Vec3::NEG_Z);
        let bent = bends(knee - hip, ankle - hip);
        let points = bends(bent.lerp(KNEE.normalize(), smooth), reach);
        // The knee is where both bones end.
        let far = reach.length();
        let along = (far * far + upper * upper - lower * lower) / (2.0 * far);
        let out = (upper * upper - along * along).max(0.0).sqrt();
        let new_knee = new_hip + reach / far * along + points * out;
        let new_ankle = new_hip + reach;

        // The knee is a hinge: both bones turn with it, or the cloth around it would wring.
        let (hinge, new_hinge) = ((ankle - hip).cross(bent), reach.cross(points));
        let turned = |from: Vec3, to: Vec3, rotation: Quat| {
            facing(to, new_hinge) * facing(from, hinge).inverse() * rotation
        };
        let thigh = turned(knee - hip, new_knee - new_hip, thigh.rotation);
        let shin = turned(ankle - knee, new_ankle - new_knee, shin.rotation);
        let turns =
            [self.hips.rotation.inverse() * thigh, thigh.inverse() * shin, shin.inverse() * level];
        let [thigh, shin, foot, _] = self.bones;
        let hip = self.hips.compute_affine().inverse().transform_point3(new_hip);
        let [thigh_turn, shin_turn, foot_turn] = turns.map(Quat::normalize);
        [
            thigh.with_translation(hip).with_rotation(thigh_turn),
            shin.with_rotation(shin_turn),
            foot.with_rotation(foot_turn),
        ]
    }
}

/// The turn that brings `y` along a bone, and `x` along the hinge of the knee.
fn facing(bone: Vec3, hinge: Vec3) -> Quat {
    let y = bone.normalize();
    let x = hinge.reject_from_normalized(y).normalize();
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GROUND: f32 = -0.5;

    /// The leg of the driver on his peg, as his clip holds it, on a bike that leans.
    fn on_the_peg(lean: f32) -> Leg {
        let lean = Quat::from_rotation_z(lean);
        let ground = Vec3::Y * GROUND;
        let [hip, knee, ankle, toes] = [
            Vec3::new(-0.094, 0.872, -0.444),
            Vec3::new(-0.284, 0.735, -0.735),
            Vec3::new(-0.211, 0.433, -0.532),
            Vec3::new(-0.264, 0.332, -0.591),
        ]
        .map(|at| ground + lean * at);
        let turn = |from: Vec3, to: Vec3| Quat::from_rotation_arc(Vec3::Y, (to - from).normalize());
        let seen = [
            Transform::from_translation(hip).with_rotation(turn(hip, knee)),
            Transform::from_translation(knee).with_rotation(turn(knee, ankle)),
            Transform::from_translation(ankle).with_rotation(turn(ankle, toes)),
            Transform::from_translation(toes),
        ];
        let hips = Transform::from_xyz(0.0, GROUND + 0.96, -0.45);
        let mut holder = hips;
        let bones = seen.map(|bone| {
            let inside = Transform::from_matrix(holder.to_matrix().inverse() * bone.to_matrix());
            holder = bone;
            inside
        });
        Leg::new(hips, bones)
    }

    /// The leg at this share of its step, on ground of this height.
    fn at(leg: Leg, share: f32, ground: f32) -> [Vec3; 4] {
        let turned = leg.stepped(&Step { share, ground: &|_| ground });
        let mut bones = leg.bones;
        bones[..3].copy_from_slice(&turned);
        Leg { bones, ..leg }.seen().map(|it| it.translation)
    }

    #[test]
    fn a_leg_on_its_peg_stays_as_the_clip_holds_it() {
        let leg = on_the_peg(0.0);
        for (now, clip) in at(leg, 0.0, GROUND).into_iter().zip(leg.seen()) {
            assert!(now.distance(clip.translation) < 1e-3, "{now} is not {}", clip.translation);
        }
    }

    #[test]
    fn the_front_of_the_foot_stands_on_the_ground_beside_the_bike() {
        for ground in [GROUND - 0.04, GROUND, GROUND + 0.1] {
            let [.., toes] = at(on_the_peg(0.08), 1.0, ground);
            assert!(
                (toes.y - ground - SOLE).abs() < 0.005,
                "{} m over the ground",
                toes.y - ground
            );
            assert!((toes.x + ASIDE).abs() < 0.02, "{} m aside", toes.x);
        }
    }

    #[test]
    fn the_knee_points_ahead_and_the_bones_keep_their_length() {
        let leg = on_the_peg(0.08);
        let clip = leg.seen().map(|it| it.translation);
        for step in 0..=10_u8 {
            let [hip, knee, ankle, _] = at(leg, f32::from(step) / 10.0, GROUND);
            assert!((hip.distance(knee) - clip[0].distance(clip[1])).abs() < 1e-3);
            assert!((knee.distance(ankle) - clip[1].distance(clip[2])).abs() < 1e-3);
            assert!(knee.z < hip.midpoint(ankle).z, "the knee bends backwards at step {step}");
        }
    }

    #[test]
    fn the_foot_goes_down_without_a_jump() {
        let leg = on_the_peg(0.08);
        let mut before = at(leg, 0.0, GROUND);
        for step in 1..=50_u8 {
            let now = at(leg, f32::from(step) / 50.0, GROUND);
            for (from, to) in before.into_iter().zip(now) {
                assert!(from.distance(to) < 0.03, "{} m at step {step}", from.distance(to));
            }
            before = now;
        }
    }
}
