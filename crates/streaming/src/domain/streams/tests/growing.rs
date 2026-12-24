//! A close texture gets a bigger size.

use super::*;

#[test]
fn close_texture_asks_for_every_size_it_lacks() {
    let mut streams = ready(64 * MB, 2048);
    streams.see(A, 400.0);
    assert_eq!(streams.plan(1.0), [load(A, 128), load(A, 256), load(A, 512)]);
}

#[test]
fn texture_never_asks_for_more_than_its_largest_size() {
    let mut streams = ready(64 * MB, 256);
    streams.see(A, 4000.0);
    assert_eq!(streams.plan(1.0), [load(A, 128), load(A, 256)]);
}

#[test]
fn nothing_goes_to_the_chip_while_a_size_is_missing() {
    let mut streams = ready(64 * MB, 2048);
    streams.see(A, 400.0);
    streams.plan(1.0);
    streams.handle(loaded(A, 128), 1.1);
    streams.handle(loaded(A, 512), 1.1);
    streams.see(A, 400.0);
    assert_eq!(streams.plan(1.1), []);
}

#[test]
fn texture_goes_to_the_chip_when_every_size_is_loaded() {
    let mut streams = ready(64 * MB, 2048);
    streams.see(A, 400.0);
    streams.plan(1.0);
    for size in [128, 256, 512] {
        streams.handle(loaded(A, size), 1.1);
    }
    streams.see(A, 400.0);
    assert_eq!(streams.plan(1.1).first(), Some(&upload(A, 512)));
}

#[test]
fn files_are_forgotten_once_the_chip_has_them() {
    let mut streams = ready(64 * MB, 2048);
    let commands = settle(&mut streams, &[(A, 400.0)], 1.0);
    let after_upload: Vec<Command> =
        commands.into_iter().skip_while(|&command| command != upload(A, 512)).collect();
    assert_eq!(
        after_upload,
        [upload(A, 512), forget(A, 128), forget(A, 256), forget(A, 512), show(A, 512)]
    );
}

#[test]
fn small_size_stays_on_screen_until_the_big_one_is_on_the_chip() {
    let mut streams = ready(64 * MB, 2048);
    streams.see(A, 400.0);
    streams.plan(1.0);
    for size in [128, 256, 512] {
        streams.handle(loaded(A, size), 1.1);
    }
    streams.see(A, 400.0);
    streams.plan(1.1);
    assert_eq!(streams.shown(A), 64);
}

#[test]
fn big_size_is_on_screen_once_on_the_chip() {
    let mut streams = ready(64 * MB, 2048);
    settle(&mut streams, &[(A, 400.0)], 1.0);
    assert_eq!(streams.shown(A), 512);
}

#[test]
fn need_that_rises_while_loading_asks_only_for_what_is_new() {
    let mut streams = ready(64 * MB, 2048);
    streams.see(A, 200.0);
    streams.plan(1.0);
    streams.see(A, 900.0);
    assert_eq!(streams.plan(1.1), [load(A, 512), load(A, 1024)]);
}

#[test]
fn need_that_falls_while_loading_forgets_what_is_too_big() {
    let mut streams = ready(64 * MB, 2048);
    streams.see(A, 900.0);
    streams.plan(1.0);
    streams.see(A, 80.0);
    assert_eq!(streams.plan(1.1), [forget(A, 256), forget(A, 512), forget(A, 1024)]);
}

#[test]
fn need_that_goes_away_while_loading_forgets_everything_bigger() {
    let mut streams = ready(64 * MB, 2048);
    streams.see(A, 200.0);
    streams.plan(1.0);
    assert_eq!(streams.plan(1.1), [forget(A, 128), forget(A, 256)]);
}

#[test]
fn texture_on_its_way_to_the_chip_is_not_changed() {
    let mut streams = ready(64 * MB, 2048);
    streams.see(A, 200.0);
    streams.plan(1.0);
    streams.handle(loaded(A, 128), 1.1);
    streams.handle(loaded(A, 256), 1.1);
    streams.see(A, 200.0);
    streams.plan(1.1);
    streams.see(A, 900.0);
    assert_eq!(streams.plan(1.2), []);
}

#[test]
fn next_size_follows_once_the_first_is_shown() {
    let mut streams = ready(64 * MB, 2048);
    settle(&mut streams, &[(A, 200.0)], 1.0);
    streams.see(A, 900.0);
    assert_eq!(streams.plan(2.0), [load(A, 128), load(A, 256), load(A, 512), load(A, 1024)]);
}

#[test]
fn largest_note_of_the_frame_counts() {
    let mut streams = ready(64 * MB, 2048);
    streams.see(A, 400.0);
    streams.see(A, 100.0);
    assert_eq!(streams.plan(1.0).last(), Some(&load(A, 512)));
}

#[test]
fn need_is_forgotten_after_each_plan() {
    let mut streams = ready(64 * MB, 2048);
    settle(&mut streams, &[(A, 400.0)], 1.0);
    assert_eq!(streams.plan(2.0), [show(A, 64)]);
}
