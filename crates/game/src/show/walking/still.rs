//! Leaves out of the movements what never moves.
//!
//! The files move, turn and stretch every bone in every clip. But no bone ever stretches, and nearly
//! all only turn. The engine would work out all three for every bone of every person in each frame.

use std::any::TypeId;

use bevy::{
    animation::{AnimationTargetId, VariableCurve, animation_curves::EvaluatorId},
    platform::collections::HashMap,
    prelude::*,
};

/// A bone that moves less than this stands still, in metres. For its size, this is a share.
const STILL: f32 = 0.0001;
/// Each clip is looked at this many times.
const LOOKS: u16 = 24;

/// A bone, and which part of its [`Transform`].
type Part = (AnimationTargetId, usize);

/// Which part of the [`Transform`] this curve sets.
fn part(curve: &VariableCurve) -> Option<usize> {
    match curve.0.evaluator_id() {
        EvaluatorId::ComponentField(field) if field.0 == TypeId::of::<Transform>() => Some(field.1),
        _ => None,
    }
}

/// Where this curve moves the bone, or how large it makes it. Nothing for one that turns it.
fn places(curve: &VariableCurve) -> impl Iterator<Item = Vec3> {
    let domain = curve.0.domain();
    let (start, long) =
        if domain.is_bounded() { (domain.start(), domain.length()) } else { (0.0, 0.0) };
    (0..=LOOKS).filter_map(move |look| {
        let at = start + long * f32::from(look) / f32::from(LOOKS);
        curve.0.sample_clamped(at).downcast::<Vec3>().ok().map(|it| *it)
    })
}

/// Leaves out the curves that keep a bone at the same place, or at the same size, in every clip of a
/// model. The bone stays there without them, because its file starts it there. The curves that turn a
/// bone all stay: others turn it further in each frame. Whoever moves such a bone must put it back
/// themselves, as `foot_down` does with the hip.
pub(crate) fn leave_out<'a>(
    clips: &mut Assets<AnimationClip>,
    of_a_model: impl Iterator<Item = &'a Handle<AnimationClip>> + Clone,
) {
    // `None` once it moves.
    let mut kept: HashMap<Part, Option<Vec3>> = HashMap::default();
    for clip in of_a_model.clone().filter_map(|clip| clips.get(clip)) {
        for (&bone, curves) in clip.curves() {
            for curve in curves {
                let Some(part) = part(curve) else { continue };
                for place in places(curve) {
                    let known = kept.entry((bone, part)).or_insert(Some(place));
                    *known = known.filter(|it| it.distance(place) < STILL);
                }
            }
        }
    }
    let is_still = |part| kept.get(&part).is_some_and(Option::is_some);
    for clip in of_a_model {
        let Some(mut clip) = clips.get_mut(clip) else { continue };
        for (&bone, curves) in clip.curves_mut() {
            curves.retain(|curve| !part(curve).is_some_and(|part| is_still((bone, part))));
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::{
        animation::{animated_field, animation_curves::AnimatableCurve},
        prelude::{ConstantCurve, Interval},
    };

    use super::*;

    fn hand() -> AnimationTargetId {
        AnimationTargetId::from_name(&Name::new("hand"))
    }

    /// A clip that moves the hand up this far, turns it and keeps its size.
    fn clip(up: f32) -> AnimationClip {
        let mut clip = AnimationClip::default();
        let long = Interval::new(0.0, 1.0).unwrap();
        let place = EasingCurve::new(Vec3::ZERO, Vec3::Y * up, EaseFunction::Linear);
        let place = place.reparametrize_linear(long).unwrap();
        let turn = ConstantCurve::new(long, Quat::from_rotation_x(1.0));
        let size = ConstantCurve::new(Interval::EVERYWHERE, Vec3::ONE);
        clip.add_curve_to_target(
            hand(),
            AnimatableCurve::new(animated_field!(Transform::translation), place),
        );
        clip.add_curve_to_target(
            hand(),
            AnimatableCurve::new(animated_field!(Transform::rotation), turn),
        );
        clip.add_curve_to_target(
            hand(),
            AnimatableCurve::new(animated_field!(Transform::scale), size),
        );
        clip
    }

    /// How many curves each clip of a model keeps.
    fn kept(of_a_model: &[AnimationClip]) -> Vec<usize> {
        let mut clips = Assets::<AnimationClip>::default();
        let handles: Vec<_> = of_a_model.iter().map(|clip| clips.add(clip.clone())).collect();
        leave_out(&mut clips, handles.iter());
        let curves = |clip| clips.get(clip).unwrap().curves_for_target(hand()).unwrap().len();
        handles.iter().map(curves).collect()
    }

    #[test]
    fn only_the_turn_stays_of_a_bone_that_never_moves() {
        assert_eq!(kept(&[clip(0.0), clip(0.0)]), [1, 1]);
    }

    #[test]
    fn a_bone_that_moves_in_one_clip_keeps_its_place_in_the_others() {
        assert_eq!(kept(&[clip(0.0), clip(0.05)]), [2, 2]);
    }
}
