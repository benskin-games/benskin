//! The game at the counter: the glass sways, and the player lifts it when it is over the mouth.
//!
//! Nobody wins it. A good sip makes him drunker, a bad one spills what he paid for, and each glass
//! sways more than the one before.

use super::{Drink, Drunk};

/// How many times the player lifts one glass.
pub const SIPS: u8 = 3;
/// How fast the hand of a sober man sways, in radians per second.
const SWAYS: f32 = 1.9;
/// How much faster for each beer.
const SWAYS_MORE: f32 = 0.45;
/// How far from the mouth a sober man still drinks, as a share of the whole sway.
const MOUTH: f32 = 0.34;
/// How much smaller that gets for each beer, and the smallest, so that a glass is never impossible.
const MISSES: f32 = 0.04;
const SMALLEST_MOUTH: f32 = 0.12;
/// The second sway of the hand has this speed and this size next to the first one, so that the
/// player cannot count.
const TREMBLES: (f32, f32) = (2.3, 0.35);

/// What one lift of the glass did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sip {
    /// He drank a part of the glass.
    Drinks,
    /// It went over his shirt.
    Spills,
}

/// A glass on the counter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glass {
    drink: Drink,
    drunk: Drunk,
    left: u8,
    spilt: u8,
    /// How far the first sway is, in radians.
    sway: f32,
}

impl Glass {
    /// A full glass for a driver who is this drunk.
    #[must_use]
    pub fn new(drink: Drink, drunk: Drunk) -> Self {
        Self { drink, drunk, left: SIPS, spilt: 0, sway: 0.0 }
    }

    /// What is in it.
    #[must_use]
    pub fn drink(&self) -> Drink {
        self.drink
    }

    /// How many sips are left.
    #[must_use]
    pub fn left(&self) -> u8 {
        self.left
    }

    /// How many sips went over his shirt.
    #[must_use]
    pub fn spilt(&self) -> u8 {
        self.spilt
    }

    /// The hand sways for some seconds.
    pub fn later(&mut self, seconds: f32) {
        self.sway += (SWAYS + SWAYS_MORE * self.drunk.beers()) * seconds;
    }

    /// How far the glass is beside the mouth, from -1 to 1.
    #[must_use]
    pub fn aside(&self) -> f32 {
        let (faster, size) = TREMBLES;
        (self.sway.cos() + size * (faster * self.sway).sin()) / (1.0 + size)
    }

    /// How far beside the mouth he still drinks, from 0 to 1.
    #[must_use]
    pub fn mouth(&self) -> f32 {
        (MOUTH - MISSES * self.drunk.beers()).max(SMALLEST_MOUTH)
    }

    /// The player lifts the glass now. An empty glass does nothing.
    pub fn lift(&mut self) -> Option<Sip> {
        self.left = self.left.checked_sub(1)?;
        if self.aside().abs() <= self.mouth() {
            self.drunk = self.drunk.with(self.drink, 1.0 / f32::from(SIPS));
            Some(Sip::Drinks)
        } else {
            self.spilt += 1;
            Some(Sip::Spills)
        }
    }

    /// How drunk he is now.
    #[must_use]
    pub fn drunk(&self) -> Drunk {
        self.drunk
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;

    fn over_the_mouth(mut glass: Glass) -> Glass {
        for _ in 0..1_000 {
            if glass.aside().abs() < glass.mouth() {
                return glass;
            }
            glass.later(STEP);
        }
        panic!("the glass never comes to the mouth: {glass:?}");
    }

    /// Share of the time in which a lift is a good one.
    fn easy(beers: f32) -> f32 {
        let mut glass = Glass::new(Drink::Beer, Drunk::after(beers));
        let good = (0..10_000).filter(|_| {
            glass.later(STEP);
            glass.aside().abs() <= glass.mouth()
        });
        good.count() as f32 / 10_000.0
    }

    #[test]
    fn a_whole_beer_makes_him_one_beer_drunker() {
        let mut glass = Glass::new(Drink::Beer, Drunk::SOBER);
        for _ in 0..SIPS {
            glass = over_the_mouth(glass);
            assert_eq!(glass.lift(), Some(Sip::Drinks));
        }
        assert!((glass.drunk().beers() - 1.0).abs() < 1e-5);
        assert_eq!(glass.lift(), None);
    }

    #[test]
    fn a_glass_beside_the_mouth_spills_and_is_still_paid() {
        let mut glass = Glass::new(Drink::Spirit, Drunk::SOBER);
        assert!(glass.aside() > glass.mouth());
        assert_eq!(glass.lift(), Some(Sip::Spills));
        assert_eq!((glass.left(), glass.spilt(), glass.drunk()), (SIPS - 1, 1, Drunk::SOBER));
    }

    #[test]
    fn it_gets_harder_with_each_beer_and_never_impossible() {
        let shares = [0.0, 2.0, 4.5].map(easy);
        assert!(shares[0] > shares[1] && shares[1] > shares[2], "{shares:?}");
        assert!(shares[0] < 0.5 && shares[2] > 0.05, "{shares:?}");
    }

    #[test]
    fn the_glass_stays_between_its_sides() {
        let mut glass = Glass::new(Drink::Beer, Drunk::after(3.0));
        for _ in 0..5_000 {
            glass.later(STEP);
            assert!(glass.aside().abs() <= 1.0);
        }
    }
}
