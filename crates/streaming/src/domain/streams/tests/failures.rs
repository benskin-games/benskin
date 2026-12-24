//! A file or an upload that fails.

use super::*;

fn with_a_failed_512() -> Streams {
    let mut streams = ready(64 * MB, 2048);
    streams.see(A, 400.0);
    streams.plan(1.0);
    streams.handle(loaded(A, 128), 1.0);
    streams.handle(loaded(A, 256), 1.0);
    streams.handle(Event::LoadFailed { texture: A, size: 512 }, 1.0);
    streams
}

#[test]
fn size_that_fails_to_load_leaves_the_size_under_it() {
    let mut streams = with_a_failed_512();
    streams.see(A, 400.0);
    assert_eq!(streams.plan(1.1).first(), Some(&upload(A, 256)));
}

#[test]
fn size_that_failed_is_not_asked_for_again_too_soon() {
    let mut streams = with_a_failed_512();
    let commands = settle(&mut streams, &[(A, 400.0)], 20.0);
    assert!(!commands.contains(&load(A, 512)), "{commands:?}");
}

#[test]
fn size_that_failed_is_asked_for_again_after_the_wait() {
    let mut streams = with_a_failed_512();
    settle(&mut streams, &[(A, 400.0)], 20.0);
    let commands = settle(&mut streams, &[(A, 400.0)], 32.0);
    assert!(commands.contains(&load(A, 512)), "{commands:?}");
}

#[test]
fn size_over_one_that_failed_is_not_asked_for() {
    let mut streams = with_a_failed_512();
    let commands = settle(&mut streams, &[(A, 1500.0)], 20.0);
    assert!(!commands.contains(&load(A, 1024)), "{commands:?}");
}

/// A texture at 512 px that needs 256 px, whose 128 px file has just failed.
fn with_a_failed_128_under_a_shown_512() -> Streams {
    let mut streams = ready(64 * MB, 2048);
    settle(&mut streams, &[(A, 400.0)], 1.0);
    streams.see(A, 170.0);
    streams.plan(2.0);
    streams.handle(Event::LoadFailed { texture: A, size: 128 }, 2.0);
    streams.handle(loaded(A, 256), 2.0);
    streams
}

#[test]
fn small_file_that_fails_leaves_the_big_size_on_screen() {
    let mut streams = with_a_failed_128_under_a_shown_512();
    settle(&mut streams, &[(A, 170.0)], 3.0);
    assert_eq!(streams.shown(A), 512);
}

#[test]
fn big_size_stays_when_the_texture_is_close_again_after_a_small_file_failed() {
    let mut streams = with_a_failed_128_under_a_shown_512();
    settle(&mut streams, &[(A, 170.0)], 3.0);
    let commands = settle(&mut streams, &[(A, 400.0)], 4.0);
    assert_eq!((streams.shown(A), commands), (512, vec![]));
}

#[test]
fn small_file_that_failed_is_not_asked_for_again_too_soon() {
    let mut streams = with_a_failed_128_under_a_shown_512();
    let commands = settle(&mut streams, &[(A, 170.0)], 3.0);
    assert!(!commands.contains(&load(A, 128)), "{commands:?}");
}

#[test]
fn far_texture_still_falls_to_the_smallest_size_after_a_small_file_failed() {
    let mut streams = with_a_failed_128_under_a_shown_512();
    settle(&mut streams, &[(A, 10.0)], 3.0);
    assert_eq!(streams.shown(A), 64);
}

/// `A` shows 512 px and its 128 px file has failed. Then `B` needs the memory, so the
/// plan grants `A` only 256 px, which cannot be made without that file.
#[test]
fn size_that_needs_a_failed_file_gives_way_to_the_smallest_when_memory_is_short() {
    // Room for one texture at 512 px, one at 256 px, and one change.
    let mut streams = streams(2 * chain(64) + chain(512) + chain(256) + chain(256));
    streams.add(A, 512);
    streams.add(B, 512);
    settle(&mut streams, &[(A, 400.0)], 1.0);
    streams.see(A, 170.0);
    streams.plan(2.0);
    streams.handle(Event::LoadFailed { texture: A, size: 128 }, 2.0);
    streams.handle(loaded(A, 256), 2.0);
    let commands = settle(&mut streams, &[(A, 400.0), (B, 1000.0)], 3.0);
    assert_eq!(
        (streams.shown(A), streams.shown(B), commands.contains(&load(A, 128))),
        (64, 512, false),
        "{commands:?}"
    );
}

#[test]
fn file_nobody_asked_for_does_not_count_as_loaded() {
    let mut streams = ready(64 * MB, 2048);
    streams.handle(loaded(A, 128), 1.0);
    streams.handle(loaded(A, 256), 1.0);
    streams.see(A, 200.0);
    assert_eq!(streams.plan(1.1), [load(A, 128), load(A, 256)]);
}

#[test]
fn texture_the_chip_refuses_leaves_the_size_on_screen() {
    let mut streams = ready(64 * MB, 2048);
    streams.see(A, 400.0);
    streams.plan(1.0);
    for size in [128, 256, 512] {
        streams.handle(loaded(A, size), 1.0);
    }
    streams.see(A, 400.0);
    streams.plan(1.1);
    streams.handle(Event::UploadFailed { texture: A, size: 512 }, 1.2);
    streams.see(A, 400.0);
    streams.plan(1.2);
    assert_eq!(streams.shown(A), 64);
}

#[test]
fn memory_of_a_refused_texture_comes_back() {
    let mut streams = ready(64 * MB, 512);
    streams.see(A, 400.0);
    streams.plan(1.0);
    for size in [128, 256, 512] {
        streams.handle(loaded(A, size), 1.0);
    }
    streams.see(A, 400.0);
    streams.plan(1.1);
    streams.handle(Event::UploadFailed { texture: A, size: 512 }, 1.2);
    assert_eq!(streams.memory(), chain(64));
}

#[test]
fn event_for_an_unknown_texture_is_ignored() {
    let mut streams = ready(64 * MB, 512);
    streams.handle(uploaded(B, 512), 1.0);
    assert_eq!(streams.plan(1.0), []);
}

#[test]
fn upload_of_another_size_than_the_one_awaited_is_ignored() {
    let mut streams = ready(64 * MB, 2048);
    streams.see(A, 200.0);
    streams.plan(1.0);
    streams.handle(loaded(A, 128), 1.0);
    streams.handle(loaded(A, 256), 1.0);
    streams.see(A, 200.0);
    streams.plan(1.1);
    streams.handle(uploaded(A, 1024), 1.2);
    assert_eq!(streams.shown(A), 64);
}

#[test]
fn upload_that_ends_while_the_files_still_load_is_ignored() {
    let mut streams = ready(64 * MB, 2048);
    streams.see(A, 200.0);
    streams.plan(1.0);
    streams.handle(uploaded(A, 256), 1.1);
    assert_eq!(streams.shown(A), 64);
}

#[test]
fn upload_nobody_waits_for_is_ignored() {
    let mut streams = ready(64 * MB, 512);
    streams.handle(uploaded(A, 512), 1.0);
    assert_eq!(streams.shown(A), 64);
}
