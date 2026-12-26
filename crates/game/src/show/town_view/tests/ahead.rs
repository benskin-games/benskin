//! Nothing appears in front of the player: what comes into view is there before that, and comes little
//! by little.

use benskin_sim::{
    quality::{Platform, Quality},
    turbo,
};
use bevy::{ecs::system::RunSystemOnce, time::TimeUpdateStrategy};

use super::{pace::Pace, *};
use crate::{
    SimulationPlugin,
    bike::Bike,
    groves_view::{Around, GrovesViewPlugin},
    mirror::Eye,
    view::ViewPlugin,
};

const FRAME: Duration = Duration::from_millis(25);
/// Without optimisation, other threads need longer for the same work.
const LONGER: u32 = if cfg!(debug_assertions) { 2 } else { 1 };
/// The picture opens within this time, on a free machine.
const OPENS: Duration = Duration::from_secs(120);
/// The far town is looked at up to here, in metres. Without optimisation, other threads need many times
/// longer to join it.
const FAR_ENOUGH: f32 = if cfg!(debug_assertions) { 400.0 } else { near::AT_THE_START };
/// Out of the first quarter, along the main street.
const WAY: (Vec2, Vec2) = (Vec2::new(0.0, -80.0), Vec2::new(0.0, -330.0));

#[test]
fn every_look_comes_and_goes_little_by_little() {
    for level in Level::ALL {
        for look in Look::all() {
            for drives in [false, matches!(look, Look::Vehicle(_))] {
                let shown: Vec<_> = looks_of(look, drives)
                    .map(|detail| range(look, detail, level, drives))
                    .collect();
                for pair in shown.windows(2) {
                    assert_eq!(pair[0].end_margin, pair[1].start_margin, "{look:?} on {level:?}");
                }
                for its in &shown {
                    let (from, until) = (&its.start_margin, &its.end_margin);
                    assert!(from.end <= until.start, "{look:?} on {level:?}: {from:?} {until:?}");
                    let is_slow = until.end >= OUT_OF_SIGHT || until.end > until.start;
                    assert!(is_slow, "{look:?} on {level:?} goes at once");
                }
            }
        }
    }
}

/// The game with its streets and its town, but without a window.
fn town_on(choice: QualityChoice) -> App {
    let mut app = App::new();
    let no_graphics = WgpuSettings { backends: None, ..default() };
    app.add_plugins((
        DefaultPlugins
            .set(RenderPlugin { render_creation: no_graphics.into(), ..default() })
            .disable::<WinitPlugin>()
            .disable::<LogPlugin>(),
        SimulationPlugin,
        ViewPlugin,
        TownViewPlugin,
        GrovesViewPlugin,
    ))
    .insert_resource(choice)
    .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
    app.finish();
    app.cleanup();
    app
}

fn put_the_bike(app: &mut App, at: Vec2) {
    let height = app.world().resource::<Shape>().0.height(at.x, at.y) + 0.6;
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    bikes.single_mut(world).unwrap().translation = at.extend(height).xzy();
}

/// What the camera can see that is not there yet.
fn missing(app: &mut App) -> Vec<String> {
    let find = |things: Query<(&Look, &GlobalTransform, Has<Dressed>)>,
                camera: Single<&Transform, Eye>,
                (far, loading): (Res<FarTowns>, Res<Loading>),
                choice: Res<QualityChoice>| {
        let level = choice.level();
        let eye = camera.translation;
        let mut missing: Vec<String> = things
            .iter()
            .filter(|(look, at, is_there)| {
                let look = look.on(level);
                let seen = look.last_seen(level).unwrap_or(look.reach(level).middle);
                // Bridges are always there, however far. The haze hides what comes later than the start.
                !is_there && at.translation().distance(eye) < seen.min(near::AT_THE_START)
            })
            .map(|(look, at, _)| format!("{look:?} {:.0} m away", at.translation().distance(eye)))
            .collect();
        let until = far::far_until(level).min(FAR_ENOUGH);
        let near = loading.looks_near(eye.xz(), until);
        if !far.has_the_nearest(eye.xz(), until, |look| near.contains(look)) {
            missing.push("a far part of the town".into());
        }
        missing
    };
    app.world_mut().run_system_once(find).unwrap()
}

/// On a full turbo. Other threads can do as much work as on a real ride, however busy the machine is.
#[test]
fn nothing_appears_in_front_of_a_fast_bike() {
    use {Platform::*, Quality::*};
    let pace = Pace::start();
    for (tier, platform) in [(Low, Phone), (Low, Computer), (High, Computer)] {
        let mut app = town_on(QualityChoice { tier, platform });
        app.update();
        put_the_bike(&mut app, WAY.0);
        let mut waits = Duration::ZERO;
        while app.world().resource::<Veil>().is_closed() {
            assert!(waits < OPENS, "the picture stays dark");
            pace.give(FRAME * LONGER, || app.update());
            waits += FRAME * LONGER;
        }
        assert!(app.world().resource::<Around>().is_there(), "no plants when the picture opens");
        println!("{tier:?} on a {platform:?}: the picture opens after {waits:?}, {pace:?}");
        app.update();
        let step = (WAY.1 - WAY.0).normalize() * turbo::TOP_SPEED * FRAME.as_secs_f32();
        for number in 0..(WAY.0.distance(WAY.1) / step.length()) as u16 {
            let at = WAY.0 + step * f32::from(number);
            put_the_bike(&mut app, at);
            let missing = pace.give(FRAME * LONGER, || {
                app.update();
                missing(&mut app)
            });
            assert!(
                missing.is_empty(),
                "{tier:?} on a {platform:?}, the bike at {at}: {missing:?}"
            );
        }
    }
}
