//! How the driver walks once he got off the bike.
//!
//! The player pushes a direction, as they see it on the screen. A light push walks, and a strong one
//! runs. The view turns with him when he goes sideways, so holding one side makes a wide circle.
//!
//! Directions are `(x, z)` on the ground. An angle of 0 looks towards `-z`, and left is positive.

use crate::slip;

/// He walks at this speed, in metres per second. His feet do not slide.
pub const WALKING_SPEED: f32 = 1.44;
/// He runs at this speed, in metres per second: as fast as a client who flees.
pub const RUNNING_SPEED: f32 = 5.0;
/// A push up to this strength, out of 1, walks.
pub const WALKS_UP_TO: f32 = 0.6;
/// How fast he starts, stops and turns, in metres per second squared.
const AGILITY: f32 = 20.0;
/// How fast the view turns when he goes straight to one side, in radians per second.
const VIEW_TURN: f32 = 1.2;

/// What the player asks of him: `right` and `ahead` are between -1 and 1, as seen on the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Push {
    /// To the right of the screen. Left is negative.
    pub right: f32,
    /// Away from the player. Towards the player is negative.
    pub ahead: f32,
}

impl Push {
    fn strength(self) -> f32 {
        self.right.hypot(self.ahead).min(1.0)
    }

    /// How fast he goes for this push, in metres per second.
    #[must_use]
    pub fn speed(self) -> f32 {
        let strength = self.strength();
        if strength > WALKS_UP_TO { RUNNING_SPEED } else { WALKING_SPEED * strength / WALKS_UP_TO }
    }

    /// Where he wants to go, in metres per second, for a player who looks towards `view`.
    #[must_use]
    pub fn velocity(self, view: f32) -> (f32, f32) {
        let length = self.right.hypot(self.ahead);
        if length <= f32::EPSILON {
            return (0.0, 0.0);
        }
        let share = self.speed() / length;
        let (sin, cos) = view.sin_cos();
        (
            (self.right * cos - self.ahead * sin) * share,
            (-self.right * sin - self.ahead * cos) * share,
        )
    }

    /// Where the player looks a moment later. Going ahead or back never turns the view.
    #[must_use]
    pub fn turns(self, view: f32, seconds: f32) -> f32 {
        view - self.right.clamp(-1.0, 1.0) * VIEW_TURN * seconds
    }
}

/// His velocity a moment later, on his way to `wanted`. `grip` is the share of the dry grip that is
/// left under his feet: with less, he goes slower, and slides before he stops or turns.
#[must_use]
pub fn next_velocity(now: (f32, f32), wanted: (f32, f32), grip: f32, seconds: f32) -> (f32, f32) {
    let careful = slip::on_foot(grip);
    let wanted = (wanted.0 * careful, wanted.1 * careful);
    let way = (wanted.0 - now.0, wanted.1 - now.1);
    let length = way.0.hypot(way.1);
    let step = AGILITY * grip * grip * seconds;
    if length <= step {
        return wanted;
    }
    (now.0 + way.0 * step / length, now.1 + way.1 * step / length)
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use super::*;
    use crate::runaway;

    const AHEAD: Push = Push { right: 0.0, ahead: 1.0 };
    const RIGHT: Push = Push { right: 1.0, ahead: 0.0 };

    fn close(one: (f32, f32), other: (f32, f32)) -> bool {
        (one.0 - other.0).hypot(one.1 - other.1) < 1e-4
    }

    #[test]
    fn he_goes_where_the_player_looks() {
        assert!(close(AHEAD.velocity(0.0), (0.0, -RUNNING_SPEED)));
        assert!(close(AHEAD.velocity(FRAC_PI_2), (-RUNNING_SPEED, 0.0)));
        assert!(close(RIGHT.velocity(0.0), (RUNNING_SPEED, 0.0)));
    }

    #[test]
    fn a_light_push_walks_and_a_strong_one_runs() {
        assert!((Push { ahead: WALKS_UP_TO, ..AHEAD }.speed() - WALKING_SPEED).abs() < 1e-4);
        assert!((AHEAD.speed() - RUNNING_SPEED).abs() < 1e-4);
    }

    #[test]
    fn two_keys_at_once_are_not_faster_than_one() {
        let (x, z) = Push { right: 1.0, ahead: 1.0 }.velocity(0.3);
        assert!((x.hypot(z) - RUNNING_SPEED).abs() < 1e-4);
    }

    #[test]
    fn no_push_stops_him_soon_and_later_on_wet_ground() {
        let after = |grip: f32, steps: u8| {
            (0..steps).fold((0.0, -RUNNING_SPEED), |velocity, _| {
                next_velocity(velocity, Push::default().velocity(0.0), grip, 1.0 / 64.0)
            })
        };
        assert!(close(after(slip::DRY, 20), (0.0, 0.0)));
        assert!(after(0.5, 20).1 < -0.5 * RUNNING_SPEED);
        assert!(close(after(0.4, 120), (0.0, 0.0)));
    }

    #[test]
    fn he_runs_slower_on_wet_ground() {
        let speed = |grip| {
            let steps = 0..200;
            steps
                .fold((0.0, 0.0), |now, _| {
                    next_velocity(now, AHEAD.velocity(0.0), grip, 1.0 / 64.0)
                })
                .1
                .abs()
        };
        assert_eq!(speed(slip::DRY), RUNNING_SPEED);
        assert!((0.6..0.8).contains(&(speed(0.4) / RUNNING_SPEED)));
    }

    #[test]
    fn only_a_push_to_the_side_turns_the_view_and_to_that_side() {
        for ahead in [1.0, -1.0] {
            assert!(Push { right: 0.0, ahead }.turns(0.5, 1.0) == 0.5);
        }
        assert!(RIGHT.turns(0.0, 1.0) < 0.0);
    }

    #[test]
    fn he_is_not_faster_than_someone_who_flees() {
        const { assert!(RUNNING_SPEED <= runaway::RUNNING_SPEED) };
    }
}
