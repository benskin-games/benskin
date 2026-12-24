//! The line that a rider takes on the road.

use super::{FOLLOWS_AT, LOOKS_AHEAD, MEETS_WITHIN, Move, Rider, comes_soon};
use crate::traffic::{HazardKind, NOTICE, OtherBike, ROAD_HALF_WIDTH, Side, Sight};

/// How long before two bikes meet a rider no longer moves into the way of the other.
const TOO_LATE: f32 = 2.0;
/// Distance between two lines a rider compares.
const LINE_STEP: f32 = 0.5;
/// How much better another line must be before a rider bothers.
const WORTH_MOVING: f32 = 0.4;

/// What each thing in the way of a line costs. The rider takes the line with the lowest sum.
mod cost {
    /// Moving across the road, per metre.
    pub const MOVE: f32 = 0.3;
    /// Being away from the favourite line, per metre.
    pub const AWAY: f32 = 0.15;
    /// Passing the other bike on the left, against the habit of the road.
    pub const LEFT: f32 = 0.5;
    /// Going to the side where the other bike goes too. Worse than a pothole.
    pub const SAME_SIDE: f32 = 4.0;
    pub const PUDDLE: f32 = 1.2;
    pub const SHAKE: f32 = 3.0;
    /// A slower bike ahead.
    pub const WAIT: f32 = 1.6;
    /// A bike from the front, for a rider who does not give way.
    pub const RISK: f32 = 1.0;
    /// The same, for a rider who gives way.
    pub const YIELD: f32 = 8.0;
    /// A bike alongside.
    pub const TOUCH: f32 = 20.0;
}

impl Rider {
    pub(super) fn pick_line(&mut self, sight: &Sight, seconds: f32) {
        let stands_firm = sight.speed < 1.0
            && self.meeting.is_some_and(|meeting| meeting.blocked > 0.0 && !meeting.yields);
        if stands_firm {
            self.line = sight.across;
            if !self.holds_the_arm(seconds) {
                self.leaving = None;
            }
            return;
        }
        let edge = ROAD_HALF_WIDTH - self.manner.half_width();
        let steps = (2.0 * edge / LINE_STEP) as u8;
        let stay = self.cost_of(self.line, sight);
        let (cost, line) = (0..=steps)
            .map(|step| f32::from(step) * LINE_STEP - edge)
            .chain([self.home])
            .map(|line| (self.cost_of(line, sight), line))
            .min_by(|one, other| one.0.total_cmp(&other.0))
            .unwrap_or((stay, self.line));
        if line == self.line || cost > stay - WORTH_MOVING {
            let arrived = (sight.across - self.line).abs() < 0.2;
            let announced = self.leaving.is_some_and(|to| to.shown >= NOTICE);
            if (arrived || !announced) && !self.holds_the_arm(seconds) {
                self.leaving = None;
            }
            return;
        }
        let side = Side::of(line - self.line);
        if self.leaving.is_some_and(|to| to.side != side) && self.holds_the_arm(seconds) {
            return;
        }
        let overtakes = !self.yields()
            && sight.bikes.iter().any(|bike| self.slows(bike) && self.touches(self.line, bike));
        match &mut self.leaving {
            Some(to) if to.side == side => to.shown += seconds,
            _ => self.leaving = Some(Move { side, overtakes, shown: 0.0 }),
        }
        if self.leaving.is_some_and(|to| to.shown >= NOTICE) {
            self.line = line;
        }
    }

    /// Whether a bike that goes the same way holds this rider up.
    fn slows(&self, bike: &OtherBike) -> bool {
        let catching_up = self.manner.pace() - bike.speed;
        !bike.faces_me
            && bike.ahead > 0.0
            && catching_up > 1.0
            && bike.ahead < LOOKS_AHEAD.min(FOLLOWS_AT + catching_up * MEETS_WITHIN)
    }

    fn cost_of(&self, line: f32, sight: &Sight) -> f32 {
        let own = self.manner.half_width();
        let mut total =
            (line - self.line).abs() * cost::MOVE + (line - self.home).abs() * cost::AWAY;
        for hazard in sight.hazards {
            let near = (0.0..LOOKS_AHEAD).contains(&hazard.ahead);
            if near && (line - hazard.across).abs() < own + hazard.half_width + self.care {
                total += if hazard.kind == HazardKind::Puddle { cost::PUDDLE } else { cost::SHAKE };
            }
        }
        for bike in sight.bikes {
            let enters = self.sweeps(sight.across, line, bike) && !self.touches(sight.across, bike);
            if beside(sight, bike) && enters {
                total += cost::TOUCH;
            }
            if comes_soon(sight, bike) {
                let too_late = bike.ahead < (sight.speed - bike.speed) * TOO_LATE;
                if enters && too_late {
                    total += cost::TOUCH;
                } else if self.yields() {
                    total += if self.touches(line, bike) || enters {
                        cost::YIELD
                    } else {
                        self.cost_of_side(line, bike)
                    };
                } else if line != self.line && enters {
                    total += cost::RISK;
                }
            } else if self.slows(bike) && self.touches(line, bike) {
                total += cost::WAIT;
            }
        }
        total
    }

    /// What it costs to pass a bike from the front on this side. A rider goes where the other does
    /// not go, and to the right when the other shows nothing.
    fn cost_of_side(&self, line: f32, bike: &OtherBike) -> f32 {
        // The right of someone who faces the rider is on the rider's left.
        let (taken, cost) = match bike.signals.arm_out {
            Some(Side::Right) => (Side::Left, cost::SAME_SIDE),
            Some(Side::Left) => (Side::Right, cost::SAME_SIDE),
            None if self.jammed() => (Side::Left, cost::SAME_SIDE),
            None => (Side::Left, cost::LEFT),
        };
        if Side::of(line - bike.across) == taken { cost } else { 0.0 }
    }
}

/// Whether a bike that goes the same way is next to the rider, or about to be.
fn beside(sight: &Sight, bike: &OtherBike) -> bool {
    let closing = bike.speed - sight.speed;
    let behind = (closing.max(0.0) * 1.5).max(3.0);
    !bike.faces_me && bike.ahead > -behind && bike.ahead < 2.5
}
