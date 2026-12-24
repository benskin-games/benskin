//! Limits that change while textures are on screen.

use super::*;

fn with_budget(streams: &mut Streams, memory_budget: usize) {
    streams.set_settings(Settings { memory_budget, ..*streams.settings() });
}

#[test]
fn texture_grows_when_the_budget_grows() {
    let mut streams = ready(chain(64) + chain(128), 512);
    settle(&mut streams, &[(A, 400.0)], 1.0);
    let before = streams.shown(A);
    with_budget(&mut streams, 64 * MB);
    settle(&mut streams, &[(A, 400.0)], 2.0);
    assert_eq!((before < 512, streams.shown(A)), (true, 512));
}

#[test]
fn textures_shrink_into_a_smaller_budget_and_stay_on_screen() {
    let mut streams = streams(64 * MB);
    streams.add(A, 1024);
    streams.add(B, 1024);
    let needs = [(A, 900.0), (B, 800.0)];
    settle(&mut streams, &[], 0.0);
    settle(&mut streams, &needs, 1.0);
    let budget = 2 * chain(64) + chain(512) + chain(512);
    with_budget(&mut streams, budget);
    settle(&mut streams, &needs, 2.0);
    assert!(streams.memory() <= budget, "{} of {budget} bytes", streams.memory());
    assert!(streams.shown(A) >= 64 && streams.shown(B) >= 64);
}

#[test]
fn sharper_setting_asks_for_a_bigger_size() {
    let mut streams = ready(64 * MB, 1024);
    let blurred = Settings { texels_per_pixel: 0.5, ..*streams.settings() };
    let sharp = *streams.settings();
    streams.set_settings(blurred);
    settle(&mut streams, &[(A, 500.0)], 1.0);
    let before = streams.shown(A);
    streams.set_settings(sharp);
    settle(&mut streams, &[(A, 500.0)], 2.0);
    assert!(streams.shown(A) > before, "{before} and {}", streams.shown(A));
}

#[test]
fn smallest_size_never_changes() {
    let mut streams = ready(64 * MB, 512);
    streams.set_settings(Settings { smallest: 128, ..Settings::default() });
    assert_eq!(streams.settings().smallest, 64);
}
