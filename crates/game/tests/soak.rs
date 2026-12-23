//! A short soak, so that every check rides in CI too.

use std::process::ExitCode;

use benskin::soak::{
    Bot, FRAMES_PER_HOUR, Report, STUCK_FRAMES, Watch, exit_code, growth_problems,
    memory_from_status, memory_note, ride,
};
use bevy::prelude::{Transform, Vec3};

fn still_bike() -> Transform {
    Transform::from_xyz(0.0, 0.5, 0.0)
}

fn report(problems: Vec<String>) -> Report {
    Report { seed: 1, frames: 1, memory: Vec::new(), entities: Vec::new(), lost: false, problems }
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
fn the_bot_backs_away_from_what_holds_it_but_the_stuck_check_still_counts() {
    let mut bot = Bot::new(1);
    let mut watch = Watch::new(still_bike().translation);
    let mut backs_away = false;
    for frame in 0..=2 * STUCK_FRAMES {
        let controls = bot.controls(&still_bike());
        backs_away |= controls.throttle < 0.0;
        watch.sample(frame, Some(still_bike().translation), controls.throttle);
    }
    assert!(backs_away, "the bot only pushes forward");
    assert!(!watch.problems.is_empty(), "a bike that never moves is no problem");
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

#[test]
fn an_hour_is_225000_frames_of_16_ms() {
    // One hour is 3600 seconds, at the 16 ms fixed step of the simulation.
    assert_eq!(FRAMES_PER_HOUR, 3_600_000 / 16);
}

#[test]
fn the_ride_reports_the_bot_of_its_seed() {
    // The report's seed comes from the bot that rode, so a constant bot shows here.
    for seed in [1, 2, 3] {
        assert_eq!(ride(seed, 0).seed, seed);
    }
}

#[test]
fn the_problems_of_the_watch_reach_the_report() {
    let mut watch = Watch::new(Vec3::ZERO);
    watch.sample(0, Some(Vec3::new(0.0, -6.0, 0.0)), 0.0);
    let report = Report::from_ride(1, 1, watch, Vec::new(), Vec::new());
    assert!(report.lost, "a lost bike stays lost in the report");
    assert_eq!(report.problems.len(), 1);
    assert!(report.problems[0].contains("fell under the ground"));
}

#[test]
fn a_ride_with_a_problem_fails_its_exit_code() {
    assert_eq!(exit_code(&report(vec!["a problem".to_owned()])), ExitCode::FAILURE);
}

#[test]
fn a_clean_ride_succeeds() {
    assert_eq!(exit_code(&report(Vec::new())), ExitCode::SUCCESS);
}

#[test]
fn a_bike_still_for_700_frames_is_stuck() {
    let mut watch = Watch::new(Vec3::ZERO);
    for frame in 0..=700 {
        watch.sample(frame, Some(Vec3::ZERO), 1.0);
    }
    assert!(
        watch.problems.iter().any(|problem| problem.contains("did not move")),
        "{:?}",
        watch.problems
    );
}

#[test]
fn a_bike_shaking_by_a_millimetre_goes_nowhere() {
    let mut watch = Watch::new(Vec3::ZERO);
    for frame in 0..=700 {
        let x = if frame % 2 == 0 { 0.0 } else { 0.001 };
        watch.sample(frame, Some(Vec3::new(x, 0.0, 0.0)), 1.0);
    }
    assert!(
        watch.problems.iter().any(|problem| problem.contains("did not move")),
        "{:?}",
        watch.problems
    );
}

#[test]
fn a_bike_removed_from_the_world_is_a_problem() {
    let mut watch = Watch::new(Vec3::ZERO);
    watch.sample(0, None, 0.0);
    assert!(watch.lost);
    assert_eq!(watch.problems.len(), 1);
    assert!(watch.problems[0].contains("left the world"));
}

#[test]
fn an_entity_growth_of_150_fires_the_limit() {
    let problems = growth_problems(&[], &[(0, 100), (2, 250)]);
    assert_eq!(problems.len(), 1);
    assert!(problems[0].contains("entities grew"), "{}", problems[0]);
}

#[test]
fn memory_is_read_in_bytes() {
    let status = "Name:\tsoak\nVmRSS:\t   2048 kB\nThreads:\t1\n";
    assert_eq!(memory_from_status(status), Some(2_097_152));
}

#[test]
fn a_short_ride_says_memory_is_not_judged() {
    // Growth counts from the second sample: one or two hours cannot show it.
    assert!(memory_note(1).is_some());
    assert!(memory_note(2).is_some());
    assert!(memory_note(3).is_none());
    assert!(memory_note(8).is_none());
}
