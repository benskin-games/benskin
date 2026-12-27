//! The driver stands on the footrests: his hips leave the seat, his chest comes over the handlebar, and
//! his feet and his hands stay where they are.
//!
//! No clip shows this. The bones move after the clip, so he also steers while he stands.

use bevy::{app::AnimationSystems, prelude::*, transform::TransformSystems};

use crate::{
    bike_motion::move_the_people,
    driver_view::{Astride, ride},
    flight::Stance,
    foot_down::put_down,
    limb,
};

/// Where his hips go, seen from him: up and back, in metres. He looks towards `+z`.
const HIPS_GO: Vec3 = Vec3::new(0.0, 0.21, -0.05);
/// How far his chest comes down over the handlebar, in radians. His arms reach no further.
const LEANS: f32 = 0.62;
/// How far his eyes come up and forward, seen from the bike, in metres.
pub(crate) const EYES_GO: Vec3 = Vec3::new(0.0, 0.14, -0.16);
/// Share of its length that an arm or a leg never passes, so no knee and no elbow snaps.
const LONGEST: f32 = 0.995;
/// His legs and his arms, each from the bone that moves first.
const LIMBS: [[&str; 3]; 4] = [
    ["LeftUpLeg", "LeftLeg", "LeftFoot"],
    ["RightUpLeg", "RightLeg", "RightFoot"],
    ["LeftArm", "LeftForeArm", "LeftHand"],
    ["RightArm", "RightForeArm", "RightHand"],
];

/// The bones of a driver who can stand up.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Rises {
    hips: Entity,
    head: Entity,
    limbs: [[Entity; 3]; 4],
}

/// Shows the driver who stands. It needs `DriverViewPlugin`.
pub struct StandUpViewPlugin;

impl Plugin for StandUpViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, find_the_bones.after(ride)).add_systems(
            PostUpdate,
            stand_up
                .after(AnimationSystems)
                .after(move_the_people)
                .after(put_down)
                .before(TransformSystems::Propagate),
        );
    }
}

/// How far he is up, from 0 to 1, without a jerk at either end.
pub(crate) fn smooth(stance: Stance) -> f32 {
    EasingCurve::new(0.0, 1.0, EaseFunction::SmoothStep).sample_clamped(stance.0)
}

fn find_the_bones(
    mut commands: Commands,
    drivers: Query<Entity, Added<Astride>>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for driver in &drivers {
        let find = |bone: &str| {
            children.iter_descendants(driver).find(|&part| {
                let name = names.get(part).ok().and_then(|it| it.strip_prefix("mixamorig:"));
                name == Some(bone)
            })
        };
        let limbs = LIMBS.map(|limb| limb.map(find));
        let (Some(hips), Some(head)) = (find("Hips"), find("Head")) else { continue };
        let [
            [Some(a), Some(b), Some(c)],
            [Some(d), Some(e), Some(f)],
            [Some(g), Some(h), Some(i)],
            [Some(j), Some(k), Some(l)],
        ] = limbs
        else {
            error!("the driver has not all of his bones: he stays on the seat");
            continue;
        };
        let limbs = [[a, b, c], [d, e, f], [g, h, i], [j, k, l]];
        commands.entity(driver).insert(Rises { hips, head, limbs });
    }
}

pub(crate) fn stand_up(
    stance: Option<Res<Stance>>,
    drivers: Query<(Entity, &InheritedVisibility, &Rises)>,
    parents: Query<&ChildOf>,
    mut bones: Query<&mut Transform>,
) {
    let share = stance.map_or(0.0, |stance| smooth(*stance));
    if share <= 0.0 {
        return;
    }
    for (driver, visible, rises) in &drivers {
        if !visible.get() {
            continue;
        }
        // What holds a bone, seen from the driver.
        let holder = |bone: Entity, bones: &Query<&mut Transform>| {
            parents
                .iter_ancestors(bone)
                .take_while(|&part| part != driver)
                .filter_map(|part| bones.get(part).ok())
                .fold(Transform::IDENTITY, |below, part| *part * below)
        };
        let seen = |bone: Entity, bones: &Query<&mut Transform>| {
            holder(bone, bones) * bones.get(bone).copied().unwrap_or_default()
        };
        let clip = rises.limbs.map(|limb| limb.map(|bone| seen(bone, &bones)));
        let looks = seen(rises.head, &bones).rotation;
        let carried = holder(rises.hips, &bones);
        if let Ok(mut hips) = bones.get_mut(rises.hips) {
            *hips = inside(&carried, risen(carried * *hips, share));
        }
        for (limb, clip) in rises.limbs.into_iter().zip(clip) {
            let holder = holder(limb[0], &bones);
            let Ok(root) = bones.get(limb[0]).copied() else { continue };
            for (bone, turn) in limb.into_iter().zip(held(&holder, root.translation, &clip)) {
                if let Ok(mut bone) = bones.get_mut(bone) {
                    bone.rotation = turn;
                }
            }
        }
        // He looks where he looked.
        let neck = holder(rises.head, &bones).rotation;
        if let Ok(mut head) = bones.get_mut(rises.head) {
            head.rotation = (neck.inverse() * looks).normalize();
        }
    }
}

