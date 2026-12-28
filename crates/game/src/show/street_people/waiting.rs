//! A shopper who waits with their hands before them moves less than two degrees in their file, and looks
//! frozen. So they also shift their weight and look around.

use bevy::prelude::*;

use crate::{
    noise::Hears,
    tumble::Tumble,
    walking::{Shown, Standing, WAIT},
};

/// How far the back leans to each side, in radians, and how fast it goes there and back.
const LEANS: (f32, f32) = (0.035, 0.9);
/// How far the head turns to each side and nods, in radians.
const TURNS: f32 = 0.35;
const NODS: f32 = 0.06;
/// How much later in their movement each one is than the one before, in seconds.
const OUT_OF_STEP: f32 = 7.3;
/// How fast they stop to look around when they hear something, per second.
const STOPS: f32 = 6.0;

/// The back and the head of someone who waits, and which one they are.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Waits {
    back: Entity,
    head: Entity,
    number: f32,
    /// How much they look around now, from 0 to 1.
    much: f32,
}

type JustCame = (With<Standing>, Added<Shown>);

pub(super) fn find_the_bones(
    mut commands: Commands,
    shown: Query<Entity, JustCame>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for model in &shown {
        let bone = |wanted: &str| {
            let is_it = |&part: &Entity| {
                names.get(part).is_ok_and(|it| it.trim_start_matches("mixamorig:") == wanted)
            };
            children.iter_descendants(model).find(is_it)
        };
        if let (Some(back), Some(head)) = (bone("Spine1"), bone("Head")) {
            let number = (model.index_u32() % 97) as f32;
            commands.entity(model).try_insert(Waits { back, head, number, much: 0.0 });
        }
    }
}

/// How the back and the head are turned at this moment, on top of their clip.
fn sway(seconds: f32) -> (Quat, Quat) {
    let back = Quat::from_rotation_z(LEANS.0 * (seconds * LEANS.1).sin());
    // Two waves that never meet again look like someone who has no plan.
    let around = 0.6 * (seconds * 0.37).sin() + 0.4 * (seconds * 0.83).sin();
    let nod = NODS * (seconds * 0.61).sin();
    (back, Quat::from_rotation_y(TURNS * around) * Quat::from_rotation_x(nod))
}

type WhoWaits = (&'static mut Waits, &'static Standing, &'static Shown, &'static ChildOf);

/// Runs after the clips, which give each bone its place again in each frame.
pub(super) fn look_around(
    time: Res<Time>,
    mut waiting: Query<WhoWaits, Without<Tumble>>,
    hearers: Query<&Hears>,
    mut bones: Query<&mut Transform>,
) {
    let share = 1.0 - (-STOPS * time.delta_secs()).exp();
    for (mut waits, standing, shown, body) in &mut waiting {
        // Whoever heard something looks there.
        let listens = hearers.get(body.parent()).is_ok_and(|it| it.0.alert().is_some());
        if standing.0 != WAIT || shown.rests {
            continue;
        }
        waits.much += (if listens { 0.0 } else { 1.0 } - waits.much) * share;
        let (back, head) = sway(time.elapsed_secs() + waits.number * OUT_OF_STEP);
        for (bone, turn) in [(waits.back, back), (waits.head, head)] {
            if let Ok(mut bone) = bones.get_mut(bone) {
                // The files round their turns, so the bone would grow without the last step.
                bone.rotation =
                    (bone.rotation * Quat::IDENTITY.slerp(turn, waits.much)).normalize();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    /// Someone who waits, whose clip gives the head its place again in each frame.
    fn shopper(rests: bool) -> (App, Entity) {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_systems(Update, find_the_bones)
            .add_systems(PostUpdate, look_around);
        let body = app.world_mut().spawn_empty().id();
        let mut shown = Shown::default();
        shown.rests = rests;
        let model = app.world_mut().spawn((Standing(WAIT), shown, ChildOf(body))).id();
        let mut bone = |name| {
            let name = Name::new(name);
            app.world_mut().spawn((name, Transform::default(), ChildOf(model))).id()
        };
        bone("mixamorig:Spine1");
        let head = bone("mixamorig:Head");
        (app, head)
    }

    /// The largest turn of the head between two of these moments, in radians.
    fn moves(app: &mut App, head: Entity) -> f32 {
        let turns: Vec<Quat> = (0..200)
            .map(|_| {
                app.world_mut().get_mut::<Transform>(head).unwrap().rotation = Quat::IDENTITY;
                app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(50));
                app.update();
                app.world().get::<Transform>(head).unwrap().rotation
            })
            .collect();
        turns.iter().map(|it| it.angle_between(turns[0])).fold(0.0, f32::max)
    }

    #[test]
    fn whoever_waits_looks_around_but_not_behind_them() {
        let (mut app, head) = shopper(false);
        let far = moves(&mut app, head);
        assert!((0.15..0.9).contains(&far), "{far}");
    }

    #[test]
    fn whoever_rests_keeps_still() {
        let (mut app, head) = shopper(true);
        assert_eq!(moves(&mut app, head), 0.0);
    }
}
