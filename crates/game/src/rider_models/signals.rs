//! How the models of the other riders show what they are about to do: with their arms and their head.

use benskin_sim::traffic::{Side, Signals};
use bevy::prelude::*;

use crate::{
    riders::OtherRider,
    riders_view::{LOOKS_ASIDE, arm_up},
    walking::{Model, Shown},
};

/// How fast an arm rises and a head turns, per second.
const SIGNALS: f32 = 10.0;
/// How far an arm that is up leans to its side.
const UP_LEANS: f32 = 0.2;

/// The bones of one hand that close around the handlebar.
const FINGERS: [&str; 4] = ["Fingers1", "Fingers2", "Fingers3", "Thumb"];

/// The bones that show a signal, and how far each one is on its way.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Limbs {
    /// The upper and the lower arm, left then right.
    arms: [[Entity; 2]; 2],
    /// The bones of the fingers of each hand, and their turn when the hand is open.
    fingers: [[Option<(Entity, Quat)>; FINGERS.len()]; 2],
    head: Entity,
    shows: Shows,
}

/// How far the signals of a rider are on their way: from 0, on the handlebar, to 1.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Shows {
    /// Left, then right.
    out: [f32; 2],
    up: [f32; 2],
    /// How far the head is turned to the left, in radians.
    head: f32,
}

impl Shows {
    fn of(signals: Signals) -> Self {
        let on = |shown: Option<Side>| {
            [Side::Left, Side::Right].map(|side| if shown == Some(side) { 1.0 } else { 0.0 })
        };
        let head = match signals.head {
            None => 0.0,
            Some(Side::Left) => LOOKS_ASIDE,
            Some(Side::Right) => -LOOKS_ASIDE,
        };
        Self { out: on(signals.arm_out), up: on(arm_up(signals)), head }
    }

    /// A little nearer to `goal`.
    fn towards(self, goal: Self, blend: f32) -> Self {
        let near = |from: f32, to: f32| from + (to - from) * blend;
        let both = |from: [f32; 2], to: [f32; 2]| [near(from[0], to[0]), near(from[1], to[1])];
        Self {
            out: both(self.out, goal.out),
            up: both(self.up, goal.up),
            head: near(self.head, goal.head),
        }
    }
}

/// Where an arm points in the space of the model, which looks towards `z`, so its left is at `x`.
/// The number is how much of the way there it is.
fn arm_points(shows: Shows, arm: usize) -> (Vec3, f32) {
    let aside = if arm == 0 { Vec3::X } else { Vec3::NEG_X };
    let (out, up) = (shows.out[arm], shows.up[arm]);
    let way = aside * out + (Vec3::Y + aside * UP_LEANS).normalize() * up;
    (way.normalize_or(aside), (out + up).min(1.0))
}

pub(super) fn find_the_limbs(
    mut commands: Commands,
    shown: Query<(Entity, &Model), Added<Shown>>,
    children: Query<&Children>,
    names: Query<&Name>,
    places: Query<&Transform>,
) {
    for (model, kind) in &shown {
        if !matches!(kind, Model::Rider(_)) {
            continue;
        }
        let bone = |name: &str| {
            let name = format!("mixamorig:{name}");
            children
                .iter_descendants(model)
                .find(|&part| names.get(part).is_ok_and(|it| it.as_str() == name))
        };
        // No clip moved them yet: they are straight.
        let fingers = ["Left", "Right"].map(|side| {
            FINGERS.map(|finger| {
                let bone = bone(&format!("{side}{finger}"))?;
                Some((bone, places.get(bone).ok()?.rotation))
            })
        });
        let arm =
            |side: &str| Some([bone(&format!("{side}Arm"))?, bone(&format!("{side}ForeArm"))?]);
        let (Some(left), Some(right), Some(head)) = (arm("Left"), arm("Right"), bone("Head"))
        else {
            error!("{} has no arms or no head: this rider shows no signal", kind.name());
            continue;
        };
        commands.entity(model).insert(Limbs {
            arms: [left, right],
            fingers,
            head,
            shows: Shows::default(),
        });
    }
}

/// Takes the arms off the handlebar and turns the head, after the clip put them there.
pub(super) fn signal(
    time: Res<Time>,
    riders: Query<&OtherRider>,
    mut models: Query<(Entity, &ChildOf, &InheritedVisibility, &mut Limbs)>,
    parents: Query<&ChildOf>,
    mut bones: Query<&mut Transform>,
) {
    let blend = 1.0 - (-SIGNALS * time.delta_secs()).exp();
    for (model, rider, visible, mut limbs) in &mut models {
        let Ok(rider) = riders.get(rider.parent()) else { continue };
        limbs.shows = limbs.shows.towards(Shows::of(rider.signals()), blend);
        if !visible.get() {
            continue;
        }
        let shows = limbs.shows;
        let mut turn = |bone: Entity, turned: &dyn Fn(Quat) -> Quat| {
            // The turn of what holds this bone, seen from the model.
            let holder = parents
                .iter_ancestors(bone)
                .take_while(|&part| part != model)
                .filter_map(|part| bones.get(part).ok())
                .fold(Quat::IDENTITY, |turn, part| part.rotation * turn);
            if let Ok(mut bone) = bones.get_mut(bone) {
                bone.rotation = holder.inverse() * turned(holder * bone.rotation);
            }
        };
        for (at, arm) in limbs.arms.iter().enumerate() {
            let (way, how_much) = arm_points(shows, at);
            if how_much < 0.01 {
                continue;
            }
            for &bone in arm {
                // Each bone lies along its own `y`.
                turn(bone, &|now| {
                    let there = Quat::from_rotation_arc(now * Vec3::Y, way);
                    Quat::IDENTITY.slerp(there, how_much) * now
                });
            }
        }
        if shows.head.abs() > 0.01 {
            turn(limbs.head, &|now| Quat::from_rotation_y(shows.head) * now);
        }
        for (at, fingers) in limbs.fingers.iter().enumerate() {
            let (_, how_much) = arm_points(shows, at);
            for &(bone, open) in fingers.iter().flatten().filter(|_| how_much >= 0.01) {
                if let Ok(mut bone) = bones.get_mut(bone) {
                    bone.rotation = bone.rotation.slerp(open, how_much);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arm_out_points_to_its_side_and_an_arm_up_points_up() {
        let signals = Signals { arm_out: Some(Side::Left), arm_up: true, head: None, light: false };
        let shows = Shows::of(signals);
        assert_eq!(arm_points(shows, 0), (Vec3::X, 1.0));
        let (right, _) = arm_points(shows, 1);
        assert!(right.y > 0.9 && right.x < 0.0, "{right}");
    }

    #[test]
    fn without_a_signal_both_hands_stay_on_the_handlebar() {
        let shows = Shows::of(Signals::default());
        assert_eq!([0, 1].map(|arm| arm_points(shows, arm).1), [0.0, 0.0]);
    }
}
