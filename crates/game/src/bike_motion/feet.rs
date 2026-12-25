//! When someone on a bike puts a foot on the ground, and lifts it again.

/// Below this speed a foot goes down, in metres per second.
const STANDS: f32 = 0.5;
/// Above this one it is back on its peg, in metres per second. In between it stays where it goes.
const ROLLS: f32 = 1.0;
/// How much of the way between the peg and the ground a foot goes, per second.
const STEPS: f32 = 3.5;
/// How far a bike leans on the leg that holds it, in radians.
const LEANS: f32 = 0.08;

/// How far a foot is on its way a moment later: from 0, on its peg, to 1, on the ground. Nobody holds
/// a bike that nobody `rides`.
pub(crate) fn foot_later(foot: f32, speed: f32, rides: bool, seconds: f32) -> f32 {
    let speed = speed.abs();
    let goal = if !rides || speed > ROLLS {
        0.0
    } else if speed < STANDS {
        1.0
    } else {
        foot.round()
    };
    let step = STEPS * seconds;
    foot + (goal - foot).clamp(-step, step)
}

/// The lean of a bike whose left foot is this far on its way, in radians. Left is positive.
pub(super) fn rests_on(foot: f32) -> f32 {
    LEANS * foot
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after_a_second(foot: f32, speed: f32, rides: bool) -> f32 {
        (0..60).fold(foot, |foot, _| foot_later(foot, speed, rides, 1.0 / 60.0))
    }

    #[test]
    fn a_foot_goes_down_when_the_bike_stands_and_up_when_it_leaves() {
        assert_eq!(
            [0.0, -0.2, 5.0, -2.0].map(|speed| after_a_second(0.0, speed, true)),
            [1.0, 1.0, 0.0, 0.0]
        );
        assert_eq!(after_a_second(1.0, 5.0, true), 0.0);
    }

    #[test]
    fn a_foot_does_not_hesitate_at_a_walking_pace() {
        assert_eq!([0.0, 1.0].map(|foot| after_a_second(foot, 0.7, true)), [0.0, 1.0]);
    }

    #[test]
    fn nobody_holds_a_bike_without_a_driver() {
        assert_eq!(after_a_second(1.0, 0.0, false), 0.0);
    }
}
