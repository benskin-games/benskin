//! Touch controls: one thumb steers on the left, one accelerates and brakes on the right.

use benskin_sim::on_foot::Push;
use bevy::prelude::*;

use crate::bike::Controls;

/// Share of the screen width a steering thumb travels for full lock.
const STEER_TRAVEL: f32 = 0.15;
/// Share of the screen height that the right thumb slides down to brake.
const BRAKE_TRAVEL: f32 = 0.08;
/// A shorter slide is only a thumb that trembles, wherever it landed.
const SHORTEST_BRAKE_TRAVEL: f32 = 0.02;

/// Share of the screen height that a thumb travels to run.
const WALK_TRAVEL: f32 = 0.15;
/// A thumb that trembles by less than this share of that way does not walk.
const RESTS: f32 = 0.15;

/// Which half of the screen steers. The left one does, unless the player swaps them.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Halves {
    /// The right half steers, and the left one accelerates and brakes.
    pub swapped: bool,
}

/// What pressed a button of the ride. It does nothing else, and the other thumb rides on.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct OnButtons {
    /// The fingers that landed on a button, until they lift.
    pub(crate) fingers: Vec<u64>,
    /// Whether the mouse clicked on a button in this frame.
    pub(crate) mouse: bool,
    /// What holds the button of the turbo: a finger, or [the mouse](MOUSE).
    pub(crate) turbo: Option<u64>,
    /// The same for the button that makes the driver stand.
    pub(crate) stand: Option<u64>,
}

/// Stands for the mouse among the fingers.
pub(crate) const MOUSE: u64 = u64::MAX;

impl Halves {
    /// How far to move a finger sideways, so that `controls` finds it on the half it expects.
    pub(crate) fn shift(self, start: Vec2, width: f32) -> Vec2 {
        let half = width / 2.0;
        match self.swapped {
            false => Vec2::ZERO,
            true if start.x < half => Vec2::X * half,
            true => Vec2::X * -half,
        }
    }
}

/// Maps active fingers to the bike controls, or `None` when nothing touches the screen.
///
/// A thumb that lands on the left half steers by moving sideways from where it landed.
/// A thumb that lands on the right half holds the throttle open, and brakes once it slides
/// down. If one finger brakes, the bike brakes, whatever the others do.
pub(crate) fn controls(
    fingers: impl IntoIterator<Item = (u64, Vec2, Vec2)>,
    screen: Vec2,
) -> Option<Controls> {
    let width = if screen.x.is_finite() { screen.x.max(1.0) } else { 1.0 };
    let mut touched = false;
    let mut throttle: Option<f32> = None;
    let mut steer: Option<(u64, f32)> = None;

    for (id, start, position) in fingers {
        if !start.is_finite() || !position.is_finite() {
            continue;
        }
        touched = true;
        if start.x < width / 2.0 {
            let value = (-(position.x - start.x) / (width * STEER_TRAVEL)).clamp(-1.0, 1.0);
            if steer.is_none_or(|(chosen, _)| id < chosen) {
                steer = Some((id, value));
            }
        } else {
            let asked = if brakes(start.y, position.y, screen.y) { -1.0 } else { 1.0 };
            throttle = Some(throttle.map_or(asked, |other| other.min(asked)));
        }
    }

    touched.then(|| Controls {
        throttle: throttle.unwrap_or(0.0),
        steer: steer.map_or(0.0, |(_, value)| value),
    })
}

/// Where the thumb on the left half asks the driver to walk, once he is off the bike: the way it slid
/// from where it landed. The other thumb does nothing.
pub(crate) fn steps(fingers: impl IntoIterator<Item = (u64, Vec2, Vec2)>, screen: Vec2) -> Push {
    let travel = (screen.y * WALK_TRAVEL).max(1.0);
    let slid = fingers
        .into_iter()
        .filter(|(_, start, position)| start.is_finite() && position.is_finite())
        .filter(|(_, start, _)| start.x < screen.x / 2.0)
        .min_by_key(|(id, ..)| *id)
        .map_or(Vec2::ZERO, |(_, start, position)| (position - start) / travel);
    if slid.length() < RESTS {
        return Push::default();
    }
    let slid = slid.clamp_length_max(1.0);
    Push { right: slid.x, ahead: -slid.y }
}

