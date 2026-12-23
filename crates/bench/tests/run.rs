//! Measures an app without a screen, frame by frame, with known frame times.

use std::time::Duration;

use benskin_bench::{
    BenchOptions, BenchPlugin, BudgetError, Finished, Report, Scene, StillLoading,
};
use bevy::{prelude::*, time::TimeUpdateStrategy, window::ExitSystems};

/// Counts the steps of the scene. A bench that starts the scene early gives a wrong count.
#[derive(Resource, Default)]
struct Steps(u32);

fn app(warm_up_ms: u64, measured_ms: u64) -> Result<App, BudgetError> {
    let options = BenchOptions {
        warm_up: Duration::from_millis(warm_up_ms),
        measured: Duration::from_millis(measured_ms),
        output: None,
        ..default()
    };
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(BenchPlugin::new(options)?)
        .init_resource::<Steps>()
        .add_systems(FixedUpdate, |mut steps: ResMut<Steps>| steps.0 += 1);
    app.finish();
    app.cleanup();
    Ok(app)
}

fn frame(app: &mut App, milliseconds: u64) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(milliseconds)));
    app.update();
}

fn frames(app: &mut App, count: u32, milliseconds: u64) {
    for _ in 0..count {
        frame(app, milliseconds);
    }
}

/// The report, or nothing when the run never ends.
fn finish(app: &mut App, milliseconds: u64) -> Option<Report> {
    for _ in 0..10_000 {
        if let Some(finished) = app.world().get_resource::<Finished>() {
            return Some(finished.0.clone());
        }
        frame(app, milliseconds);
    }
    None
}

#[test]
fn a_steady_scene_reports_its_frame_time() {
    let report = finish(&mut app(500, 2_000).unwrap(), 10).unwrap();
    let frame_ms = report.frame_ms.unwrap();
    assert_eq!((frame_ms.median, frame_ms.p99, frame_ms.worst), (10.0, 10.0, 10.0));
}

#[test]
fn a_slower_game_reports_a_longer_frame_time() {
    let report = finish(&mut app(500, 2_000).unwrap(), 15).unwrap();
    assert_eq!(report.frame_ms.unwrap().median, 15.0);
}

#[test]
fn a_measured_hitch_is_the_worst_frame() {
    let mut app = app(500, 2_000).unwrap();
    frames(&mut app, 100, 10);
    frame(&mut app, 90);
    let report = finish(&mut app, 10).unwrap();
    assert_eq!(report.frame_ms.unwrap().worst, 90.0);
}

#[test]
fn a_hitch_while_warming_up_is_ignored() {
    let mut app = app(500, 2_000).unwrap();
    frames(&mut app, 20, 10);
    frame(&mut app, 90);
    let report = finish(&mut app, 10).unwrap();
    assert_eq!(report.frame_ms.unwrap().worst, 10.0);
}

#[test]
fn the_scene_waits_until_it_is_loaded() {
    let mut app = app(500, 2_000).unwrap();
    app.insert_resource(StillLoading);
    frames(&mut app, 200, 10);
    assert_eq!(app.world().resource::<Steps>().0, 0);

    app.world_mut().remove_resource::<StillLoading>();
    frames(&mut app, 20, 10);
    assert!(app.world().resource::<Steps>().0 > 0);
}

#[test]
fn a_run_lasts_as_many_steps_at_any_frame_rate() {
    for milliseconds in [4, 10, 33] {
        let mut app = app(500, 2_000).unwrap();
        finish(&mut app, milliseconds).unwrap();
        let steps = app.world().resource::<Steps>().0;
        // 2.5 seconds at 64 steps a second. The last frame may run a few more.
        assert!((160..=163).contains(&steps), "{steps} steps at {milliseconds} ms");
    }
}

#[test]
fn the_measured_part_has_the_length_that_was_asked() {
    let report = finish(&mut app(500, 2_000).unwrap(), 10).unwrap();
    assert!((report.measured_s - 2.0).abs() < 0.03, "{} s", report.measured_s);
}

#[test]
fn a_run_without_a_renderer_measures_no_picture() {
    let report = finish(&mut app(500, 2_000).unwrap(), 10).unwrap();
    assert_eq!((report.triangles, report.draw_calls, report.graphics), (None, None, None));
}

