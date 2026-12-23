//! Checks the ride of the bench without a window.

use std::time::{Duration, Instant};

use benskin::{SimulationPlugin, bench::RidePlugin, bike::Bike, props::PropsViewPlugin, street};
use benskin_bench::{BenchOptions, BenchPlugin, Finished, Report, StillLoading};
use bevy::{
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::WinitPlugin,
};

/// Where the bike was after each frame of a ride of `seconds`.
struct Ride {
    places: Vec<Vec3>,
    report: Report,
}

fn ride(seed: u64, seconds: u64, frame_ms: u64) -> Result<Ride> {
    let options = BenchOptions {
        warm_up: Duration::from_secs(1),
        measured: Duration::from_secs(seconds),
        output: None,
        ..default()
    };
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, RidePlugin { seed }))
        .add_plugins(BenchPlugin::new(options)?)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(frame_ms)));
    app.finish();
    app.cleanup();

    let mut places = Vec::new();
    loop {
        app.update();
        let world = app.world_mut();
        let bike = world.query_filtered::<&Transform, With<Bike>>().single(world)?;
        places.push(bike.translation);
        if let Some(finished) = world.get_resource::<Finished>() {
            return Ok(Ride { places, report: finished.0.clone() });
        }
        assert!(places.len() < 1_000_000, "the ride never ends");
    }
}

#[test]
fn the_same_seed_rides_the_same_way_at_any_frame_rate() {
    // More than three steps in each frame: the rider must see where each of them ends.
    let slow = ride(16, 15, 50).unwrap().report.path;
    let fast = ride(16, 15, 7).unwrap().report.path;
    assert!(slow.is_some());
    assert_eq!(slow, fast);
}

#[test]
fn another_seed_rides_another_way() {
    assert_ne!(ride(16, 10, 16).unwrap().report.path, ride(17, 10, 16).unwrap().report.path);
}

#[test]
fn two_minutes_cover_the_whole_street_both_ways_without_leaving_it() {
    let places = ride(16, 120, 60).unwrap().places;
    let far = places.iter().position(|place| place.z < -260.0);
    let back = far.and_then(|far| places[far..].iter().position(|place| place.z > -30.0));
    assert!(back.is_some(), "the bike did not reach the end and come back");

    let edge = Vec2::new(street::WIDTH / 2.0, street::HALF_LENGTH);
    let outside = places.iter().find(|place| place.xz().abs().cmpgt(edge).any());
    assert_eq!(outside, None);

    let metres: f32 = places.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    assert!(metres > 1_200.0, "the bike only rode {metres} m");
}

#[test]
fn the_report_says_that_nobody_chases_the_bike() {
    let report = ride(16, 1, 16).unwrap().report;
    assert!(report.notes.iter().any(|note| note.contains("no chase")), "{:?}", report.notes);
}

#[test]
fn a_store_build_does_not_contain_the_bench() {
    let manifest = include_str!("../Cargo.toml");
    let default = manifest.lines().find(|line| line.starts_with("default ="));
    assert!(default.is_none_or(|features| !features.contains("bench")), "{default:?}");
}

#[test]
fn the_ride_starts_only_when_the_models_are_loaded() {
    let mut app = App::new();
    let no_graphics = WgpuSettings { backends: None, ..default() };
    app.add_plugins((
        DefaultPlugins
            .set(RenderPlugin { render_creation: no_graphics.into(), ..default() })
            .disable::<WinitPlugin>()
            .disable::<LogPlugin>(),
        SimulationPlugin,
        PropsViewPlugin,
        RidePlugin::default(),
        BenchPlugin::new(BenchOptions::default()).unwrap(),
    ));
    app.finish();
    app.cleanup();

    let start = Instant::now();
    let mut waited = false;
    loop {
        app.update();
        let world = app.world_mut();
        let model = world.query::<&WorldAssetRoot>().single(world).unwrap().id();
        let loaded = world.resource::<AssetServer>().is_loaded_with_dependencies(model);
        assert_eq!(world.contains_resource::<StillLoading>(), !loaded);
        if loaded {
            break;
        }
        waited = true;
        assert!(start.elapsed() < Duration::from_secs(20), "the models never load");
    }
    assert!(waited, "the test saw no model that was still loading");
}
