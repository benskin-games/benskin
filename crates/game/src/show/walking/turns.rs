//! Whoever is further from the camera takes a new pose only as often as an eye can follow.
//!
//! In a full market, moving all bones took a third of a frame. At 150 pictures a second, nobody sees whether
//! someone across the street moves their knee in each of them. Their body still goes on in every picture, and
//! at 60 pictures a second everyone moves in each one.

use bevy::{
    animation::ActiveAnimation,
    camera::primitives::{Frustum, Sphere},
    ecs::{schedule::ScheduleConfigs, system::ScheduleSystem},
    prelude::*,
};

use super::{Shown, fingers, idle_limbs, stepping::step};
use crate::{mirror::Eye, tumble::Tumble};

/// Up to these distances from the camera, in metres, a pose lasts so long at most, in seconds. The first is
/// always new.
///
/// Whoever is near and out of the picture counts as further away: only their shadow shows, or a small mirror.
const LASTS: [(f32, f32); 3] = [(12.0, 0.0), (40.0, 1.0 / 45.0), (f32::INFINITY, 1.0 / 36.0)];
/// Someone and all they carry are within this distance of their middle, in metres.
const REACHES: f32 = 2.5;
/// So many people in a row start at different moments, so that they do not all move in the same picture.
const COHORTS: u32 = 5;

/// How long someone has their pose, in seconds, and the graph of their movements while they keep it.
#[derive(Default)]
pub(super) struct Turn {
    /// `None` before the first pose since someone saw them.
    since: Option<f32>,
    kept: Option<Handle<AnimationGraph>>,
}

/// Everything that says how the bones move in this frame.
pub(super) fn in_order() -> ScheduleConfigs<ScheduleSystem> {
    (go_on, step, take_turns, idle_limbs::forget, fingers::hold_still).chain()
}

/// How long a pose lasts at this distance.
fn lasts(distance: f32) -> f32 {
    LASTS.into_iter().find(|(until, _)| distance < *until).map_or(0.0, |(_, lasts)| lasts)
}

/// Gives back what [`take_turns`] took in the last frame, so that `step` only knows who is seen.
fn go_on(mut people: Query<&mut Shown>, mut graphs: Query<&mut AnimationGraphHandle>) {
    for mut shown in &mut people {
        if shown.turn.kept.is_none() {
            continue;
        }
        let shown = shown.bypass_change_detection();
        shown.rests = false;
        let graph = shown.player.and_then(|player| graphs.get_mut(player).ok());
        if let (Some(mut graph), Some(kept)) = (graph, shown.turn.kept.take()) {
            graph.0 = kept;
        }
    }
}

type Movers<'w, 's> =
    Query<'w, 's, (&'static mut AnimationPlayer, &'static mut AnimationGraphHandle)>;

