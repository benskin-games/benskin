//! Touch controls: one thumb steers on the left, one accelerates on the right.

use bevy::prelude::*;

use crate::bike::Controls;

/// Share of the screen width a steering thumb travels for full lock.
const STEER_TRAVEL: f32 = 0.15;

/// Maps active fingers to the bike controls, or `None` when nothing touches the screen.
///
/// A thumb that lands on the left half steers by moving sideways from where it landed.
/// A thumb that lands on the right half holds the throttle open.
pub(crate) fn controls(
    fingers: impl IntoIterator<Item = (u64, Vec2, Vec2)>,
    screen: Vec2,
) -> Option<Controls> {
    let width = screen.x.max(1.0);
    let mut touched = false;
    let mut throttle = 0.0;
    let mut steer: Option<(u64, f32)> = None;

    for (id, start, position) in fingers {
        touched = true;
        if start.x < width / 2.0 {
            let value = (-(position.x - start.x) / (width * STEER_TRAVEL)).clamp(-1.0, 1.0);
            if steer.is_none_or(|(chosen, _)| id < chosen) {
                steer = Some((id, value));
            }
        } else {
            throttle = 1.0;
        }
    }

    touched.then(|| Controls { throttle, steer: steer.map_or(0.0, |(_, value)| value) })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Vec2 = Vec2::new(800.0, 400.0);
    const LEFT_START: Vec2 = Vec2::new(120.0, 320.0);
    const RIGHT_START: Vec2 = Vec2::new(680.0, 320.0);

    #[test]
    fn a_resting_left_thumb_does_not_steer() {
        let controls = controls([(1, LEFT_START, LEFT_START)], SCREEN).unwrap();
        assert_eq!(controls, Controls::default());
    }

    #[test]
    fn a_left_thumb_moving_left_steers_left() {
        let controls = controls([(1, LEFT_START, LEFT_START - Vec2::X * 60.0)], SCREEN).unwrap();
        assert!(controls.steer > 0.0);
    }

    #[test]
    fn a_left_thumb_moving_right_steers_right() {
        let controls = controls([(1, LEFT_START, LEFT_START + Vec2::X * 60.0)], SCREEN).unwrap();
        assert!(controls.steer < 0.0);
    }

    #[test]
    fn steering_stops_at_full_lock() {
        let controls =
            controls([(1, LEFT_START, LEFT_START - Vec2::X * 10_000.0)], SCREEN).unwrap();
        assert_eq!(controls.steer, 1.0);
    }

    #[test]
    fn a_right_thumb_accelerates() {
        let controls = controls([(1, RIGHT_START, RIGHT_START)], SCREEN).unwrap();
        assert_eq!(controls.throttle, 1.0);
        assert_eq!(controls.steer, 0.0);
    }

    #[test]
    fn two_thumbs_steer_and_accelerate_together() {
        let controls = controls(
            [(1, LEFT_START, LEFT_START - Vec2::X * 60.0), (2, RIGHT_START, RIGHT_START)],
            SCREEN,
        )
        .unwrap();
        assert_eq!(controls.throttle, 1.0);
        assert!(controls.steer > 0.0);
    }

    #[test]
    fn a_right_thumb_that_drifts_left_does_not_steer() {
        let controls = controls([(1, RIGHT_START, LEFT_START)], SCREEN).unwrap();
        assert_eq!(controls.throttle, 1.0);
        assert_eq!(controls.steer, 0.0);
    }

    #[test]
    fn no_fingers_leaves_the_keyboard_in_charge() {
        assert_eq!(controls(std::iter::empty::<(u64, Vec2, Vec2)>(), SCREEN), None);
    }
}
