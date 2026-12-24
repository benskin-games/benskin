//! The camera that comes back behind the bike.

use super::*;

#[test]
fn the_middle_button_looks_back_while_held() {
    let turned = look_right(200.0);
    let yaw = turned.yaw();
    let pitch = step(
        turned,
        LookInput { mouse: Vec2::new(0.0, -100.0), ..default() },
        LookSettings::NORMAL,
        true,
        FRAME,
    )
    .pitch();
    let back = step(
        Look { pitch, ..turned },
        LookInput { mouse: Vec2::new(500.0, -300.0), stick: Vec2::new(1.0, 1.0), back: true },
        LookSettings::NORMAL,
        true,
        FRAME,
    );
    assert!(back.back());
    assert!(close(back.yaw(), PI), "yaw is {}", back.yaw());
    assert_eq!(back.pitch(), 0.0);
    assert_eq!(back.quiet(), 0.0);

    let released = step(back, LookInput::default(), LookSettings::NORMAL, false, FRAME);
    assert!(!released.back());
    assert!(close(released.yaw(), yaw), "the free look came back as {}", released.yaw());
    assert!(close(released.pitch(), pitch));
}

#[test]
fn the_camera_comes_back_behind_the_bike_after_two_seconds_of_riding() {
    let looking = look_right(200.0);
    let yaw = looking.yaw();
    let mut look = looking;
    for _ in 0..19 {
        look = turning(look, 0.1, true);
    }
    assert!(close(look.yaw(), yaw), "it moved after {} s", look.quiet());
    assert!(look.quiet() < STILL_SECONDS);
    look = turning(look, 0.1, true);
    assert!(look.yaw() < yaw && look.yaw() > 0.0, "yaw is {}", look.yaw());
    for _ in 0..30 {
        look = turning(look, 0.1, true);
    }
    assert_eq!(look.yaw(), 0.0);
    assert_eq!(look.pitch(), 0.0);
}

#[test]
fn a_stopped_bike_keeps_the_camera_where_it_was_left() {
    let looking = look_right(200.0);
    let yaw = looking.yaw();
    let mut look = looking;
    for _ in 0..100 {
        look = turning(look, 0.1, false);
    }
    assert_eq!(look.yaw(), yaw);
    assert!(look.quiet() > STILL_SECONDS);
    look = turning(look, 0.1, true);
    assert!(look.yaw() < yaw);
    for _ in 0..30 {
        look = turning(look, 0.1, true);
    }
    assert_eq!(look.yaw(), 0.0);
}

#[test]
fn the_camera_comes_back_the_short_way() {
    let full = look_right(1_000.0);
    assert!(full.yaw() > PI / 2.0, "yaw is {}", full.yaw());
    let mut look = full;
    for _ in 0..70 {
        look = turning(look, 0.1, true);
    }
    assert_eq!(look.yaw(), 0.0);
    // Just past half a turn on the right, the camera comes back by the left.
    let wrapped = look_right(2_500.0);
    assert!(wrapped.yaw() < -PI / 2.0, "yaw is {}", wrapped.yaw());
}

#[test]
fn the_camera_comes_back_without_a_jerk() {
    let mut look = look_right(700.0);
    let mut turned = vec![0.0];
    for _ in 0..400 {
        let next = turning(look, FRAME, true);
        turned.push((look.yaw() - next.yaw()) / FRAME);
        look = next;
    }
    assert_eq!(look.yaw(), 0.0);
    assert!(turned.iter().all(|speed| (0.0..=RETURN_TURN + 0.01).contains(speed)));
    let jerk = turned.windows(2).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f32::max);
    assert!(jerk < 0.2, "the turn changed by {jerk} rad/s in one frame");
}
