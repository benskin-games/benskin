//! What a crash does to the look of the bike: its front gives way, its back goes up, and it falls on
//! its side.

use bevy::prelude::*;

use super::{GRAVITY, Spring, Swinging};
use crate::knock::Knocked;

/// The front gives way within a tenth of a second.
pub(super) const CRUSHING: Spring = Spring { swing: 38.0, calm: 0.7, most: 0.25 };
/// Share of the crush that stays until the driver lifts the bike.
const STAYS_BENT: f32 = 0.4;
/// Angle of the handlebar of a bike on its side, in radians.
pub(super) const FLOPS: f32 = 0.45;
/// How fast the back goes up for each metre per second that the front loses, in radians per second.
const LIFTS: f32 = 0.24;
/// It never goes up faster, in radians per second.
const FASTEST_LIFT: f32 = 2.9;
/// How fast its weight brings it back, in radians per second, each second.
const COMES_DOWN: f32 = 8.0;
/// Share of the speed that a part keeps when it bounces on the ground.
const BOUNCES: f32 = 0.3;
/// A slower bounce ends, in radians per second.
const RESTS: f32 = 0.6;
/// Angle of a bike on its side, on its handlebar and its footrest, in radians.
pub(super) const ON_ITS_SIDE: f32 = 1.25;
/// Height of its weight above the ground, in metres.
const HIGH: f32 = 0.6;
/// The push that starts the fall, in radians.
const TIPS: f32 = 0.35;
/// The driver lifts the bike without a swing.
const LIFTING: Spring = Spring { swing: 7.0, calm: 1.0, most: ON_ITS_SIDE };

/// What a crash does to the bike at one moment.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Hit {
    /// Speed that the front loses at this moment, in metres per second.
    pub struck: f32,
    /// How far the front wheel is pushed back, in metres.
    pub crush: f32,
    /// The side on which the bike lies: 1 for the left, -1 for the right, 0 when it stands.
    pub lies: f32,
}

impl Hit {
    /// `seconds` is how long one step takes.
    pub(super) fn of(knocked: &Knocked, ahead: Vec3, seconds: f32) -> Self {
        use benskin_sim::shock::Moment;
        let front = if knocked.is_from_ahead(ahead) { 1.0 } else { 0.0 };
        let is_new = knocked.seconds < 1.5 * seconds;
        let stays = match knocked.moment() {
            Moment::Gives => 1.0,
            _ if knocked.lies() => STAYS_BENT,
            _ => 0.0,
        };
        Self {
            struck: if is_new { front * knocked.shock.lost() } else { 0.0 },
            crush: front * stays * knocked.shock.crush(),
            lies: if knocked.lies() { knocked.side } else { 0.0 },
        }
    }
}

/// The back of the bike goes up over the front wheel, and falls back.
pub(super) fn lifts_off(from: Swinging, struck: f32, seconds: f32) -> Swinging {
    let push = (LIFTS * struck).min(FASTEST_LIFT);
    if push == 0.0 && from == Swinging::default() {
        return from;
    }
    let rate = from.rate + push - COMES_DOWN * seconds;
    let at = from.at + rate * seconds;
    land(at, rate, 0.0)
}

/// The bike tips over to this side like a stick, and lies there until `side` is 0.
pub(crate) fn falls_over(from: Swinging, side: f32, seconds: f32) -> Swinging {
    if side == 0.0 {
        let next = LIFTING.later(from, 0.0, 0.0, seconds);
        let is_up = next.at.abs() < 1e-3 && next.rate.abs() < 1e-2;
        return if is_up { Swinging::default() } else { next };
    }
    let (at, rate) = (side * from.at, side * from.rate);
    let rate = rate + GRAVITY / HIGH * (at + TIPS).sin() * seconds;
    let Swinging { at, rate } = land(-(at + rate * seconds), -rate, -ON_ITS_SIDE);
    Swinging { at: -side * at, rate: -side * rate }
}

/// Bounces on `ground`, less each time.
fn land(at: f32, rate: f32, ground: f32) -> Swinging {
    if at > ground {
        return Swinging { at, rate };
    }
    let up = -rate * BOUNCES;
    Swinging { at: ground, rate: if up > RESTS { up } else { 0.0 } }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 64.0;

    fn follow(steps: usize, mut next: impl FnMut(Swinging) -> Swinging) -> Vec<f32> {
        let mut now = Swinging::default();
        (0..steps)
            .map(|_| {
                now = next(now);
                now.at
            })
            .collect()
    }

    #[test]
    fn a_harder_hit_lifts_the_back_higher_and_it_always_comes_down() {
        let highest = |struck: f32| {
            let mut push = struck;
            let ways = follow(128, |now| lifts_off(now, std::mem::take(&mut push), STEP));
            assert!(ways.iter().all(|&at| at >= 0.0));
            assert_eq!(ways.last(), Some(&0.0));
            ways.into_iter().fold(0.0, f32::max)
        };
        assert!(highest(3.0) < highest(8.0) && highest(100.0) < 0.6);
    }

    #[test]
    fn a_bike_falls_to_its_side_within_a_second_and_stays_there() {
        for side in [1.0, -1.0] {
            let ways = follow(90, |now| falls_over(now, side, STEP));
            assert_eq!(ways[80..], [side * ON_ITS_SIDE; 10]);
            assert!(ways.iter().all(|at| at.abs() <= ON_ITS_SIDE && at * side >= 0.0));
        }
    }

    #[test]
    fn a_bike_that_is_lifted_ends_upright() {
        let mut now = Swinging { at: ON_ITS_SIDE, rate: 0.0 };
        (0..128).for_each(|_| now = falls_over(now, 0.0, STEP));
        assert_eq!(now, Swinging::default());
    }
}
