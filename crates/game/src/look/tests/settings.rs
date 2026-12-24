//! The settings and their stores.

use super::*;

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

#[test]
fn the_file_store_saves_reads_and_refuses_corrupt_text() {
    let folder = std::env::temp_dir().join(format!("benskin-look-test-{}", std::process::id()));
    let path = folder.join("nested").join("look.txt");
    let store = FileLookStore::new(path.clone());
    assert_eq!(store.load(), None);

    let first = LookSettings { speed: 1.5, invert_vertical: true };
    store.save(first).unwrap();
    assert_eq!(FileLookStore::new(path.clone()).load(), Some(first));

    let second = LookSettings { speed: 2.0, invert_vertical: false };
    store.save(second).unwrap();
    assert_eq!(store.load(), Some(second));

    fs::write(&path, "not settings").unwrap();
    assert_eq!(store.load(), None);

    fs::write(&path, "9 true").unwrap();
    assert_eq!(store.load(), Some(LookSettings { speed: FASTEST_SPEED, invert_vertical: true }));

    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn the_memory_store_shares_what_it_saves() {
    let store = MemoryLookStore::default();
    let same = store.clone();
    assert_eq!(store.load(), None);
    let saved = LookSettings { speed: 0.75, invert_vertical: true };
    store.save(saved).unwrap();
    assert_eq!(same.load(), Some(saved));
}
