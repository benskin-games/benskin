//! The driver kicks an animal away, on foot or from the bike. Free of any engine.
//!
//! Places are seen from the driver: how far ahead and how far to the right, in metres. Times are in
//! seconds.
//!
//! No animal is hurt. A light one lets go, rolls over, lies there for a while
//! ([`lying`](crate::lying)), gets up and runs off. A heavy one only runs off. A
//! kick earns nothing and costs nothing.

use crate::noise::Hearer;

/// How long after the start the shoe is there.
pub const LANDS: f32 = 0.18;
/// How long the shoe stays there.
const STAYS: f32 = 0.06;
/// How long all of it lasts. Nobody kicks twice meanwhile.
pub const LASTS: f32 = 0.62;
/// How long an animal that was kicked runs away. Then it goes home and rests there.
pub const FLEES_FOR: f32 = 4.0;
/// Nobody kicks the same animal again before this time is over, or while it lies there.
pub const SPARED_FOR: f32 = 2.0;

/// How hard the kick pushes the bike the other way: as much as a touch between two bikes at this
/// speed.
pub const PUSHES_THE_BIKE: f32 = 1.5;

/// How far a leg reaches from the middle of the driver, or of the bike.
const LEG: f32 = 1.15;
/// How far ahead and behind he reaches from the bike.
const ALONG_THE_BIKE: (f32, f32) = (1.0, 1.1);
/// Nearer than this to the middle of the bike is under the bike, where no leg gets.
const UNDER_THE_BIKE: f32 = 0.2;
/// An animal that attacks comes closer while he lifts his leg. So he starts for one that is this
/// much farther.
const COMES_CLOSER: f32 = 0.5;

/// Where the driver is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stance {
    /// On his feet. He turns to whoever attacks him.
    Stands,
    /// On the bike. He kicks to the left and to the right, and holds the handlebar.
    Rides,
}

/// An animal near the driver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    /// Which kind it is.
    pub who: Hearer,
    /// How far ahead of him its middle is. Negative is behind.
    pub ahead: f32,
    /// How far to the right its middle is. Negative is left.
    pub right: f32,
    /// Whether it is after him.
    pub attacks: bool,
}

impl Target {
    /// Whether a kick gets there.
    #[must_use]
    pub fn is_in_reach(&self, stance: Stance) -> bool {
        self.is_within(stance, 0.0)
    }

    /// Whether he starts a kick at it.
    fn is_worth_it(&self, stance: Stance) -> bool {
        self.is_within(stance, if self.attacks { COMES_CLOSER } else { 0.0 })
    }

    fn is_within(&self, stance: Stance, more: f32) -> bool {
        let Some(half) = half_length(self.who) else { return false };
        match stance {
            // He does not look for trouble behind his back.
            Stance::Stands if !self.attacks && self.ahead < 0.0 => false,
            Stance::Stands => self.ahead.hypot(self.right) < LEG + half + more,
            Stance::Rides => {
                let (ahead, behind) = ALONG_THE_BIKE;
                (-behind - more..=ahead + more).contains(&self.ahead)
                    && (UNDER_THE_BIKE..LEG + half + more).contains(&self.right.abs())
            }
        }
    }
}

/// Which of these he kicks at: the nearest one that attacks him, or else the nearest one.
#[must_use]
pub fn choose(stance: Stance, near: &[Target]) -> Option<usize> {
    let far = |it: &Target| it.ahead.hypot(it.right);
    let worth_it = near.iter().enumerate().filter(|(_, it)| it.is_worth_it(stance));
    worth_it
        .min_by(|(_, one), (_, other)| {
            other.attacks.cmp(&one.attacks).then(far(one).total_cmp(&far(other)))
        })
        .map(|(at, _)| at)
}

/// Half the length of an animal, in metres. He never kicks people.
fn half_length(who: Hearer) -> Option<f32> {
    match who {
        Hearer::Person | Hearer::Child | Hearer::Driver => None,
        Hearer::Fowl | Hearer::Cat | Hearer::Egret => Some(0.15),
        Hearer::Dog | Hearer::Goat | Hearer::Pig => Some(0.35),
        Hearer::Zebu | Hearer::Donkey | Hearer::Camel => Some(0.8),
    }
}

