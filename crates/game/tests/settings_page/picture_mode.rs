//! The picture mode.

use super::*;

fn ride_time(app: &App) -> Duration {
    app.world().resource::<Time<Virtual>>().elapsed()
}

fn takes_pictures(app: &App) -> bool {
    app.world().resource::<Page>().takes_pictures()
}

/// Holds a key for this many frames.
fn hold(app: &mut App, key: KeyCode, count: u32) {
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
    frames(app, count);
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(key);
    app.update();
}

/// Moves the mouse sideways while its left button is down.
fn drag(app: &mut App, from: Vec2, by: f32) {
    let window = window(app);
    if let Some(mut window) = app.world_mut().get_mut::<Window>(window) {
        window.set_cursor_position(Some(from));
    }
    let button = MouseButton::Left;
    app.world_mut().write_message(MouseButtonInput { button, state: ButtonState::Pressed, window });
    app.update();
    app.world_mut().write_message(MouseMotion { delta: Vec2::X * by });
    app.update();
    app.world_mut().write_message(MouseButtonInput {
        button,
        state: ButtonState::Released,
        window,
    });
    app.update();
}

#[test]
fn the_picture_mode_stops_the_ride_and_leaves_only_its_own_buttons() {
    let mut app = new_computer();
    press(&mut app, Press::OpenPhoto);
    let before = ride_time(&app);
    frames(&mut app, 30);
    assert!(takes_pictures(&app));
    assert_eq!((ride_time(&app), app.world().resource::<Controls>()), (before, &default()));
    for gone in [Press::Open, Press::OpenMap, Press::OpenPhoto] {
        assert!(!button(&mut app, gone).1, "{gone:?} still shows");
    }
    assert!(button(&mut app, Press::Shoot).1);
    press(&mut app, Press::Close);
    frames(&mut app, 2);
    assert!(!takes_pictures(&app) && ride_time(&app) > before);
}

#[test]
fn the_player_flies_the_camera_and_the_ride_takes_it_back() {
    let mut app = new_computer();
    frames(&mut app, 120);
    tap(&mut app, KeyCode::KeyF);
    let (start, bike) = (camera(&mut app), camera_from_bike(&mut app));
    hold(&mut app, KeyCode::ArrowRight, 60);
    let side = camera(&mut app).translation - start.translation;
    assert!(side.dot(*start.right()) > 1.0, "it went {side}");
    // The mouse turns it, and the street follows the cursor.
    drag(&mut app, SCREEN / 4.0, 100.0);
    assert!(camera(&mut app).forward().dot(*start.right()) < -0.1);
    tap(&mut app, KeyCode::Escape);
    frames(&mut app, 2);
    let back = camera_from_bike(&mut app);
    assert!(!page_open(&app) && back.distance(bike) < 0.5, "{back} is not {bike}");
}

#[test]
fn the_camera_does_not_fly_through_the_ground_or_a_wall() {
    let mut app = new_computer();
    frames(&mut app, 60);
    tap(&mut app, KeyCode::KeyF);
    let start = camera(&mut app).translation;
    let wall = start + Vec3::X * 3.0;
    app.world_mut().spawn((
        RigidBody::Static,
        Collider::cuboid(1.0, 50.0, 50.0),
        Position(wall),
        Transform::from_translation(wall),
    ));
    // The physics learns of the wall in the ride.
    tap(&mut app, KeyCode::KeyF);
    frames(&mut app, 5);
    tap(&mut app, KeyCode::KeyF);
    hold(&mut app, KeyCode::ArrowRight, 120);
    let at = camera(&mut app).translation;
    assert!(at.x > start.x + 1.0 && at.x < wall.x - 0.7, "{at} beside a wall at {wall}");
    hold(&mut app, KeyCode::KeyC, 180);
    let low = camera(&mut app).translation.y;
    assert!((0.2..0.5).contains(&low), "{low} m above the ground");
}

#[test]
fn nothing_lies_over_the_picture() {
    let mut app = new_computer();
    tap(&mut app, KeyCode::KeyF);
    frames(&mut app, 2);
    assert!(!words(&mut app).is_empty());
    let (at, _) = button(&mut app, Press::Shoot);
    touch(&mut app, TouchPhase::Started, at);
    let world = app.world_mut();
    assert_eq!(world.query::<&Screenshot>().iter(world).count(), 1);
    assert_eq!(words(&mut app), [""; 0]);
    touch(&mut app, TouchPhase::Ended, at);
    assert!(button(&mut app, Press::Shoot).1, "the buttons come back");
}

#[test]
fn a_click_brings_the_hidden_buttons_back_and_a_drag_does_not() {
    let mut app = new_computer();
    tap(&mut app, KeyCode::KeyF);
    frames(&mut app, 2);
    press(&mut app, Press::HideButtons);
    frames(&mut app, 2);
    assert_eq!(words(&mut app), [""; 0]);
    drag(&mut app, SCREEN / 4.0, 60.0);
    frames(&mut app, 2);
    assert_eq!(words(&mut app), [""; 0]);
    drag(&mut app, SCREEN / 4.0, 0.0);
    frames(&mut app, 2);
    assert!(button(&mut app, Press::Shoot).1);
}

/// The browser version and the Android app do not add the mode.
#[test]
fn a_phone_or_a_browser_has_no_picture_mode() {
    let mut app = new_app();
    assert!(!button(&mut app, Press::OpenPhoto).1);
    tap(&mut app, KeyCode::KeyF);
    assert!(!takes_pictures(&app) && !app.world().resource::<Time<Virtual>>().is_paused());
}
