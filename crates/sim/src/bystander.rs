//! People on foot anywhere in the town, and a bike that comes at them. Free of any engine.
//!
//! They follow the rule of those who [cross the road](crate::crossing): they make room for a bike that
//! hardly moves, and any faster one knocks over whomever it touches. Nobody jumps away from it.
//!
//! Places are seen from above, as `x` and `z` in metres.

use crate::crossing::{ASIDE, JUMPING, JUMPS_WITHIN, KNOCKS, ROLLS_WITHIN, thrown};

/// A slower bike frightens nobody, in metres per second.
const CREEPS: f32 = 1.5;
/// Half the width and half the depth of a person, in metres.
const HALF: (f32, f32) = (0.3, 0.2);
/// Room that someone who jumps leaves between them and the bike, in metres.
const SPARE: f32 = 0.35;

/// A place seen from above, or a way.
pub type Place = (f32, f32);

/// A bike that comes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bike {
    /// Its middle.
    pub at: Place,
    /// Its way, in metres per second.
    pub velocity: Place,
    /// Half its width.
    pub half_width: f32,
    /// Half its length.
    pub half_length: f32,
}

/// What a bike makes someone do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Meets {
    /// It knocks them over, and throws them this way, in metres per second.
    Falls(Place),
    /// They jump.
    Jumps(Jump),
}

/// The way out of the path of a bike.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Jump {
    /// The nearest place beside the path.
    pub to: Place,
    /// The place on the other side, when something stands at the first one.
    pub or: Place,
}

/// What this bike makes someone do who is here. `None` when it does not come at them, or when they
/// do not get away. Whoever `lies` there already only rolls aside.
#[must_use]
pub fn meets(bike: &Bike, at: Place, lies: bool) -> Option<Meets> {
    let speed = bike.velocity.0.hypot(bike.velocity.1);
    if speed < CREEPS {
        return None;
    }
    let ahead = (bike.velocity.0 / speed, bike.velocity.1 / speed);
    let right = (-ahead.1, ahead.0);
    let to = (at.0 - bike.at.0, at.1 - bike.at.1);
    let along = to.0 * ahead.0 + to.1 * ahead.1;
    let across = to.0 * right.0 + to.1 * right.1;
    let (wide, long) = (bike.half_width + HALF.0, bike.half_length + HALF.1);
    if across.abs() >= wide || along <= -long {
        return None;
    }
    let side = if across < 0.0 { -1.0 } else { 1.0 };
    if along < long && !lies && speed > KNOCKS {
        let (on, out) = (thrown(speed), ASIDE * side);
        return Some(Meets::Falls((ahead.0 * on + right.0 * out, ahead.1 * on + right.1 * out)));
    }
    let within = match lies {
        true => ROLLS_WITHIN,
        false if speed > KNOCKS => 0.0,
        false => JUMPS_WITHIN,
    };
    let arrives = (along - long) / speed;
    let beside = |side: f32| {
        let far = side * (wide + SPARE) - across;
        (at.0 + right.0 * far, at.1 + right.1 * far)
    };
    let jump = Jump { to: beside(side), or: beside(-side) };
    (arrives < within).then_some(Meets::Jumps(jump))
}

/// Where someone is who goes from here to there for some `seconds`, and whether they arrived.
#[must_use]
pub fn goes(from: Place, to: Place, speed: f32, seconds: f32) -> (Place, bool) {
    let way = (to.0 - from.0, to.1 - from.1);
    let (left, step) = (way.0.hypot(way.1), speed * seconds);
    if left <= step {
        return (to, true);
    }
    let share = step / left;
    ((from.0 + way.0 * share, from.1 + way.1 * share), false)
}

/// How fast someone jumps aside, in metres per second.
pub const JUMPS: f32 = JUMPING;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::turbo;

    const STEP: f32 = 1.0 / 64.0;

    /// Rides past someone who stands this far to the right of the middle of the way. Returns whether
    /// they fell, and whether the bike touched them.
    fn ride(speed: f32, aside: f32, lies: bool) -> (bool, bool) {
        let mut bike =
            Bike { at: (0.0, 0.0), velocity: (0.0, speed), half_width: 0.3, half_length: 0.95 };
        let mut at = (-aside, 30.0);
        let (mut touched, mut goal) = (false, None);
        while bike.at.1 < 40.0 {
            match meets(&bike, at, lies) {
                Some(Meets::Falls(_)) => return (true, true),
                Some(Meets::Jumps(jump)) => goal = goal.or(Some(jump.to)),
                None => {}
            }
            if let Some(goal) = goal {
                at = goes(at, goal, JUMPS, STEP).0;
            }
            let near = (at.0.abs() < 0.3 + 0.1, (at.1 - bike.at.1).abs() < 0.95);
            touched |= near == (true, true);
            bike.at.1 += speed * STEP;
        }
        (false, touched)
    }

    #[test]
    fn nobody_gets_away_from_a_bike_that_rides() {
        for speed in [KNOCKS + 0.1, 5.0, 7.5, 14.0, turbo::TOP_SPEED] {
            for aside in [-0.5, -0.2, 0.0, 0.2, 0.5] {
                assert_eq!(ride(speed, aside, false), (true, true), "at {speed} m/s, {aside} m");
            }
        }
    }

    #[test]
    fn people_make_room_for_a_bike_that_hardly_moves() {
        for aside in [-0.5, 0.0, 0.5] {
            assert_eq!(ride(KNOCKS - 0.1, aside, false), (false, false), "{aside} m");
        }
    }

    #[test]
    fn a_bike_does_not_ride_over_someone_who_lies_there() {
        for speed in [5.0, 14.0, turbo::TOP_SPEED] {
            assert_eq!(ride(speed, 0.0, true), (false, false), "at {speed} m/s");
        }
    }

    #[test]
    fn a_bike_that_passes_by_leaves_them_alone() {
        assert_eq!(ride(20.0, 1.0, false), (false, false));
        let stands =
            Bike { at: (0.0, 0.0), velocity: (0.0, 0.5), half_width: 0.3, half_length: 0.95 };
        assert_eq!(meets(&stands, (0.0, 1.0), false), None);
    }

    #[test]
    fn the_bike_throws_them_on_and_out_of_its_way() {
        let bike =
            Bike { at: (0.0, 0.0), velocity: (10.0, 0.0), half_width: 0.3, half_length: 0.95 };
        let Some(Meets::Falls((on, out))) = meets(&bike, (0.9, 0.1), false) else {
            panic!("nobody falls")
        };
        assert!(on > 3.0 && out > 1.0, "{on} and {out}");
    }
}