/// Where the hips are on their way up. The trunk turns with them.
fn risen(seated: Transform, share: f32) -> Transform {
    let leans = Quat::from_rotation_x(LEANS * share);
    Transform {
        translation: seated.translation + HIPS_GO * share,
        rotation: leans * seated.rotation,
        ..seated
    }
}

fn inside(holder: &Transform, seen: Transform) -> Transform {
    let back = holder.compute_affine().inverse();
    Transform {
        translation: back.transform_point3(seen.translation),
        rotation: (holder.rotation.inverse() * seen.rotation).normalize(),
        ..seen
    }
}

/// The turn of each bone of a limb, inside what holds it, so that its end stays where the `clip` has it.
/// The limb now starts at `root` inside its `holder`.
fn held(holder: &Transform, root: Vec3, clip: &[Transform; 3]) -> [Quat; 3] {
    let [start, joint, end] = clip.map(|it| it.translation);
    let from = holder.transform_point(root);
    let longest = (start.distance(joint) + joint.distance(end)) * LONGEST;
    let reach = (end - from).clamp_length_max(longest);
    let bent = (joint - start).reject_from(end - start).normalize_or(Vec3::Z);
    let points = bent.reject_from(reach).normalize_or(Vec3::Z);
    let [upper, lower] = limb::bend([start, joint, end], bent, [from, from + reach], points);
    let [upper, lower] = [upper * clip[0].rotation, lower * clip[1].rotation];
    let turns = [
        holder.rotation.inverse() * upper,
        upper.inverse() * lower,
        lower.inverse() * clip[2].rotation,
    ];
    turns.map(Quat::normalize)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// His hips, then his left leg and his left arm as the clip holds them.
    const HIPS: Vec3 = Vec3::new(0.0, 0.963, -0.043);
    const LEG: [Vec3; 3] = [
        Vec3::new(0.094, 0.872, -0.036),
        Vec3::new(0.284, 0.735, 0.255),
        Vec3::new(0.211, 0.433, 0.052),
    ];
    const ARM: [Vec3; 3] = [
        Vec3::new(0.203, 1.358, 0.007),
        Vec3::new(0.295, 1.206, 0.113),
        Vec3::new(0.280, 1.121, 0.339),
    ];

    /// Where the start, the joint and the end of a limb are while he is this far up.
    fn at(points: [Vec3; 3], share: f32) -> [Vec3; 3] {
        let hips = Transform::from_translation(HIPS);
        let clip = points.map(Transform::from_translation);
        let holder = risen(hips, share);
        let turns = held(&holder, points[0] - HIPS, &clip);
        let start = holder.transform_point(points[0] - HIPS);
        let upper = holder.rotation * turns[0];
        let joint = start + upper * (points[1] - points[0]);
        [start, joint, joint + upper * turns[1] * (points[2] - points[1])]
    }

    #[test]
    fn his_feet_and_his_hands_stay_where_they_are() {
        for step in 0..=10_u8 {
            for limb in [LEG, ARM] {
                let [.., end] = at(limb, f32::from(step) / 10.0);
                assert!(end.distance(limb[2]) < 0.005, "{end} at step {step}");
            }
        }
    }

    #[test]
    fn he_leaves_the_seat_and_his_knees_stay_a_little_bent() {
        let [hip, knee, ankle] = at(LEG, 1.0);
        assert!(hip.y > LEG[0].y + 0.15, "{hip}");
        let straight = hip.distance(ankle) / (hip.distance(knee) + knee.distance(ankle));
        assert!((0.8..0.98).contains(&straight), "{straight}");
        assert!(knee.z > hip.midpoint(ankle).z, "the knee bends backwards");
        let chest = at(ARM, 1.0)[0];
        assert!(chest.z > ARM[0].z + 0.1, "his chest is not over the handlebar: {chest}");
    }

    #[test]
    fn he_sits_as_the_clip_holds_him() {
        for limb in [LEG, ARM] {
            for (now, clip) in at(limb, 0.0).into_iter().zip(limb) {
                assert!(now.distance(clip) < 1e-3, "{now} is not {clip}");
            }
        }
    }
}
