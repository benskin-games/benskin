//! The gears of the player's bike. It shifts by itself, and the engine is heard doing it.

use crate::{riding::TOP_SPEED, turbo};

/// The speed at which each gear ends, in metres per second. The first one is the pace of a town, where
/// nobody hears a shift: the bike hardly stays there.
const ENDS: [f32; 4] = [TOP_SPEED, 21.0, 30.0, turbo::TOP_SPEED];
/// How fast the engine still turns just after a shift, as a share of its turns before it.
const AFTER_A_SHIFT: f32 = 0.78;
/// How much faster it turns at the very end of the last gear.
const LAST_PUSH: f32 = 0.2;

/// How fast the engine turns at this speed: 0 at rest, and 1 where a gear ends. Only a turbo turns it
/// faster.
#[must_use]
pub fn turns(speed: f32) -> f32 {
    let speed = speed.abs();
    let gear = ENDS.iter().position(|&end| speed <= end).unwrap_or(ENDS.len() - 1);
    if gear == 0 {
        return speed / ENDS[0];
    }
    let through = (speed - ENDS[gear - 1]) / (ENDS[gear] - ENDS[gear - 1]);
    let end = if gear == ENDS.len() - 1 { 1.0 + LAST_PUSH } else { 1.0 };
    AFTER_A_SHIFT + (end - AFTER_A_SHIFT) * through.min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_engine_turns_slower_after_each_shift_and_faster_within_a_gear() {
        for end in &ENDS[..ENDS.len() - 1] {
            assert!(turns(end + 0.1) < 0.85 * turns(*end), "no shift at {end} m/s");
            assert!(turns(end + 3.0) > turns(end + 0.1), "at {end} m/s");
        }
    }

    #[test]
    fn it_never_turns_much_faster_than_a_gear_allows() {
        let most = (0..600).map(|tenths| turns(f32::from(tenths as u16) / 10.0));
        assert!(most.fold(0.0, f32::max) <= 1.0 + LAST_PUSH);
    }
}
