//! How the camera moves while the player looks around.

use super::*;

#[test]
fn with_no_look_input_the_camera_stays_behind_the_bike_as_before() {
    let mut app = new_app();
    frames(&mut app, 240);
    let (place, _) = bike(&mut app);
    let wanted = old_camera_wanted(&place);
    let seen = camera(&mut app);
    assert!(
        seen.translation.distance(wanted) < 0.02,
        "camera at {} instead of {wanted}",
        seen.translation
    );
    let target = place.translation + LOOK_TARGET;
    let towards = (target - seen.translation).normalize();
    assert!(seen.forward().dot(towards) > 0.9999, "camera looks at {:?}", seen.forward());
    assert_eq!(looking(&app).yaw(), 0.0);
    assert_eq!(looking(&app).pitch(), 0.0);
}

#[test]
fn looking_around_never_changes_controls_or_where_the_bike_goes() {
    let mut control_app = new_app();
    let mut look_app = new_app();
    click(&mut look_app, MouseButton::Left);
    // Both rides start on the same frame, so the two bikes see the same steps.
    frames(&mut control_app, 2);
    for app in [&mut control_app, &mut look_app] {
        key(app, KeyCode::ArrowUp, ButtonState::Pressed);
        app.update();
    }
    let mut turned = false;
    for step in 0..150 {
        move_mouse(&mut look_app, Vec2::new(40.0, if step % 2 == 0 { 8.0 } else { -5.0 }));
        if step % 30 == 10 {
            mouse_button(&mut look_app, MouseButton::Middle, ButtonState::Pressed);
        } else if step % 30 == 20 {
            mouse_button(&mut look_app, MouseButton::Middle, ButtonState::Released);
        }
        control_app.update();
        look_app.update();
        assert_eq!(
            *control_app.world().resource::<Controls>(),
            *look_app.world().resource::<Controls>()
        );
        turned |= looking(&look_app).yaw().abs() > 0.05 || looking(&look_app).back();
    }
    assert!(turned, "the look input never turned the camera");
    let (control_place, control_speed) = bike(&mut control_app);
    let (look_place, look_speed) = bike(&mut look_app);
    assert!(
        control_place.translation.distance(look_place.translation) < 1e-3,
        "the bike went to {} instead of {}",
        look_place.translation,
        control_place.translation
    );
    assert!(control_speed.distance(look_speed) < 1e-3);
    assert!(control_place.rotation.angle_between(look_place.rotation) < 1e-3);
}

#[test]
fn the_mouse_turns_the_camera_and_it_comes_back_after_two_seconds_of_riding() {
    let mut app = new_app();
    frames(&mut app, 6);
    move_mouse(&mut app, Vec2::new(200.0, 0.0));
    app.update();
    assert_eq!(looking(&app).yaw(), 0.0, "the mouse turned the camera before a click");

    click(&mut app, MouseButton::Left);
    move_mouse(&mut app, Vec2::new(200.0, 0.0));
    app.update();
    let turned = looking(&app).yaw();
    assert!((turned - 200.0 * MOUSE_TURN).abs() < 1e-4, "yaw is {turned}");

    key(&mut app, KeyCode::ArrowUp, ButtonState::Pressed);
    frames(&mut app, 110);
    let held = looking(&app).yaw();
    assert!((held - turned).abs() < 1e-4, "the camera moved after {} s", looking(&app).quiet());
    frames(&mut app, 150);
    assert_eq!(looking(&app).yaw(), 0.0);
    assert_eq!(looking(&app).pitch(), 0.0);
}

/// Distance and direction of the camera from the point it looks at, in radians for the direction.
fn around_the_bike(app: &mut App) -> (f32, f32) {
    let arm = camera(app).translation - bike(app).0.translation - LOOK_TARGET;
    (arm.length(), arm.x.atan2(arm.z))
}

#[test]
fn a_quick_swipe_glides_around_the_bike_at_the_same_distance() {
    let mut app = new_app();
    frames(&mut app, 120);
    click(&mut app, MouseButton::Left);
    let (far, start) = around_the_bike(&mut app);
    // Almost half a turn, in one frame.
    move_mouse(&mut app, Vec2::new(2.8 / MOUSE_TURN, 0.0));
    let mut before = start;
    for frame in 0..60 {
        app.update();
        let (distance, direction) = around_the_bike(&mut app);
        assert!((distance - far).abs() < 0.1, "{distance} m away at frame {frame}");
        let turned = (direction - before).abs();
        assert!(turned < 0.6, "turned by {turned} at frame {frame}");
        before = direction;
    }
    assert!(((before - start).abs() - 2.8).abs() < 0.02, "turned by {}", before - start);
}

#[test]
fn after_a_corner_the_mouse_still_moves_the_camera_straight_up_and_down() {
    let mut app = new_app();
    let world = app.world_mut();
    for mut place in world.query_filtered::<&mut Transform, With<Bike>>().iter_mut(world) {
        place.rotation = Quat::from_rotation_y(-FRAC_PI_2);
    }
    frames(&mut app, 240);
    click(&mut app, MouseButton::Left);
    let (_, start) = around_the_bike(&mut app);
    let height = camera(&mut app).translation.y;
    move_mouse(&mut app, Vec2::new(0.0, 0.5 / MOUSE_TURN));
    frames(&mut app, 60);
    let (_, direction) = around_the_bike(&mut app);
    assert!((direction - start).abs() < 0.01, "swung by {}", direction - start);
    assert!(camera(&mut app).translation.y > height + 2.0);
}

#[test]
fn a_hand_that_trembles_hardly_moves_the_camera() {
    let mut app = new_app();
    frames(&mut app, 120);
    click(&mut app, MouseButton::Left);
    let (_, mut before) = around_the_bike(&mut app);
    for frame in 0..60 {
        let push = if frame % 2 == 0 { 10.0 } else { -10.0 };
        move_mouse(&mut app, Vec2::new(push, 0.0));
        app.update();
        let (_, direction) = around_the_bike(&mut app);
        let moved = (direction - before).abs();
        assert!(moved < 0.25 * 10.0 * MOUSE_TURN, "moved by {moved} at frame {frame}");
        before = direction;
    }
}

#[test]
fn looking_back_cuts_to_the_front_of_the_bike_and_back() {
    let mut app = new_app();
    frames(&mut app, 120);
    click(&mut app, MouseButton::Left);
    for (state, side) in [(ButtonState::Pressed, -1.0), (ButtonState::Released, 1.0)] {
        mouse_button(&mut app, MouseButton::Middle, state);
        app.update();
        let arm = camera(&mut app).translation - bike(&mut app).0.translation;
        assert!(arm.z * side > 7.0, "the camera is at {arm} from the bike");
    }
}
