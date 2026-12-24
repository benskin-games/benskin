//! A far texture gives its bigger size back.

use super::*;

#[test]
fn far_texture_goes_back_to_its_smallest_size_at_once() {
    let mut streams = ready(64 * MB, 2048);
    settle(&mut streams, &[(A, 900.0)], 1.0);
    streams.see(A, 20.0);
    assert_eq!(streams.plan(2.0), [show(A, 64)]);
}

#[test]
fn memory_comes_back_when_the_texture_is_far() {
    let mut streams = ready(64 * MB, 2048);
    settle(&mut streams, &[(A, 900.0)], 1.0);
    settle(&mut streams, &[(A, 20.0)], 2.0);
    assert_eq!(streams.memory(), chain(64));
}

#[test]
fn texture_that_moves_away_a_little_loads_a_middle_size() {
    let mut streams = ready(64 * MB, 2048);
    settle(&mut streams, &[(A, 900.0)], 1.0);
    streams.see(A, 150.0);
    assert_eq!(streams.plan(2.0), [load(A, 128), load(A, 256)]);
}

#[test]
fn texture_that_moves_away_a_little_ends_at_the_middle_size() {
    let mut streams = ready(64 * MB, 2048);
    settle(&mut streams, &[(A, 900.0)], 1.0);
    settle(&mut streams, &[(A, 300.0)], 2.0);
    assert_eq!(streams.shown(A), 512);
}

#[test]
fn memory_of_the_big_size_comes_back_at_the_middle_size() {
    let mut streams = ready(64 * MB, 2048);
    settle(&mut streams, &[(A, 900.0)], 1.0);
    settle(&mut streams, &[(A, 300.0)], 2.0);
    assert_eq!(streams.memory(), chain(64) + chain(512));
}

#[test]
fn need_that_does_not_change_sends_nothing_more() {
    let mut streams = ready(64 * MB, 2048);
    settle(&mut streams, &[(A, 900.0)], 1.0);
    settle(&mut streams, &[(A, 300.0)], 2.0);
    streams.see(A, 300.0);
    assert_eq!(streams.plan(3.0), []);
}

#[test]
fn shrinking_texture_frees_room_for_a_growing_one_in_the_same_plan() {
    // Room for one texture at 2048 px, and for one change.
    let mut streams = streams(2 * chain(64) + chain(2048) + chain(1024));
    streams.add(A, 2048);
    streams.add(B, 2048);
    settle(&mut streams, &[(A, 1900.0)], 1.0);
    streams.see(A, 10.0);
    streams.see(B, 1900.0);
    let commands = streams.plan(2.0);
    assert!(commands.contains(&load(B, 128)), "{commands:?}");
}

#[test]
fn big_size_stays_on_screen_until_the_middle_size_is_on_the_chip() {
    let mut streams = ready(64 * MB, 2048);
    settle(&mut streams, &[(A, 900.0)], 1.0);
    streams.see(A, 150.0);
    streams.plan(2.0);
    assert_eq!(streams.shown(A), 1024);
}

/// Room is kept for one texture to hold two sizes while it changes. A second one that
/// shrinks in the same frame has no room for that.
#[test]
fn middle_size_without_room_falls_to_the_smallest_at_once() {
    let mut streams = streams(2 * chain(64) + 2 * chain(2048) + chain(1024));
    streams.add(A, 2048);
    streams.add(B, 2048);
    settle(&mut streams, &[(A, 1900.0), (B, 1900.0)], 1.0);
    streams.see(A, 600.0);
    streams.see(B, 600.0);
    assert_eq!(
        (streams.shown(A), streams.shown(B), streams.plan(2.0)),
        (2048, 2048, vec![load(A, 128), load(A, 256), load(A, 512), load(A, 1024), show(B, 64)])
    );
}

#[test]
fn need_that_crosses_a_limit_back_and_forth_changes_the_size_once() {
    let mut streams = ready(64 * MB, 2048);
    settle(&mut streams, &[(A, 250.0)], 0.0);
    let mut shows = 0;
    for step in 0..40 {
        let pixels = if step % 2 == 0 { 250.0 } else { 262.0 };
        let commands = settle(&mut streams, &[(A, pixels)], f64::from(step));
        shows += commands.iter().filter(|command| matches!(command, Command::Show { .. })).count();
    }
    assert_eq!((streams.shown(A), shows), (512, 1));
}
