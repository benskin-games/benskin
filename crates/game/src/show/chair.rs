//! Someone who sits as on a chair, in a tricycle. No file has a clip for this: the legs and the arms bend
//! after the clip of a bike.

use bevy::prelude::*;

use crate::bones::{towards, turn};

/// Share of its length that an arm or a leg never passes, so no knee and no elbow snaps.
const LONGEST: f32 = 0.995;

/// A seat, seen from the middle of the vehicle, which looks towards `z`. Lengths are in metres.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Chair {
    /// The middle of their hips.
    pub(crate) hips: Vec3,
    /// Their left ankle, from their hips. The right one is the mirror picture.
    pub(crate) foot: Vec3,
    /// The same for their hands, or `None` when these stay where the clip has them.
    pub(crate) hand: Option<Vec3>,
}

/// The bones of someone on such a seat: the hips, then the limbs of the left and of the right side.
#[derive(Component, Debug)]
pub(crate) struct Bones {
    pub(crate) hips: Entity,
    legs: [[Entity; 3]; 2],
    arms: [[Entity; 3]; 2],
}

impl Bones {
    /// The bones of this model, if it has all of them.
    pub(crate) fn of(
        model: Entity,
        children: &Query<&Children>,
        names: &Query<&Name>,
    ) -> Option<Self> {
        let find = |bone: &str| {
            children.iter_descendants(model).find(|&part| {
                let name = names.get(part).ok().and_then(|it| it.strip_prefix("mixamorig:"));
                name == Some(bone)
            })
        };
        let limb = |side: &str, parts: [&str; 3]| -> Option<[Entity; 3]> {
            let [upper, lower, end] = parts.map(|part| find(&format!("{side}{part}")));
            Some([upper?, lower?, end?])
        };
        let both = |parts| Some([limb("Left", parts)?, limb("Right", parts)?]);
        let legs = both(["UpLeg", "Leg", "Foot"])?;
        let arms = both(["Arm", "ForeArm", "Hand"])?;
        Some(Self { hips: find("Hips")?, legs, arms })
    }
}

/// Bends the legs of a model, and its arms, as this chair says. Its hips stay where they are.
pub(crate) fn bend_the_limbs(
    (model, bones): (Entity, &Bones),
    chair: &Chair,
    parents: &Query<&ChildOf>,
    places: &mut Query<&mut Transform>,
) {
    let hips = seen((model, bones.hips), parents, places);
    for (mirror, (leg, arm)) in [1.0, -1.0].into_iter().zip(bones.legs.iter().zip(&bones.arms)) {
        let aside = Vec3::new(mirror, 1.0, 1.0);
        let limbs = [
            (leg, Some(chair.foot), Vec3::new(0.15, 1.0, 0.6)),
            (arm, chair.hand, Vec3::new(0.7, -1.0, -0.4)),
        ];
        for (limb, end, points) in limbs {
            let Some(end) = end else { continue };
            let start = seen((model, limb[0]), parents, places);
            let length = |it: usize| places.get(limb[it]).map_or(0.0, |it| it.translation.length());
            let ways = ways([length(1), length(2)], hips + end * aside - start, points * aside);
            for (&bone, way) in limb.iter().zip(ways) {
                turn((model, bone), parents, places, |now| towards(now, way, 1.0));
            }
        }
        // The clip leaves the toes on the pedal of a bike.
        let ahead = Vec3::new(0.12, -0.5, 0.85).normalize() * aside;
        turn((model, leg[2]), parents, places, |now| towards(now, ahead, 1.0));
    }
}

/// Where a bone starts, seen from its model.
pub(crate) fn seen(
    (model, bone): (Entity, Entity),
    parents: &Query<&ChildOf>,
    places: &Query<&mut Transform>,
) -> Vec3 {
    std::iter::once(bone)
        .chain(parents.iter_ancestors(bone))
        .take_while(|&part| part != model)
        .filter_map(|part| places.get(part).ok())
        .fold(Vec3::ZERO, |at, part| part.transform_point(at))
}

/// Which way the two bones of a limb lie, so that it ends at `reach` from its start, or as near as it
/// can. Its joint points to `points`.
fn ways([upper, lower]: [f32; 2], reach: Vec3, points: Vec3) -> [Vec3; 2] {
    let reach = reach.clamp_length_max((upper + lower) * LONGEST);
    let far = reach.length();
    let along = (far * far + upper * upper - lower * lower) / (2.0 * far);
    let out = (upper * upper - along * along).max(0.0).sqrt();
    let aside = points.reject_from(reach).normalize_or_zero();
    let joint = reach / far * along + aside * out;
    [joint, reach - joint].map(|way| way.normalize_or(Vec3::Z))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_limb_ends_where_it_should_and_its_joint_points_the_right_way() {
        let (lengths, reach) = ([0.42, 0.4], Vec3::new(0.05, -0.3, 0.4));
        let [upper, lower] = ways(lengths, reach, Vec3::Y);
        let knee = upper * lengths[0];
        assert!((knee + lower * lengths[1]).distance(reach) < 1e-3);
        assert!(knee.y > reach.y / 2.0, "{knee}");
    }

    #[test]
    fn a_limb_that_is_too_short_points_to_its_end() {
        let ways = ways([0.3, 0.3], Vec3::Z * 2.0, Vec3::NEG_Y);
        assert!(ways.iter().all(|way| way.z > 0.99), "{ways:?}");
    }
}
