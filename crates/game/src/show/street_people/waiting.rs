//! In two movements people look frozen: `stand` never turns the head, and with their hands before them
//! nobody moves more than two degrees. So whoever stands beside the street also shifts their weight and
//! looks around.

use bevy::prelude::*;

use crate::{
    client::Passenger,
    noise::Hears,
    tumble::Tumble,
    walking::{Model, Shown, WAIT},
};

/// The movement of whoever stands with their hands down.
const STAND: &str = "stand";
/// How far the back leans to each side, in radians, and how fast it goes there and back.
const LEANS: (f32, f32) = (0.035, 0.9);
/// How far the head turns to each side and nods, in radians.
const TURNS: f32 = 0.35;
const NODS: f32 = 0.06;
/// The businesswoman holds a hand beside her face, so she turns only this share of it.
const CAREFUL: f32 = 0.35;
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
    /// How far they turn their head, from 0 to 1.
    far: f32,
    /// How much they look around now, from 0 to 1.
    much: f32,
}

/// How far this one may turn their head, from 0 to 1. Officers, bandits and riders look where their own
/// code says.
fn far(model: Model) -> Option<f32> {
    match model {
        Model::Passenger(Passenger::Businesswoman) => Some(CAREFUL),
        Model::Passenger(_) | Model::Neighbour(_) | Model::Worker(_) => Some(1.0),
        _ => None,
    }
}

pub(super) fn find_the_bones(
    mut commands: Commands,
    shown: Query<(Entity, &Model), Added<Shown>>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for (model, &who) in &shown {
        let Some(far) = far(who) else { continue };
        let bone = |wanted: &str| {
            let is_it = |&part: &Entity| {
                names.get(part).is_ok_and(|it| it.trim_start_matches("mixamorig:") == wanted)
            };
            children.iter_descendants(model).find(is_it)
        };
        if let (Some(back), Some(head)) = (bone("Spine1"), bone("Head")) {
            let number = (model.index_u32() % 97) as f32;
            commands.entity(model).try_insert(Waits { back, head, number, far, much: 0.0 });
        }
    }
}

/// How the back and the head are turned at this moment, on top of their clip.
fn sway(seconds: f32, far: f32) -> (Quat, Quat) {
    let back = Quat::from_rotation_z(LEANS.0 * (seconds * LEANS.1).sin());
    // Two waves that never meet again look like someone who has no plan.
    let around = 0.6 * (seconds * 0.37).sin() + 0.4 * (seconds * 0.83).sin();
    let nod = NODS * (seconds * 0.61).sin();
    (back, Quat::from_rotation_y(TURNS * far * around) * Quat::from_rotation_x(nod))
}

type WhoWaits = (&'static mut Waits, &'static Shown, &'static ChildOf);

/// Runs after the clips, which give each bone its place again in each frame.
pub(super) fn look_around(
    time: Res<Time>,
    mut waiting: Query<WhoWaits, Without<Tumble>>,
    hearers: Query<&Hears>,
    mut bones: Query<&mut Transform>,
) {
    let share = 1.0 - (-STOPS * time.delta_secs()).exp();
    for (mut waits, shown, body) in &mut waiting {
        // Whoever heard something looks there.
        let listens = hearers.get(body.parent()).is_ok_and(|it| it.0.alert().is_some());
        if shown.rests {
            continue;
        }
        let is_still = matches!(shown.plays(), Some(STAND | WAIT));
        waits.much += (if is_still && !listens { 1.0 } else { 0.0 } - waits.much) * share;
        if waits.much < 0.01 {
            continue;
        }
        let (back, head) = sway(time.elapsed_secs() + waits.number * OUT_OF_STEP, waits.far);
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

    use super::{super::Worker, *};

    /// Someone who plays this movement, whose clip gives the head its place again in each frame.
    fn someone(who: Model, plays: &'static str, rests: bool) -> (App, Entity) {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_systems(Update, find_the_bones)
            .add_systems(PostUpdate, look_around);
        let body = app.world_mut().spawn_empty().id();
        let shown = Shown::playing(plays, rests);
        let model = app.world_mut().spawn((who, shown, ChildOf(body))).id();
        let mut bone = |name| {
            let name = Name::new(name);
            app.world_mut().spawn((name, Transform::default(), ChildOf(model))).id()
        };
        bone("mixamorig:Spine1");
        let head = bone("mixamorig:Head");
        (app, head)
    }

    /// The largest turn of the head between the first and any other moment, in radians.
    fn moves((mut app, head): (App, Entity)) -> f32 {
        let turns: Vec<Quat> = (0..400)
            .map(|_| {
                app.world_mut().get_mut::<Transform>(head).unwrap().rotation = Quat::IDENTITY;
                app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(50));
                app.update();
                app.world().get::<Transform>(head).unwrap().rotation
            })
            .collect();
        turns.iter().map(|it| it.angle_between(turns[0])).fold(0.0, f32::max)
    }

    const GRANDFATHER: Model = Model::Passenger(Passenger::Grandfather);
    const SELLER: Model = Model::Worker(Worker::StallOwner);

    #[test]
    fn whoever_stands_looks_around_but_not_behind_them() {
        for (who, plays) in [(GRANDFATHER, WAIT), (SELLER, STAND)] {
            let far = moves(someone(who, plays, false));
            assert!((0.15..0.9).contains(&far), "{who:?}: {far}");
        }
    }

    #[test]
    fn whoever_holds_a_hand_beside_their_face_turns_less() {
        let businesswoman = Model::Passenger(Passenger::Businesswoman);
        let far = moves(someone(businesswoman, WAIT, false));
        assert!((0.05..0.35).contains(&far), "{far}");
    }

    #[test]
    fn whoever_rests_or_walks_only_does_what_their_clip_says() {
        assert_eq!(moves(someone(GRANDFATHER, WAIT, true)), 0.0);
        assert_eq!(moves(someone(SELLER, "walk", false)), 0.0);
    }
}
