//! The smallest size is always loaded.

use super::*;

#[test]
fn new_texture_asks_for_its_smallest_size() {
    let mut streams = streams(64 * MB);
    streams.add(A, 512);
    assert_eq!(streams.plan(0.0), [load(A, 64)]);
}

#[test]
fn smallest_size_is_asked_for_once() {
    let mut streams = streams(64 * MB);
    streams.add(A, 512);
    streams.plan(0.0);
    assert_eq!(streams.plan(0.1), []);
}

#[test]
fn smallest_size_goes_to_the_chip_once_loaded() {
    let mut streams = streams(64 * MB);
    streams.add(A, 512);
    streams.plan(0.0);
    streams.handle(loaded(A, 64), 0.1);
    assert_eq!(streams.plan(0.1), [upload(A, 64)]);
}

#[test]
fn smallest_size_is_shown_once_on_the_chip() {
    let mut streams = streams(64 * MB);
    streams.add(A, 512);
    streams.plan(0.0);
    streams.handle(loaded(A, 64), 0.1);
    streams.plan(0.1);
    streams.handle(uploaded(A, 64), 0.2);
    assert_eq!(streams.plan(0.2), [show(A, 64)]);
}

#[test]
fn nothing_is_shown_before_the_smallest_size_is_on_the_chip() {
    let mut streams = streams(64 * MB);
    streams.add(A, 512);
    streams.plan(0.0);
    assert_eq!(streams.shown(A), 0);
}

#[test]
fn nothing_bigger_is_asked_for_before_the_smallest_size_is_shown() {
    let mut streams = streams(64 * MB);
    streams.add(A, 512);
    streams.see(A, 400.0);
    assert_eq!(streams.plan(0.0), [load(A, 64)]);
}

#[test]
fn smallest_size_is_never_forgotten() {
    let mut streams = ready(64 * MB, 512);
    let commands = settle(&mut streams, &[(A, 400.0)], 1.0);
    assert!(!commands.contains(&forget(A, 64)), "{commands:?}");
}

#[test]
fn smallest_size_that_fails_is_asked_for_again_after_the_wait() {
    let mut streams = streams(64 * MB);
    streams.add(A, 512);
    streams.plan(0.0);
    streams.handle(Event::LoadFailed { texture: A, size: 64 }, 0.0);
    assert_eq!((streams.plan(29.0), streams.plan(31.0)), (vec![], vec![load(A, 64)]));
}

#[test]
fn textures_are_ready_when_a_smallest_size_cannot_load() {
    let mut streams = streams(64 * MB);
    streams.add(A, 512);
    streams.add(B, 512);
    streams.plan(0.0);
    streams.handle(Event::LoadFailed { texture: B, size: 64 }, 0.0);
    streams.handle(loaded(A, 64), 0.0);
    streams.plan(0.1);
    streams.handle(uploaded(A, 64), 0.1);
    streams.plan(0.2);
    assert_eq!((streams.is_ready(), streams.shown(B)), (true, 0));
}

#[test]
fn textures_stay_ready_while_a_failed_smallest_size_is_tried_again() {
    let mut streams = streams(64 * MB);
    streams.add(A, 512);
    streams.plan(0.0);
    streams.handle(Event::LoadFailed { texture: A, size: 64 }, 0.0);
    streams.plan(31.0);
    assert!(streams.is_ready());
}

#[test]
fn textures_are_ready_when_each_shows_its_smallest_size() {
    let mut streams = streams(64 * MB);
    streams.add(A, 512);
    streams.add(B, 512);
    let before = streams.is_ready();
    settle(&mut streams, &[], 0.0);
    assert_eq!((before, streams.is_ready()), (false, true));
}
