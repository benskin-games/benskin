//! How everyone shows that they heard a noise: they turn their head and their back to it, they
//! flinch, and people with free hands put them on their head after a crash. Who hears what is in
//! `noise`.

use std::f32::consts::PI;

use benskin_sim::noise::{Alert, Hearer, Reaction, Source};
use bevy::{app::AnimationSystems, prelude::*, transform::TransformSystems};

use crate::{
    bones,
    noise::Hears,
    riders::OtherRider,
    tumble::Tumble,
    walking::{Model, Shown},
};

/// How fast a head turns and how fast the hands go up, per second.
const TURNS: f32 = 9.0;
const REACHES: f32 = 6.0;
/// How far someone turns to look behind them without moving their feet, in radians.
const FURTHEST: f32 = 1.35;
/// How much of it each bone does: the back, the neck, and the head.
const SHARES: [f32; 3] = [0.25, 0.3, 0.45];
/// How long a flinch lasts, in seconds, and how far people bend and animals raise their head, in
/// radians.
const FLINCH: f32 = 0.45;
const BENDS: f32 = 0.34;
const RAISES: f32 = 0.3;
/// Someone who flees looks back for this long, in seconds.
const LOOKS_BACK: f32 = 0.7;
/// The hands go to the head after this long, in seconds.
const UNDERSTANDS: f32 = 0.35;
/// Then they come down again after this long.
const CALMS_DOWN: f32 = 3.5;
/// Someone who is annoyed throws an arm up between these moments, in seconds, and shakes their head
/// this far to each side, in radians, this fast.
const COMPLAINS: (f32, f32) = (0.3, 1.3);
const SHAKES: (f32, f32) = (0.3, 11.0);
/// Where the upper and the lower left arm point while the hand is on the head, for someone who
/// looks towards `z`.
const ON_THE_HEAD: [Vec3; 2] = [Vec3::new(0.75, 0.6, 0.28), Vec3::new(-0.78, 0.62, -0.05)];
/// The same for the arm that is thrown up at a horn, with an open hand.
const THROWN_UP: [Vec3; 2] = [Vec3::new(0.45, 0.1, 0.8), Vec3::new(0.3, 0.85, 0.45)];

/// The bones that show a reaction, and how far each one is on its way.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Startled {
    /// The back, the neck and the head.
    bones: [Option<Entity>; 3],
    /// The upper and the lower arm, left then right. Only for those with a free hand.
    arms: Option<[[Entity; 2]; 2]>,
    /// They hold nothing, so they can put both hands on their head.
    has_both: bool,
    /// How far they are turned to the left, in radians.
    turned: f32,
    /// How far the hands are on their way to the head, from 0 to 1.
    hands: f32,
    /// How far one arm is on its way up, from 0 to 1.
    complains: f32,
}

/// Shows who heard a noise.
pub struct StartlePlugin;

impl Plugin for StartlePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, find_the_bones).add_systems(
            PostUpdate,
            react.after(AnimationSystems).before(TransformSystems::Propagate),
        );
    }
}

fn find_the_bones(
    mut commands: Commands,
    shown: Query<(Entity, &Model, &ChildOf), Added<Shown>>,
    hearers: Query<(), With<Hears>>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    for (model, kind, body) in &shown {
        if !hearers.contains(body.parent()) {
            continue;
        }
        let bone = |wanted: &[&str]| {
            children.iter_descendants(model).find(|&part| {
                names
                    .get(part)
                    .is_ok_and(|name| wanted.contains(&name.trim_start_matches("mixamorig:")))
            })
        };
        let bones = [bone(&["Spine1"]), bone(&["Neck", "neck", "neck1"]), bone(&["Head", "head"])];
        if bones[2].is_none() {
            // A cart, a ball and a car have no head.
            continue;
        }
        let arm = |side: &str| {
            Some([bone(&[&format!("{side}Arm")])?, bone(&[&format!("{side}ForeArm")])?])
        };
        let arms = kind.has_a_free_hand().then(|| Some([arm("Left")?, arm("Right")?])).flatten();
        commands.entity(model).try_insert(Startled {
            bones,
            arms,
            has_both: kind.has_free_hands(),
            turned: 0.0,
            hands: 0.0,
            complains: 0.0,
        });
    }
}

/// How far someone turns to the left to see `there`, which is seen from their model: it looks
/// towards `z`. Nobody turns their head right around.
fn turn_to(there: Vec3) -> f32 {
    there.x.atan2(there.z).clamp(-FURTHEST, FURTHEST)
}

/// How far a flinch is on its way, from 0 to 1 and back.
fn flinch(alert: &Alert) -> f32 {
    let share = (alert.since / FLINCH).clamp(0.0, 1.0);
    if alert.reaction >= Reaction::Starts { (share * PI).sin() } else { 0.0 }
}

