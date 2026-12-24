//! The settings and their stores.

use super::*;
use crate::adapters::MemoryStore;

#[test]
fn inverting_vertical_turns_up_into_down() {
    let inverted = LookSettings { invert_vertical: true, ..LookSettings::NORMAL };
    let mouse = step(
        Look::default(),
        LookInput { mouse: Vec2::new(0.0, -100.0), ..default() },
        inverted,
        true,
        FRAME,
    );
    assert!(close(mouse.pitch(), -100.0 * MOUSE_TURN), "pitch is {}", mouse.pitch());
    let stick = step(
        Look::default(),
        LookInput { stick: Vec2::new(0.0, 1.0), ..default() },
        inverted,
        true,
        0.1,
    );
    assert!(close(stick.pitch(), -STICK_TURN * 0.1), "pitch is {}", stick.pitch());
}

#[test]
fn the_speed_multiplies_the_turn_and_cycles() {
    let fast = LookSettings::NORMAL.with_speed(2.0);
    let turned = step(
        Look::default(),
        LookInput { mouse: Vec2::new(100.0, 0.0), ..default() },
        fast,
        true,
        FRAME,
    );
    assert!(close(turned.yaw(), 2.0 * 100.0 * MOUSE_TURN));
    let stick = step(
        Look::default(),
        LookInput { stick: Vec2::new(1.0, 0.0), ..default() },
        fast,
        true,
        0.1,
    );
    assert!(close(stick.yaw(), 2.0 * STICK_TURN * 0.1));

    assert_eq!(LookSettings::NORMAL.with_speed(-1.0).speed, SLOWEST_SPEED);
    assert_eq!(LookSettings::NORMAL.with_speed(99.0).speed, FASTEST_SPEED);
    assert_eq!(LookSettings::NORMAL.with_speed(f32::NAN).speed, 1.0);
    let mut settings = LookSettings::NORMAL;
    for speed in [1.5, 2.0, 0.5, 0.75, 1.0] {
        settings = settings.faster();
        assert_eq!(settings.speed, speed);
    }
    assert_eq!(LookSettings::NORMAL.with_speed(1.2).faster().speed, 1.5);
    assert_eq!(LookSettings::NORMAL.with_speed(99.0).faster().speed, 0.5);
}

#[test]
fn settings_are_written_and_read_back_as_text() {
    for settings in [
        LookSettings { speed: 1.5, invert_vertical: true },
        LookSettings { speed: 0.5, invert_vertical: false },
        LookSettings { speed: 2.0, invert_vertical: false },
    ] {
        assert_eq!(LookSettings::from_text(&settings.to_text()), Some(settings));
    }
    assert_eq!(
        LookSettings::from_text(" 1.25   true "),
        Some(LookSettings { speed: 1.25, invert_vertical: true })
    );
    assert_eq!(LookSettings::from_text("9.0 false").unwrap().speed, FASTEST_SPEED);
    assert_eq!(LookSettings::from_text("-3 true").unwrap().speed, SLOWEST_SPEED);
    for bad in
        ["", "1.5", "1.5 yes", "true 1.5", "fast false", "1.5 true extra", "NaN false", "inf true"]
    {
        assert_eq!(LookSettings::from_text(bad), None, "{bad:?} was read");
    }
}

/// The settings of a game that starts with this saved text.
fn at_start(text: &str) -> LookSettings {
    let store = MemoryStore::default();
    store.save(text).unwrap();
    let mut app = App::new();
    app.add_plugins(LookPlugin::new(store));
    *app.world().resource::<LookSettings>()
}

#[test]
fn a_start_reads_the_saved_text_and_ignores_a_corrupt_one() {
    assert_eq!(at_start("1.5 true"), LookSettings { speed: 1.5, invert_vertical: true });
    assert_eq!(at_start("9 true"), LookSettings { speed: FASTEST_SPEED, invert_vertical: true });
    assert_eq!(at_start("not settings"), LookSettings::NORMAL);
}
