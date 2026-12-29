//! Checks the ride of the bench without a window.

use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};

use benskin::{
    SimulationPlugin, bench::RidePlugin, bike::Bike, bike_view::BikeViewPlugin,
    props::PropsViewPlugin, street,
};
use benskin_bench::{BenchOptions, BenchPlugin, Finished, Report, StillLoading};
use benskin_sim::map::{Map, PlaceKind};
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
    ride_with(RidePlugin { seed, ..default() }, seconds, frame_ms)
}

fn ride_with(plugin: RidePlugin, seconds: u64, frame_ms: u64) -> Result<Ride> {
    let options = BenchOptions {
        warm_up: Duration::from_secs(1),
        measured: Duration::from_secs(seconds),
        output: None,
        ..default()
    };
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin, plugin))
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
    // Two bumps and the holes of an old street slow the bike.
    assert!(metres > 1_150.0, "the bike only rode {metres} m");
}

/// The market once moved on the map, and the ride stayed behind, stuck in a stall.
#[test]
fn the_ride_in_the_market_goes_past_its_middle_again_and_again() {
    let plugin = RidePlugin { in_the_market: true, ..default() };
    let places = ride_with(plugin, 60, 60).unwrap().places;
    let map = Map::first(street::SEED);
    let market = map.places.iter().find(|it| it.kind == PlaceKind::Market).unwrap();
    let near = |place: &Vec3| place.xz().distance(market.at.into()) < 8.0;
    let passes = places.windows(2).filter(|pair| !near(&pair[0]) && near(&pair[1])).count();
    assert!(passes >= 3, "the bike passed the middle of the market {passes} times");
    let metres: f32 = places.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    assert!(metres > 300.0, "the bike only rode {metres} m");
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
        BikeViewPlugin,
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
        let models: Vec<_> = world.query::<&WorldAssetRoot>().iter(world).cloned().collect();
        assert_eq!(models.len(), 2, "the bike and the wooden bench");
        let assets = world.resource::<AssetServer>();
        let loaded = models.iter().all(|model| assets.is_loaded_with_dependencies(model.id()));
        assert_eq!(world.contains_resource::<StillLoading>(), !loaded);
        if loaded {
            break;
        }
        waited = true;
        assert!(start.elapsed() < Duration::from_secs(60), "the models never load");
    }
    assert!(waited, "the test saw no model that was still loading");
}

/// Each new part of the picture must also be in the bench, or its cost is not measured.
#[test]
fn the_bench_shows_everything_that_the_game_shows() {
    let shown = |source: &str| -> BTreeSet<String> {
        source
            .split(|letter: char| !letter.is_alphanumeric())
            .filter(|word| word.ends_with("ViewPlugin"))
            .map(String::from)
            .collect()
    };
    // The app's plugin list lives in `add_game_plugins` (lib.rs); all three files are read so
    // that moving a plugin among them cannot blind this check.
    let game: BTreeSet<String> = [
        include_str!("../src/main.rs"),
        include_str!("../src/app.rs"),
        include_str!("../src/lib.rs"),
    ]
    .into_iter()
    .flat_map(&shown)
    .collect();
    assert!(!game.is_empty());
    assert_eq!(shown(include_str!("../src/bin/bench.rs")), game);
}

/// The game keeps the work before each picture on one thread, so the bench must too, or it measures
/// something else.
#[test]
fn the_bench_runs_its_frames_as_the_game_does() {
    for source in [include_str!("../src/lib.rs"), include_str!("../src/bin/bench.rs")] {
        assert!(source.contains("run_frames_on_one_thread("));
    }
}