/// Whether a thumb slid down far enough to brake. A thumb that landed near the bottom of the
/// screen needs half the room left under it, or it could never brake.
fn brakes(start: f32, position: f32, height: f32) -> bool {
    let room = (height - start) / 2.0;
    let travel = (height * BRAKE_TRAVEL).min(room).max(height * SHORTEST_BRAKE_TRAVEL);
    position - start > travel
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Vec2 = Vec2::new(800.0, 400.0);
    const LEFT_START: Vec2 = Vec2::new(120.0, 320.0);
    const RIGHT_START: Vec2 = Vec2::new(680.0, 320.0);

    #[test]
    fn on_foot_the_left_thumb_walks_every_way() {
        let push = |slide: Vec2| steps([(1, LEFT_START, LEFT_START + slide)], SCREEN);
        let is = |push: Push, right: f32, ahead: f32| {
            (push.right - right).abs() < 1e-3 && (push.ahead - ahead).abs() < 1e-3
        };
        assert!(is(push(Vec2::Y * -60.0), 0.0, 1.0));
        assert!(is(push(Vec2::X * 30.0), 0.5, 0.0));
        assert_eq!(push(Vec2::Y * 5.0), Push::default());
    }

    #[test]
    fn on_foot_the_right_thumb_does_nothing() {
        let far = RIGHT_START - Vec2::splat(200.0);
        assert_eq!(steps([(1, RIGHT_START, far)], SCREEN), Push::default());
    }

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
    fn steering_stops_at_full_lock_both_ways() {
        let left = controls([(1, LEFT_START, LEFT_START - Vec2::X * 10_000.0)], SCREEN).unwrap();
        let right = controls([(1, LEFT_START, LEFT_START + Vec2::X * 10_000.0)], SCREEN).unwrap();
        assert_eq!(left.steer, 1.0);
        assert_eq!(right.steer, -1.0);
    }

    #[test]
    fn steering_travel_is_a_share_of_the_screen_width() {
        let controls = controls([(1, LEFT_START, LEFT_START - Vec2::X * 60.0)], SCREEN).unwrap();
        assert!((controls.steer - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn a_zero_width_screen_is_safe() {
        let controls = controls([(1, Vec2::ZERO, Vec2::new(-10.0, 0.0))], Vec2::ZERO).unwrap();
        assert!(controls.steer.is_finite());
        assert_eq!(controls.steer, 1.0);
    }

    #[test]
    fn the_lowest_left_finger_steers() {
        let controls = controls(
            [
                (2, LEFT_START, LEFT_START + Vec2::X * 60.0),
                (1, LEFT_START, LEFT_START - Vec2::X * 60.0),
            ],
            SCREEN,
        )
        .unwrap();
        assert!(controls.steer > 0.0);
    }

    #[test]
    fn malformed_touch_coordinates_are_ignored() {
        let controls = controls(
            [
                (1, Vec2::new(f32::NAN, 320.0), RIGHT_START),
                (2, LEFT_START, Vec2::new(f32::INFINITY, 320.0)),
            ],
            SCREEN,
        );
        assert_eq!(controls, None);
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

    fn throttle_after(start: Vec2, slide: Vec2, screen: Vec2) -> f32 {
        controls([(1, start, start + slide)], screen).unwrap().throttle
    }

    #[test]
    fn a_right_thumb_that_slides_down_brakes() {
        assert_eq!(throttle_after(RIGHT_START, Vec2::Y * 40.0, SCREEN), -1.0);
    }

    #[test]
    fn a_right_thumb_that_trembles_keeps_accelerating() {
        assert_eq!(throttle_after(RIGHT_START, Vec2::Y * 10.0, SCREEN), 1.0);
    }

    #[test]
    fn a_right_thumb_that_slides_up_keeps_accelerating() {
        assert_eq!(throttle_after(RIGHT_START, Vec2::Y * -200.0, SCREEN), 1.0);
    }

    #[test]
    fn a_right_thumb_that_brakes_never_steers() {
        let slide = Vec2::new(-600.0, 60.0);
        let controls = controls([(1, RIGHT_START, RIGHT_START + slide)], SCREEN).unwrap();
        assert_eq!(controls, Controls { throttle: -1.0, steer: 0.0 });
    }

    #[test]
    fn a_left_thumb_that_slides_down_does_not_brake() {
        assert_eq!(throttle_after(LEFT_START, Vec2::Y * 60.0, SCREEN), 0.0);
    }

    #[test]
    fn the_left_thumb_steers_while_the_right_one_brakes() {
        let left = (1, LEFT_START, LEFT_START - Vec2::X * 60.0);
        let right = (2, RIGHT_START, RIGHT_START + Vec2::Y * 40.0);
        let controls = controls([left, right], SCREEN).unwrap();
        assert_eq!(controls.throttle, -1.0);
        assert!(controls.steer > 0.0);
    }

    #[test]
    fn braking_wins_over_accelerating_whatever_the_order() {
        let rides = (1, RIGHT_START, RIGHT_START);
        let brakes = (2, RIGHT_START, RIGHT_START + Vec2::Y * 40.0);
        assert_eq!(controls([rides, brakes], SCREEN).unwrap().throttle, -1.0);
        assert_eq!(controls([brakes, rides], SCREEN).unwrap().throttle, -1.0);
    }

    /// A thumb that lands low has little room left under it, and it must still brake.
    #[test]
    fn a_thumb_that_lands_near_the_bottom_can_still_brake() {
        let low = Vec2::new(680.0, 370.0);
        assert_eq!(throttle_after(low, Vec2::Y * 29.0, SCREEN), -1.0);
        assert_eq!(throttle_after(low, Vec2::Y * 5.0, SCREEN), 1.0);
    }

    #[test]
    fn a_thumb_that_trembles_at_the_very_bottom_keeps_accelerating() {
        let edge = Vec2::new(680.0, 398.0);
        assert_eq!(throttle_after(edge, Vec2::Y * 2.0, SCREEN), 1.0);
    }

    #[test]
    fn a_larger_screen_asks_for_a_longer_slide() {
        let start = Vec2::new(1_360.0, 320.0);
        let slide = Vec2::Y * 40.0;
        assert_eq!(throttle_after(start, slide, SCREEN * 2.0), 1.0);
        assert_eq!(throttle_after(start, slide * 2.0, SCREEN * 2.0), -1.0);
    }

    #[test]
    fn a_screen_without_a_size_never_brakes_a_resting_thumb() {
        for screen in [Vec2::ZERO, Vec2::splat(f32::NAN)] {
            assert_eq!(throttle_after(RIGHT_START, Vec2::ZERO, screen), 1.0);
        }
    }

    /// What one finger asks for, once the player has swapped the halves.
    fn swapped(start: Vec2, slide: Vec2) -> Controls {
        let shift = Halves { swapped: true }.shift(start, SCREEN.x);
        controls([(1, start + shift, start + shift + slide)], SCREEN).unwrap()
    }

    #[test]
    fn the_halves_are_not_swapped_at_first() {
        assert_eq!(Halves::default().shift(RIGHT_START, SCREEN.x), Vec2::ZERO);
        assert_eq!(Halves::default().shift(LEFT_START, SCREEN.x), Vec2::ZERO);
    }

    #[test]
    fn a_swapped_left_thumb_accelerates_and_brakes() {
        assert_eq!(swapped(LEFT_START, Vec2::ZERO), Controls { throttle: 1.0, steer: 0.0 });
        assert_eq!(swapped(LEFT_START, Vec2::Y * 40.0), Controls { throttle: -1.0, steer: 0.0 });
    }

    /// The thumbs change place, but left stays left.
    #[test]
    fn a_swapped_right_thumb_steers_to_the_side_it_slides_to() {
        assert!(swapped(RIGHT_START, Vec2::X * -60.0).steer > 0.0);
        assert!(swapped(RIGHT_START, Vec2::X * 60.0).steer < 0.0);
        assert_eq!(swapped(RIGHT_START, Vec2::Y * 60.0), Controls::default());
    }
}
