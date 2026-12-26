//! The bones of someone, seen from the bike: it looks towards `-z`, and its middle is at zero.

use bevy::prelude::*;

use crate::limb;

/// Share of its length that a limb never passes, so its knee or elbow never snaps.
const LONGEST: f32 = 0.995;

#[derive(Debug, Clone)]
struct Bone<'a> {
    name: &'a str,
    entity: Entity,
    /// The bone that holds it. It comes before this one.
    holder: Option<usize>,
    /// Its place inside what holds it.
    place: Transform,
}

/// The upper bone of a limb, the lower one, and the foot or hand.
pub(super) type Limb = [&'static str; 3];

/// The turns of the bones of a limb, each inside what holds it.
pub(super) type Bent = [Quat; 3];

/// Everything that hangs on the hips.
#[derive(Debug, Clone)]
pub(super) struct Body<'a> {
    /// What holds the hips, seen from the bike.
    holder: Transform,
    bones: Vec<Bone<'a>>,
}

impl<'a> Body<'a> {
    /// Finds the bones below `top`. `holder` tells where `top` is, seen from the bike.
    pub(super) fn find(
        top: Entity,
        holder: Transform,
        names: &'a Query<&Name>,
        children: &Query<&Children>,
        parents: &Query<&ChildOf>,
        places: &Query<&mut Transform>,
    ) -> Option<Self> {
        let name = |part: Entity| names.get(part).ok()?.strip_prefix("mixamorig:");
        let hips = children.iter_descendants(top).find(|&part| name(part) == Some("Hips"))?;
        let above: Vec<_> = parents.iter_ancestors(hips).take_while(|&part| part != top).collect();
        let holder = above
            .iter()
            .rev()
            .filter_map(|&part| places.get(part).ok())
            .fold(holder, |holder, place| holder * *place);
        let mut bones: Vec<Bone> = Vec::new();
        for entity in std::iter::once(hips).chain(children.iter_descendants(hips)) {
            let (Some(name), Ok(place)) = (name(entity), places.get(entity)) else { continue };
            let above = parents.get(entity).ok().map(ChildOf::parent);
            let holder = bones.iter().position(|it| Some(it.entity) == above);
            // Something held in a hand is no bone.
            if holder.is_some() || entity == hips {
                bones.push(Bone { name, entity, holder, place: *place });
            }
        }
        Some(Self { holder, bones })
    }

    /// Bones at these places, all turned to the front of the bike.
    #[cfg(test)]
    pub(super) fn of(bones: &[(&'a str, Option<usize>, Vec3)]) -> Self {
        let front = Quat::from_rotation_y(std::f32::consts::PI);
        let bones = bones.iter().map(|&(name, holder, at)| {
            let place = holder.map_or(Transform::from_translation(at).with_rotation(front), |it| {
                Transform::from_translation(front.inverse() * (at - bones[it].2))
            });
            Bone { name, entity: Entity::PLACEHOLDER, holder, place }
        });
        Self { holder: Transform::IDENTITY, bones: bones.collect() }
    }

    fn number(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|it| it.name == name)
    }

    fn seen_at(&self, bone: usize) -> Transform {
        let bone = &self.bones[bone];
        self.held_by(bone.holder) * bone.place
    }

    fn held_by(&self, holder: Option<usize>) -> Transform {
        holder.map_or(self.holder, |holder| self.seen_at(holder))
    }

    /// Where a bone is, seen from the bike.
    pub(super) fn seen(&self, name: &str) -> Option<Transform> {
        self.number(name).map(|bone| self.seen_at(bone))
    }

    /// Where a knee or an elbow points: square to the way from one end of the limb to the other.
    pub(super) fn points(&self, limb: Limb) -> Option<Vec3> {
        let [Some(hip), Some(knee), Some(ankle)] = limb.map(|bone| self.seen(bone)) else {
            return None;
        };
        let [hip, knee, ankle] = [hip, knee, ankle].map(|it| it.translation);
        (knee - hip).reject_from(ankle - hip).try_normalize()
    }

    /// Puts a bone there, seen from the bike. What hangs on it follows.
    pub(super) fn put(&mut self, name: &str, seen: Transform) {
        let Some(bone) = self.number(name) else { return };
        let holder = self.held_by(self.bones[bone].holder);
        let place = &mut self.bones[bone].place;
        place.translation = holder.compute_affine().inverse().transform_point3(seen.translation);
        place.rotation = (holder.rotation.inverse() * seen.rotation).normalize();
    }

    /// Turns every bone but the hips towards how `other` holds it, by the share for its name.
    pub(super) fn turn_towards(&mut self, other: &Body<'_>, share: impl Fn(&str) -> f32) {
        for bone in self.bones.iter_mut().filter(|it| it.holder.is_some()) {
            if let Some(there) = other.number(bone.name) {
                let turned = other.bones[there].place.rotation;
                bone.place.rotation = bone.place.rotation.slerp(turned, share(bone.name));
            }
        }
    }

    /// Bends a limb so that its end is at `goal`, or as near as it reaches. Its knee or elbow points to
    /// `points`.
    pub(super) fn reach(&mut self, limb: Limb, goal: Transform, points: Vec3) {
        let [Some(upper), Some(lower), Some(end)] = limb.map(|bone| self.number(bone)) else {
            return;
        };
        let [hip, knee, ankle] = [upper, lower, end].map(|bone| self.seen_at(bone));
        let ends = [hip, knee, ankle].map(|it| it.translation);
        let longest = (ends[0].distance(ends[1]) + ends[1].distance(ends[2])) * LONGEST;
        let way = (goal.translation - ends[0]).clamp_length(0.3 * longest, longest);
        let Some(bent) = self.points(limb) else { return };
        let Some(points) = points.reject_from(way).try_normalize() else { return };
        let turns = limb::bend(ends, bent, [ends[0], ends[0] + way], points);
        let upper_turn = turns[0] * hip.rotation;
        let lower_turn = turns[1] * knee.rotation;
        let holder = self.held_by(self.bones[upper].holder).rotation;
        let mut turn = |bone: usize, rotation: Quat| {
            self.bones[bone].place.rotation = rotation.normalize();
        };
        turn(upper, holder.inverse() * upper_turn);
        turn(lower, upper_turn.inverse() * lower_turn);
        turn(end, lower_turn.inverse() * goal.rotation);
    }

    /// How a limb is bent now: the turn of each of its bones inside what holds it.
    pub(super) fn bent(&self, limb: Limb) -> Option<Bent> {
        let [Some(upper), Some(lower), Some(end)] = limb.map(|bone| self.number(bone)) else {
            return None;
        };
        Some([upper, lower, end].map(|bone| self.bones[bone].place.rotation))
    }

    /// Bends a limb like this.
    pub(super) fn bend(&mut self, limb: Limb, bent: Bent) {
        for (bone, turn) in limb.into_iter().zip(bent) {
            if let Some(bone) = self.number(bone) {
                self.bones[bone].place.rotation = turn.normalize();
            }
        }
    }

    /// Every bone, and its place inside what holds it.
    pub(super) fn places(&self) -> impl Iterator<Item = (Entity, Transform)> {
        self.bones.iter().map(|it| (it.entity, it.place))
    }
}
