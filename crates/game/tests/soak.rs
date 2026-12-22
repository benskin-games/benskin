//! A short soak, so that every check rides in CI too.

use benskin::soak::{Bot, FRAMES_PER_HOUR, STUCK_FRAMES, Watch, growth_problems, ride};
use bevy::prelude::Transform;

fn still_bike() -> Transform {
    Transform::from_xyz(0.0, 0.5, 0.0)
}

#[test]
fn the_bot_replays_from_its_seed() {
    let mut first = Bot::new(42);
    let mut second = Bot::new(42);
    let mut other = Bot::new(43);
    let mut two_seeds_differ = false;
    for _ in 0..500 {
        let controls = first.controls(&still_bike());
        assert_eq!(controls, second.controls(&still_bike()));
        two_seeds_differ |= controls != other.controls(&still_bike());
    }
    assert!(two_seeds_differ, "two seeds gave the same ride");
}

#[test]
fn a_minute_of_riding_finds_nothing() {
    let report = ride(7, FRAMES_PER_HOUR / 60);
    assert!(report.clean(), "{:?}", report.problems);
}

#[test]
fn the_stuck_check_fires_on_a_still_bike() {
    let mut watch = Watch::new(still_bike().translation);
    for frame in 0..=STUCK_FRAMES + 1 {
        watch.sample(frame, Some(still_bike().translation), 1.0);
    }
    assert!(
        watch.problems.iter().any(|problem| problem.contains("did not move")),
        "{:?}",
        watch.problems
    );
}

#[test]
fn the_fall_check_fires_below_the_ground() {
    let mut watch = Watch::new(still_bike().translation);
    watch.sample(0, Some(bevy::prelude::Vec3::new(0.0, -6.0, 0.0)), 0.0);
    assert_eq!(watch.problems.len(), 1);
    assert!(watch.problems[0].contains("fell under the ground"));
}

#[test]
fn the_growth_check_fires_on_memory_growth() {
    let problems =
        growth_problems(&[(0, 100_000_000), (1, 101_000_000), (2, 130_000_000)], &[(0, 5)]);
    assert_eq!(problems.len(), 1);
    assert!(problems[0].contains("memory grew"), "{}", problems[0]);
}

#[test]
fn steady_samples_are_no_problem() {
    assert!(growth_problems(&[(0, 100), (1, 101)], &[(0, 5), (1, 6)]).is_empty());
}

#[test]
fn the_warm_up_is_no_problem() {
    // The engine allocates during the first hour; only growth after it counts.
    assert!(growth_problems(&[(0, 25_000_000), (1, 42_000_000)], &[(0, 5)]).is_empty());
}

#[test]
fn a_plateau_is_no_problem() {
    // What the eight-hour ride measured: about a megabyte of allocator caches, then flat.
    let memory = [(0, 25_000_000), (1, 33_700_000), (5, 35_100_000), (7, 34_800_000)];
    assert!(growth_problems(&memory, &[(0, 256), (7, 256)]).is_empty());
}