/// Whether they look at the noise now.
fn looks(alert: &Alert) -> bool {
    alert.reaction < Reaction::Flees || alert.since < LOOKS_BACK
}

/// Whether they put their hands on their head.
fn despairs(alert: &Alert) -> bool {
    alert.source == Source::Crash
        && matches!(alert.reaction, Reaction::Starts | Reaction::Comes)
        && (UNDERSTANDS..CALMS_DOWN).contains(&alert.since)
}

/// Whether they throw an arm up and shake their head, because a noise annoys them.
fn complains(alert: &Alert) -> bool {
    alert.reaction == Reaction::Grumbles && (COMPLAINS.0..COMPLAINS.1).contains(&alert.since)
}

type WhoReacts = (
    Entity,
    &'static ChildOf,
    &'static GlobalTransform,
    &'static InheritedVisibility,
    &'static Shown,
    &'static mut Startled,
);

pub(crate) fn react(
    time: Res<Time>,
    bodies: Query<(&Hears, Option<&OtherRider>)>,
    mut models: Query<WhoReacts>,
    parents: Query<&ChildOf>,
    mut places: Query<&mut Transform>,
    falling: Query<(), With<Tumble>>,
) {
    let near = |rate: f32| 1.0 - (-rate * time.delta_secs()).exp();
    for (model, body, place, visible, shown, mut startled) in &mut models {
        // Nobody who falls or lies on the ground flinches.
        if falling.contains(model) {
            continue;
        }
        let Ok((hears, rider)) = bodies.get(body.parent()) else { continue };
        // A rider who shows where they go looks there.
        let is_busy = rider.is_some_and(|rider| rider.signals().head.is_some());
        let alert = hears.0.alert().filter(|_| !is_busy);
        let wanted = alert.filter(looks).map_or(0.0, |alert| {
            let there = Vec3::new(alert.at.0, 0.0, alert.at.1) - place.translation();
            let shakes =
                if complains(&alert) { SHAKES.0 * (SHAKES.1 * alert.since).sin() } else { 0.0 };
            turn_to(place.rotation().inverse() * there.with_y(0.0)) + shakes
        });
        let hands = if startled.has_both && alert.is_some_and(|alert| despairs(&alert)) {
            1.0
        } else {
            0.0
        };
        let complains = if alert.is_some_and(|alert| complains(&alert)) { 1.0 } else { 0.0 };
        startled.complains += (complains - startled.complains) * near(REACHES);
        startled.turned += (wanted - startled.turned) * near(TURNS);
        startled.hands += (hands - startled.hands) * near(REACHES);
        let is_still = startled.turned.abs() < 0.01
            && startled.hands.max(startled.complains) < 0.01
            && alert.is_none();
        if is_still || !visible.get() || shown.rests {
            continue;
        }
        let flinch = alert.map_or(0.0, |alert| flinch(&alert));
        let is_person = matches!(hears.0.hearer(), Hearer::Person | Hearer::Child | Hearer::Driver);
        // A person ducks, and an animal raises its head.
        let nod = Quat::from_rotation_x(flinch * if is_person { BENDS } else { -RAISES });
        let mut turn = |bone: Entity, turned: &dyn Fn(Quat) -> Quat| {
            bones::turn((model, bone), &parents, &mut places, turned);
        };
        // Someone without a back that bends turns their neck and their head more.
        let whole: f32 =
            startled.bones.iter().zip(SHARES).filter_map(|it| it.0.and(Some(it.1))).sum();
        let first = startled.bones.iter().position(Option::is_some);
        for (at, bone) in startled.bones.iter().enumerate() {
            let Some(bone) = *bone else { continue };
            let aside = Quat::from_rotation_y(startled.turned * SHARES[at] / whole);
            let nod = if Some(at) == first { nod } else { Quat::IDENTITY };
            turn(bone, &|now| aside * nod * now);
        }
        let Some(arms) = startled.arms else { continue };
        // The arms go with the back.
        let back = Quat::from_rotation_y(startled.turned * SHARES[0] / whole);
        for (arm, side) in arms.into_iter().zip([1.0, -1.0]) {
            let (pose, share) = if side < 0.0 && startled.complains > startled.hands {
                (THROWN_UP, startled.complains)
            } else {
                (ON_THE_HEAD, startled.hands)
            };
            if share < 0.01 {
                continue;
            }
            for (bone, way) in arm.into_iter().zip(pose) {
                let way = back * (way * Vec3::new(side, 1.0, 1.0)).normalize();
                turn(bone, &|now| bones::towards(now, way, share));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alert(reaction: Reaction, since: f32) -> Alert {
        Alert { reaction, source: Source::Crash, at: (0.0, 0.0), left: 2.0, since }
    }

    #[test]
    fn a_head_turns_to_the_side_of_the_noise_and_never_right_around() {
        assert!(turn_to(Vec3::new(1.0, 0.0, 2.0)) > 0.3, "to the left");
        assert!(turn_to(Vec3::new(-1.0, 0.0, 2.0)) < -0.3, "to the right");
        assert_eq!(turn_to(Vec3::new(0.1, 0.0, -2.0)), FURTHEST);
    }

    #[test]
    fn a_weak_noise_makes_nobody_flinch() {
        assert_eq!(flinch(&alert(Reaction::Looks, FLINCH / 2.0)), 0.0);
        assert!(flinch(&alert(Reaction::Starts, FLINCH / 2.0)) > 0.9);
        assert!(flinch(&alert(Reaction::Starts, FLINCH)) < 0.01);
    }

    #[test]
    fn whoever_runs_away_looks_back_only_once() {
        assert!(looks(&alert(Reaction::Flees, 0.2)) && !looks(&alert(Reaction::Flees, 1.0)));
        assert!(looks(&alert(Reaction::Starts, 1.0)) && despairs(&alert(Reaction::Starts, 1.0)));
        assert!(!despairs(&alert(Reaction::Looks, 1.0)));
    }

    #[test]
    fn a_horn_makes_people_complain_for_a_moment_and_nobody_flinches() {
        let annoyed = |since| alert(Reaction::Grumbles, since);
        assert!(!complains(&annoyed(0.0)) && complains(&annoyed(0.8)) && !complains(&annoyed(2.0)));
        assert_eq!(flinch(&annoyed(FLINCH / 2.0)), 0.0);
        assert!(!despairs(&annoyed(0.8)));
    }

    /// Someone outside the picture stands still, and no clip puts their bones back. Their head and
    /// their arms must not turn on from where the last frame left them.
    #[test]
    fn whoever_starts_outside_the_picture_keeps_their_shape() {
        use std::time::{Duration, Instant};

        use benskin_sim::noise::Hearer;
        use bevy::{
            render::{RenderPlugin, settings::WgpuSettings},
            time::TimeUpdateStrategy,
            winit::WinitPlugin,
        };

        const FRAME: Duration = Duration::from_millis(16);

        use crate::{
            pedestrians::Pedestrian,
            walking::{Going, WalkingPlugin},
        };

        let no_graphics = WgpuSettings { backends: None, ..default() };
        let mut app = App::new();
        app.add_plugins((
            DefaultPlugins
                .set(RenderPlugin { render_creation: no_graphics.into(), ..default() })
                .disable::<WinitPlugin>()
                .disable::<bevy::log::LogPlugin>(),
            WalkingPlugin,
            StartlePlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
        app.finish();
        app.cleanup();
        let eye =
            app.world_mut().spawn((Camera3d::default(), Transform::from_xyz(0.0, 1.0, 8.0))).id();
        let body = app
            .world_mut()
            .spawn((
                Going::default(),
                Transform::default(),
                Visibility::default(),
                Hears::new(Hearer::Child, 3),
            ))
            .with_child((Model::Pedestrian(Pedestrian::Schoolboy), Transform::default()))
            .id();
        let start = Instant::now();
        let head = loop {
            app.update();
            let world = app.world_mut();
            if let Some(it) = world.query::<&Startled>().iter(world).next() {
                break it.bones[2].unwrap();
            }
            assert!(start.elapsed() < Duration::from_secs(60), "the model never came");
        };
        let hears_a_crash = |app: &mut App, frames: usize| {
            for frame in 0..frames {
                let mut hears = app.world_mut().get_mut::<Hears>(body).unwrap();
                if frame % 100 == 0 {
                    hears.0.hear((Source::Crash, 90.0), (3.0, 1.0), 5.0, 0.0);
                }
                hears.0.step(FRAME.as_secs_f32());
                app.update();
            }
            app.world().get::<Transform>(head).unwrap().rotation
        };
        let calm = hears_a_crash(&mut app, 1);
        let seen = hears_a_crash(&mut app, 60);
        assert!(calm.angle_between(seen) > 0.1, "the head does not turn in the picture");

        app.world_mut().get_mut::<Transform>(eye).unwrap().rotate_y(PI);
        let left = hears_a_crash(&mut app, 5);
        let after = hears_a_crash(&mut app, 200);
        assert!(after.is_normalized(), "the head grew: {after}");
        assert!(left.angle_between(after) < 0.01, "the head turned on from {left} to {after}");
    }
}
