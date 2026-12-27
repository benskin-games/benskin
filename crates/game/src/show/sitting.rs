//! Lets people of the town sit on a chair. Their files have no clip for it, so this bends their legs
//! and lays their hands on their knees, whoever they are and however long their legs are.

use benskin_sim::townsfolk::Does;
use bevy::prelude::*;

use crate::{
    bones::{towards, turn},
    client,
    floored::Floored,
    townsfolk::Townsperson,
    walking::Shown,
};

/// How fast they sit down and get up, per second.
const BENDS: f32 = 7.0;
/// Each bone that bends, and where it points for someone who looks towards `z`. This is the left side.
/// The right one is its mirror picture. A bone comes after the one that holds it.
const BENT: [(&str, Vec3); 5] = [
    ("UpLeg", Vec3::new(0.16, -0.06, 1.0)),
    ("Leg", Vec3::new(0.02, -1.0, -0.06)),
    ("Foot", Vec3::new(0.12, -0.5, 0.85)),
    ("Arm", Vec3::new(0.22, -0.95, 0.2)),
    ("ForeArm", Vec3::new(-0.12, -0.42, 0.9)),
];
/// Their back is this far behind the middle of the chair, in metres.
const BACK: f32 = 0.05;

/// The bones of someone who can sit.
#[derive(Component, Debug)]
pub(crate) struct Sits {
    bones: Vec<(Entity, Vec3)>,
    /// How long the upper part of a leg is, in metres. Whoever sits is lower by this much.
    thigh: f32,
    /// How far they are down, from 0 to 1.
    down: f32,
}

/// Finds the bones of those who sit. The others never need them.
pub(crate) fn find_the_legs(
    mut commands: Commands,
    shown: Query<(Entity, &ChildOf), Added<Shown>>,
    people: Query<&Townsperson>,
    children: Query<&Children>,
    bones: Query<(&Name, &Transform)>,
) {
    for (model, body) in &shown {
        if people.get(body.parent()).is_ok_and(|it| it.does != Does::Sits) {
            continue;
        }
        if !people.contains(body.parent()) {
            continue;
        }
        let find = |wanted: &str| {
            children
                .iter_descendants(model)
                .find(|&part| bones.get(part).is_ok_and(|it| it.0.as_str() == wanted))
        };
        let side = |name: &'static str, x: f32| {
            let mirror = Vec3::new(x, 1.0, 1.0);
            BENT.iter().filter_map(move |(bone, way)| {
                let found = find(&format!("mixamorig:{name}{bone}"))?;
                Some((found, (*way * mirror).normalize()))
            })
        };
        let both: Vec<_> = side("Left", 1.0).chain(side("Right", -1.0)).collect();
        let knee = find("mixamorig:LeftLeg").and_then(|it| bones.get(it).ok());
        if let Some((_, knee)) = knee.filter(|_| both.len() == 2 * BENT.len()) {
            let thigh = knee.translation.length();
            commands.entity(model).try_insert(Sits { bones: both, thigh, down: 1.0 });
        }
    }
}

/// Runs after the clips have moved the bones, and before a fall moves them.
pub(crate) fn sit(
    time: Res<Time>,
    people: Query<(&Townsperson, Has<Floored>)>,
    mut sitting: Query<(Entity, &ChildOf, &InheritedVisibility, &Shown, &mut Sits)>,
    parents: Query<&ChildOf>,
    mut places: Query<&mut Transform>,
) {
    let share = 1.0 - (-BENDS * time.delta_secs()).exp();
    for (model, body, visible, shown, mut sits) in &mut sitting {
        let Ok((person, is_down)) = people.get(body.parent()) else { continue };
        let wanted = if person.does == Does::Sits { 1.0 } else { 0.0 };
        if wanted == 0.0 && sits.down == 0.0 {
            continue;
        }
        // Whoever falls off the chair has no pose any more, only the fall.
        sits.down = if is_down { 0.0 } else { sits.down + (wanted - sits.down) * share };
        if wanted == 0.0 && sits.down < 0.01 {
            sits.down = 0.0;
        }
        if let Ok(mut place) = places.get_mut(model) {
            let back = Vec3::new(-person.towards.x, 0.0, -person.towards.y) * BACK;
            let foot = Vec3::NEG_Y * (client::SIZE.y / 2.0 + sits.thigh);
            let stands = Vec3::NEG_Y * client::SIZE.y / 2.0;
            place.translation = stands.lerp(foot + back, sits.down);
        }
        if !visible.get() || shown.rests {
            continue;
        }
        for &(bone, way) in &sits.bones {
            turn((model, bone), &parents, &mut places, |now| towards(now, way, sits.down));
        }
    }
}
