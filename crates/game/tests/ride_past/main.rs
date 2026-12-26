//! Nothing appears in front of the player: what comes into view is there before that.
//!
//! This test has a program of its own. All tests of a program share the few threads that load, and here
//! they must not wait for the work of another test. Cargo runs one program after the other. So never add a
//! second test here.

mod pace;

use std::time::Duration;

use benskin::{
    SimulationPlugin,
    bike::Bike,
    ground::Shape,
    groves_view::{Around, GrovesViewPlugin},
    quality::QualityChoice,
    town_view::{TownViewPlugin, Veil, missing},
    view::ViewPlugin,
};
use benskin_sim::{
    quality::{Platform, Quality},
    turbo,
};
use bevy::{
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};
use pace::Pace;

const FRAME: Duration = Duration::from_millis(25);
/// Without optimisation, other threads need longer for the same work.
const LONGER: u32 = if cfg!(debug_assertions) { 2 } else { 1 };
/// The picture opens within this time, on a free machine.
const OPENS: Duration = Duration::from_secs(120);
/// The far town is looked at up to here, in metres. Without optimisation, other threads need many times
/// longer to join it.
const FAR_ENOUGH: f32 = if cfg!(debug_assertions) { 400.0 } else { 700.0 };
/// Out of the first quarter, along the main street.
const WAY: (Vec2, Vec2) = (Vec2::new(0.0, -80.0), Vec2::new(0.0, -330.0));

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
    let Ok(mut place) = bikes.single_mut(world) else { unreachable!("there is one bike") };
    place.translation = at.extend(height).xzy();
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
                missing(app.world_mut(), FAR_ENOUGH)
            });
            assert!(
                missing.is_empty(),
                "{tier:?} on a {platform:?}, the bike at {at}: {missing:?}"
            );
        }
    }
}