#[test]
fn a_finished_run_stops_the_app() {
    let mut app = app(500, 2_000).unwrap();
    finish(&mut app, 10).unwrap();
    assert_eq!(app.should_exit(), Some(AppExit::Success));
}

#[test]
fn closing_the_game_early_is_an_error() {
    let mut app = app(500, 2_000).unwrap();
    frames(&mut app, 100, 10);
    app.world_mut().write_message(AppExit::Success);
    frame(&mut app, 10);
    assert!(app.should_exit().is_some_and(|exit| exit.is_error()));
}

#[test]
fn a_window_that_closes_at_the_end_of_a_frame_is_an_error() {
    let mut app = app(500, 2_000).unwrap();
    // As Bevy does when the last window closes.
    let close = |mut exits: MessageWriter<AppExit>| {
        exits.write(AppExit::Success);
    };
    app.add_systems(Last, close.in_set(ExitSystems));
    frame(&mut app, 10);
    assert!(app.should_exit().is_some_and(|exit| exit.is_error()));
}

#[test]
fn the_report_repeats_what_the_scene_says() {
    let mut app = app(500, 2_000).unwrap();
    app.insert_resource(Scene {
        name: "crossing".into(),
        notes: vec!["no traffic".into()],
        seed: Some(7),
        ..default()
    });
    let report = finish(&mut app, 10).unwrap();
    assert_eq!((report.scene.as_str(), report.seed), ("crossing", Some(7)));
    assert_eq!(report.notes, ["no traffic"]);
}

fn path(places: &[Vec3]) -> Option<u64> {
    let mut app = app(100, 200).ok()?;
    for place in places {
        app.world_mut().resource_mut::<Scene>().passes_through(*place);
    }
    finish(&mut app, 10)?.path
}

#[test]
fn the_same_places_in_the_same_order_give_the_same_path() {
    assert!(path(&[Vec3::X, Vec3::Y]).is_some());
    assert_eq!(path(&[Vec3::X, Vec3::Y]), path(&[Vec3::X, Vec3::Y]));
}

#[test]
fn another_order_gives_another_path() {
    assert_ne!(path(&[Vec3::X, Vec3::Y]), path(&[Vec3::Y, Vec3::X]));
}

/// Rides along the street, one place for each step.
fn ridden_path(milliseconds: u64) -> Option<u64> {
    let mut app = app(500, 2_000).ok()?;
    app.add_systems(FixedUpdate, |mut scene: ResMut<Scene>, mut place: Local<Vec3>| {
        *place += Vec3::X;
        scene.passes_through(*place);
    });
    finish(&mut app, milliseconds)?.path
}

#[test]
fn the_extra_steps_of_a_slow_last_frame_are_not_in_the_path() {
    let quick = ridden_path(7);
    assert!(quick.is_some());
    for milliseconds in [33, 60, 100] {
        assert_eq!(ridden_path(milliseconds), quick, "at {milliseconds} ms");
    }
}

#[test]
fn a_game_slowed_down_on_purpose_reports_it() {
    let options = BenchOptions {
        warm_up: Duration::from_millis(100),
        measured: Duration::from_millis(500),
        slow_by: Duration::from_millis(5),
        output: None,
        ..default()
    };
    let mut app = App::new();
    // The clock of the computer, not a known frame time: the delay itself is under test.
    app.add_plugins(MinimalPlugins).add_plugins(BenchPlugin::new(options).unwrap());
    app.finish();
    app.cleanup();
    while !app.world().contains_resource::<Finished>() {
        app.update();
    }
    let report = &app.world().resource::<Finished>().0;
    assert!(report.frame_ms.unwrap().median >= 5.0, "{:?}", report.frame_ms);
    assert_eq!(report.slowed_by_ms, 5.0);
}

#[test]
fn the_time_of_the_fixed_step_is_the_physics_time() {
    let mut app = app(100, 300).unwrap();
    app.add_systems(FixedUpdate, || std::thread::sleep(Duration::from_millis(2)));
    let physics_ms = finish(&mut app, 16).unwrap().physics_ms.unwrap();
    assert!(physics_ms.median >= 2.0, "{physics_ms:?}");
}
