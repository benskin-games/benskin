//! A texture that is removed.

use super::*;

#[test]
fn removed_texture_frees_its_files_and_its_place_on_the_chip() {
    let mut streams = ready(64 * MB, 2048);
    streams.see(A, 200.0);
    streams.plan(1.0);
    streams.handle(loaded(A, 128), 1.0);
    streams.remove(A);
    assert_eq!(
        streams.plan(1.1),
        [Command::Remove { texture: A }, forget(A, 64), forget(A, 128), forget(A, 256)]
    );
}

#[test]
fn removed_texture_takes_no_memory() {
    let mut streams = ready(64 * MB, 2048);
    settle(&mut streams, &[(A, 900.0)], 1.0);
    streams.remove(A);
    assert_eq!(streams.memory(), 0);
}

#[test]
fn adding_a_texture_twice_keeps_what_it_shows() {
    let mut streams = ready(64 * MB, 2048);
    streams.add(A, 2048);
    assert_eq!(streams.shown(A), 64);
}