/// How high above the ground the shoe meets this animal, in metres.
#[must_use]
pub fn height(who: Hearer) -> f32 {
    match who {
        Hearer::Fowl | Hearer::Cat | Hearer::Egret => 0.2,
        Hearer::Zebu | Hearer::Donkey | Hearer::Camel => 0.75,
        _ => 0.4,
    }
}

/// Whether a kick rolls this animal over. A heavy one stays on its feet.
#[must_use]
pub fn rolls(who: Hearer) -> bool {
    matches!(who, Hearer::Dog | Hearer::Goat | Hearer::Fowl | Hearer::Cat | Hearer::Egret)
}

/// One kick.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Kick {
    /// Since it began.
    pub since: f32,
}

impl Kick {
    /// Lets some `seconds` pass. Returns whether the shoe gets there in this step.
    pub fn step(&mut self, seconds: f32) -> bool {
        let before = self.since;
        self.since += seconds;
        before < LANDS && self.since >= LANDS
    }

    /// Whether the shoe has been there.
    #[must_use]
    pub fn has_landed(&self) -> bool {
        self.since >= LANDS
    }

    /// Whether both feet are back.
    #[must_use]
    pub fn is_over(&self) -> bool {
        self.since >= LASTS
    }

    /// How far the shoe is on its way: 0 where it rests, 1 where it hits. It gets faster until it hits,
    /// and comes back gently.
    #[must_use]
    pub fn reach(&self) -> f32 {
        let since = self.since.max(0.0);
        if since < LANDS {
            (since / LANDS).powf(1.6)
        } else if since < LANDS + STAYS {
            1.0
        } else {
            let left = (1.0 - (since - LANDS - STAYS) / (LASTS - LANDS - STAYS)).max(0.0);
            left * left * (3.0 - 2.0 * left)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Stance::{Rides, Stands},
        *,
    };

    fn dog(ahead: f32, right: f32) -> Target {
        Target { who: Hearer::Dog, ahead, right, attacks: true }
    }

    #[test]
    fn a_dog_that_bites_beside_the_bike_is_in_reach_on_both_sides() {
        for right in [-0.72, 0.72] {
            assert!(dog(-0.55, right).is_in_reach(Rides));
        }
    }

    #[test]
    fn from_the_bike_he_does_not_reach_what_is_behind_before_or_far_beside_it() {
        for (ahead, right) in [(-2.5, 0.7), (2.5, 0.7), (0.0, 2.2), (0.5, 0.0)] {
            assert!(!dog(ahead, right).is_in_reach(Rides), "{ahead} {right}");
        }
    }

    #[test]
    fn on_foot_he_turns_to_whoever_attacks_and_leaves_others_behind_him_alone() {
        let behind = dog(-1.0, 0.0);
        assert!(behind.is_in_reach(Stands));
        assert!(!Target { attacks: false, ..behind }.is_in_reach(Stands));
        assert!(Target { attacks: false, ..dog(1.0, 0.0) }.is_in_reach(Stands));
    }

    #[test]
    fn nobody_kicks_people() {
        for who in [Hearer::Person, Hearer::Child, Hearer::Driver] {
            let someone = Target { who, ahead: 0.5, right: 0.5, attacks: true };
            assert_eq!(choose(Stands, &[someone]), None);
            assert_eq!(choose(Rides, &[someone]), None);
        }
    }

    #[test]
    fn whoever_attacks_comes_first_and_then_the_nearest() {
        let calm = Target { attacks: false, ..dog(0.5, 0.0) };
        assert_eq!(choose(Stands, &[calm, dog(0.0, 1.2), dog(0.0, -1.0)]), Some(2));
        assert_eq!(choose(Stands, &[calm]), Some(0));
        assert_eq!(choose(Stands, &[]), None);
    }

    #[test]
    fn he_lifts_his_leg_before_an_attacker_is_there() {
        let comes = dog(0.0, 1.8);
        assert!(!comes.is_in_reach(Rides));
        assert_eq!(choose(Rides, &[comes]), Some(0));
        assert_eq!(choose(Rides, &[Target { attacks: false, ..comes }]), None);
    }

    #[test]
    fn the_shoe_lands_once_and_comes_back() {
        let mut kick = Kick::default();
        let (mut landed, mut farthest) = (0, 0.0_f32);
        while !kick.is_over() {
            landed += u32::from(kick.step(1.0 / 64.0));
            farthest = farthest.max(kick.reach());
        }
        assert_eq!((landed, farthest), (1, 1.0));
        assert!(kick.reach() < 0.01);
    }
}
