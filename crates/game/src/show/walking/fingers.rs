//! The fingers of whoever is far away keep still. They are half of all bones of a person, and from there each
//! one is thinner than a pixel.

use bevy::{animation::AnimatedBy, prelude::*};

use super::Shown;
use crate::mirror::Eye;

/// Nearer than this, the fingers move, in metres.
const NEAR: f32 = 30.0;
/// They only keep still from this much farther, so that they do not start and stop.
const STAYS_FOR: f32 = 4.0;
/// How the names of the bones below a wrist start. The hands themselves have nothing more in their name.
const HANDS: [&str; 2] = ["mixamorig:LeftHand", "mixamorig:RightHand"];

/// The fingers of a model that keep still, and who moves them otherwise.
#[derive(Component)]
pub(super) struct KeepStill(Vec<(Entity, AnimatedBy)>);

fn is_finger(name: &str) -> bool {
    HANDS.iter().any(|hand| name.strip_prefix(hand).is_some_and(|rest| !rest.is_empty()))
}

/// Whoever rests keeps the fingers that they have: `step` moves none of their bones.
pub(super) fn hold_still(
    mut commands: Commands,
    eyes: Query<&GlobalTransform, Eye>,
    mut people: Query<(Entity, &Shown, &GlobalTransform, Option<&mut KeepStill>)>,
    children: Query<&Children>,
    bones: Query<(&Name, &AnimatedBy)>,
) {
    for (person, shown, place, still) in &mut people {
        let Some(player) = shown.player.filter(|_| !shown.rests && shown.plays.is_some()) else {
            continue;
        };
        let until = if still.is_some() { NEAR } else { NEAR + STAYS_FOR };
        let is_near =
            eyes.is_empty() || eyes.iter().any(|eye| near(eye, place.translation(), until));
        match still {
            Some(mut still) if is_near => {
                for (finger, mover) in still.0.drain(..) {
                    commands.entity(finger).try_insert(mover);
                }
                commands.entity(person).try_remove::<KeepStill>();
            }
            None if !is_near => {
                let moved = children.iter_descendants(player).filter_map(|part| {
                    let (name, mover) = bones.get(part).ok()?;
                    (mover.0 == player && is_finger(name)).then_some((part, *mover))
                });
                let fingers: Vec<_> = moved.collect();
                for (finger, _) in &fingers {
                    commands.entity(*finger).try_remove::<AnimatedBy>();
                }
                commands.entity(person).try_insert(KeepStill(fingers));
            }
            _ => {}
        }
    }
}

fn near(eye: &GlobalTransform, at: Vec3, until: f32) -> bool {
    eye.translation().distance_squared(at) < until * until
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_below_a_wrist_is_a_finger() {
        assert!(is_finger("mixamorig:LeftHandIndex1") && is_finger("mixamorig:RightHandThumb3"));
        assert!(!is_finger("mixamorig:LeftHand") && !is_finger("mixamorig:LeftForeArm"));
    }

    #[test]
    fn fingers_keep_still_far_away_and_move_again_near_the_camera() {
        let mut app = App::new();
        app.add_systems(Update, hold_still);
        let world = app.world_mut();
        let eye = world.spawn((Camera3d::default(), GlobalTransform::IDENTITY)).id();
        let player = world.spawn_empty().id();
        let mover = AnimatedBy(player);
        let hand = world.spawn((ChildOf(player), Name::new("mixamorig:LeftHand"), mover)).id();
        let thumb = world.spawn((ChildOf(hand), Name::new("mixamorig:LeftHandThumb1"), mover)).id();
        let shown = Shown { player: Some(player), plays: Some("walk"), ..default() };
        world.spawn((shown, GlobalTransform::IDENTITY));
        let mut moved_from = |far: f32| {
            let place = GlobalTransform::from_translation(Vec3::X * far);
            app.world_mut().entity_mut(eye).insert(place);
            app.update();
            [hand, thumb].map(|it| app.world().entity(it).contains::<AnimatedBy>())
        };
        assert_eq!(moved_from(32.0), [true, true]);
        assert_eq!(moved_from(40.0), [true, false]);
        assert_eq!(moved_from(32.0), [true, false], "a little nearer changes nothing");
        assert_eq!(moved_from(20.0), [true, true]);
    }
}
