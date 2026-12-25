//! The page itself: cameras, keys, graphics and volumes.

use super::*;

#[test]
fn a_finger_opens_the_page_changes_the_camera_and_goes_back_to_the_ride() {
    let mut app = new_app();
    press(&mut app, Press::Open);
    assert!(page_open(&app));
    frames(&mut app, 2);
    press(&mut app, Press::Change { row: 0, forward: true });
    assert_eq!(mode(&app), CameraMode::CloseUp);
    press(&mut app, Press::Change { row: 0, forward: false });
    press(&mut app, Press::Change { row: 0, forward: false });
    assert_eq!(mode(&app), CameraMode::Driver);
    press(&mut app, Press::Close);
    assert!(!page_open(&app));
}

#[test]
fn a_finger_on_the_page_or_its_buttons_never_rides() {
    let mut app = new_app();
    for wanted in [Press::Open, Press::Change { row: 0, forward: true }, Press::Close] {
        let (at, _) = button(&mut app, wanted);
        touch(&mut app, TouchPhase::Started, at);
        for _ in 0..20 {
            app.update();
            assert_eq!(*app.world().resource::<Controls>(), Controls::default(), "{wanted:?}");
        }
        touch(&mut app, TouchPhase::Ended, at);
        app.update();
    }
    assert!(!page_open(&app));
    touch(&mut app, TouchPhase::Started, SCREEN * 0.75);
    app.update();
    assert_eq!(app.world().resource::<Controls>().throttle, 1.0, "the next finger rides");
}

#[test]
fn the_player_sees_each_camera_behind_the_page() {
    let mut app = new_app();
    tap(&mut app, KeyCode::KeyP);
    for expected in CameraMode::ALL {
        assert_eq!(mode(&app), expected);
        frames(&mut app, 150);
        let from_bike = camera_from_bike(&mut app);
        let (near, far) = match expected {
            CameraMode::Behind => (8.0, 10.0),
            CameraMode::CloseUp => (4.0, 6.0),
            CameraMode::Far => (13.0, 16.0),
            CameraMode::ThreeQuarter => (6.0, 8.0),
            CameraMode::Above => (16.0, 18.0),
            CameraMode::Driver => (0.0, 2.0),
        };
        let away = from_bike.length();
        assert!((near..far).contains(&away), "{expected:?} is at {from_bike}, {away} m away");
        tap(&mut app, KeyCode::ArrowRight);
    }
}

#[test]
fn the_driver_sees_the_road_ahead_from_his_seat() {
    let mut app = new_app();
    app.insert_resource(CameraMode::Driver);
    frames(&mut app, 2);
    let from_bike = camera_from_bike(&mut app);
    assert!(from_bike.xz().length() < 0.5 && from_bike.y > 0.8, "his eyes are at {from_bike}");
    let ahead = *camera(&mut app).forward();
    assert!(ahead.z < -0.9 && ahead.x.abs() < 0.01, "he looks towards {ahead}");
}

#[test]
fn a_key_goes_to_the_next_camera_during_the_ride() {
    let mut app = new_app();
    tap(&mut app, KeyCode::KeyV);
    assert_eq!(mode(&app), CameraMode::CloseUp);
    assert!(!page_open(&app));
}

#[test]
fn the_keyboard_changes_every_setting() {
    let mut app = new_computer();
    tap(&mut app, KeyCode::Escape);
    let quality = app.world().resource::<QualityChoice>().tier;
    let turn_every_row = |app: &mut App, rows| {
        for _ in 0..rows {
            tap(app, KeyCode::ArrowRight);
            tap(app, KeyCode::ArrowDown);
        }
    };
    turn_every_row(&mut app, 5);
    tap(&mut app, KeyCode::Tab);
    turn_every_row(&mut app, 4);
    let world = app.world();
    let detail = ModelDetail { relief: Some(true), round: Some(true) };
    assert_eq!(*world.resource::<ModelDetail>(), detail);
    assert_eq!(*world.resource::<CameraMode>(), CameraMode::CloseUp);
    assert_eq!((quality, world.resource::<QualityChoice>().tier), (Quality::Medium, Quality::High));
    assert_eq!(
        world.resource::<LookSettings>(),
        &LookSettings { speed: 1.5, invert_vertical: true }
    );
    assert!(world.resource::<Halves>().swapped);
    assert_eq!(world.resource::<Spoken>().0, Language::En);
    assert!(world.resource::<Fullscreen>().0);
}

#[test]
fn a_finger_sets_the_volumes_in_their_own_tab() {
    let mut app = new_app();
    press(&mut app, Press::Open);
    press(&mut app, Press::Turn(Tab::Sound));
    frames(&mut app, 2);
    // The volumes come after the seven rows of the game and the graphics, and the eight of the dashboard.
    press(&mut app, Press::Change { row: 17, forward: false });
    press(&mut app, Press::Change { row: 15, forward: true });
    assert_eq!(*app.world().resource::<Volumes>(), Volumes { radio: 0.75, ..Volumes::default() });
}

#[test]
fn a_keyboard_goes_to_the_volumes() {
    let mut app = new_app();
    tap(&mut app, KeyCode::Escape);
    for _ in 0..3 {
        tap(&mut app, KeyCode::Tab);
    }
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowLeft);
    assert_eq!(*app.world().resource::<Volumes>(), Volumes { street: 0.75, ..Volumes::default() });
}