/// Lets those who had a new pose a moment ago keep it. Without a graph, the engine leaves their bones
/// alone. Their movement then goes on where it would be by now.
///
/// They count as resting, so nothing turns their bones any further. Whoever falls moves in each frame.
fn take_turns(
    time: Res<Time>,
    eyes: Query<(&GlobalTransform, &Frustum), Eye>,
    mut people: Query<(Entity, &mut Shown, &GlobalTransform, Has<Tumble>)>,
    mut movers: Movers,
) {
    let delta = time.delta_secs();
    for (person, mut shown, place, falls) in &mut people {
        let shown = shown.bypass_change_detection();
        let Some(player) = shown.player else { continue };
        if shown.rests || shown.plays.is_none() {
            shown.turn.since = None;
            continue;
        }
        let around = Sphere { center: place.translation_vec3a(), radius: REACHES };
        let distances = eyes.iter().map(|(eye, picture)| {
            let distance = eye.translation().distance(place.translation());
            let is_in = picture.intersects_sphere(&around, false);
            if is_in { distance } else { distance.max(LASTS[0].0) }
        });
        let distance = distances.reduce(f32::min).filter(|_| !falls).unwrap_or_default();
        let lasts = lasts(distance);
        let Some(waited) = shown.turn.since else {
            let cohort = person.index_u32() % COHORTS;
            shown.turn.since = Some(lasts * cohort as f32 / COHORTS as f32);
            continue;
        };
        let Ok((mut mover, mut graph)) = movers.get_mut(player) else { continue };
        // Whether the pose can last until the next frame.
        if waited + 2.0 * delta <= lasts {
            shown.turn =
                Turn { since: Some(waited + delta), kept: Some(std::mem::take(&mut graph.0)) };
            shown.rests = true;
            continue;
        }
        shown.turn.since = Some(0.0);
        if waited > 0.0 {
            let plays = |it: &ActiveAnimation| !it.is_paused() && !it.is_finished();
            for (_, it) in mover.playing_animations_mut().filter(|(_, it)| plays(it)) {
                let now = it.seek_time() + waited * it.speed();
                it.seek_to(now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::camera::CameraProjection;

    use super::*;
    use crate::tumble::{Body, POINTS};

    fn poses(distance: f32, falls: bool, frame: f32) -> (usize, f32) {
        poses_at(Vec3::NEG_Z * distance, falls, frame)
    }

    /// How often someone at this place gets a new pose in 100 frames of this length, and how far their
    /// movement went, in seconds.
    fn poses_at(at: Vec3, falls: bool, frame: f32) -> (usize, f32) {
        let mut app = App::new();
        app.init_resource::<Time>().add_systems(Update, (go_on, take_turns).chain());
        let world = app.world_mut();
        let picture = Projection::default().compute_frustum(&GlobalTransform::IDENTITY);
        world.spawn((Camera3d::default(), GlobalTransform::IDENTITY, picture));
        let step = AnimationNodeIndex::new(1);
        let mut mover = AnimationPlayer::default();
        mover.play(step).repeat();
        let graph = Handle::Uuid(bevy::asset::uuid::Uuid::from_u128(7), std::marker::PhantomData);
        let player = world.spawn((mover, AnimationGraphHandle(graph.clone()))).id();
        let shown = Shown { player: Some(player), plays: Some("walk"), ..default() };
        let person = world.spawn((shown, GlobalTransform::from_translation(at))).id();
        if falls {
            let body = Body::new([Vec3::Y; POINTS], Vec3::ZERO, Vec3::ZERO);
            world.entity_mut(person).insert(Tumble::new(body));
        }
        let mut new = 0;
        for _ in 0..100 {
            app.world_mut().resource_mut::<Time>().advance_by(Duration::from_secs_f32(frame));
            app.update();
            let world = app.world_mut();
            let moves = world.get::<AnimationGraphHandle>(player).unwrap().0 == graph;
            assert_ne!(moves, world.get::<Shown>(person).unwrap().rests);
            if moves {
                new += 1;
                // What the engine does then.
                let mut mover = world.get_mut::<AnimationPlayer>(player).unwrap();
                let it = mover.animation_mut(step).unwrap();
                let now = it.seek_time() + frame;
                it.seek_to(now);
            }
        }
        let mover = app.world().get::<AnimationPlayer>(player).unwrap();
        (new, mover.animation(step).unwrap().seek_time())
    }

    #[test]
    fn someone_far_away_moves_less_often_but_as_fast_as_all_others() {
        let [near, middle, far] = [5.0, 25.0, 100.0].map(|it| poses(it, false, 0.005));
        assert_eq!(near.0, 100);
        assert!((24..=27).contains(&middle.0), "{middle:?}");
        assert!((19..=22).contains(&far.0), "{far:?}");
        for (_, went) in [near, middle, far] {
            assert!((went - 0.5).abs() < 0.04, "{went}");
        }
    }

    #[test]
    fn someone_near_who_is_out_of_the_picture_moves_like_someone_further_away() {
        // The camera looks along -Z.
        let aside = poses_at(Vec3::new(5.0, 0.0, 0.0), false, 0.005);
        let ahead = poses_at(Vec3::new(0.0, 0.0, -5.0), false, 0.005);
        assert!((24..=27).contains(&aside.0), "{aside:?}");
        assert_eq!(ahead.0, 100);
    }

    #[test]
    fn at_60_pictures_a_second_everyone_moves_in_each() {
        assert_eq!(poses(100.0, false, 1.0 / 60.0).0, 100);
    }

    #[test]
    fn whoever_falls_moves_in_each_frame() {
        assert_eq!(poses(100.0, true, 0.005).0, 100);
    }
}
