//! A ride with a stranger on the seat: what the driver does tells his answer.

use crate::{
    map::Map,
    passenger::{Stage, THERE, Trip},
};

/// A stranger talks to the driver for this long before they get on, in seconds: the time to hear
/// where they go, and to ride on.
pub const TALKS: f32 = 2.5;
/// A driver who stops this far from the middle of the road pulled over, in metres.
pub const PULLED_OVER: f32 = 3.0;
/// He stays there for this long before the stranger gets off, in seconds.
const LETS_OFF: f32 = 2.5;
/// Whoever just got on does not get off again before the bike went this far, in metres.
const SET_OFF: f32 = 15.0;
/// A bike slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.5;
/// The second bike shows this long after the start, in seconds.
const FOLLOWS_AFTER: f32 = 4.0;
/// Someone vague names the next place this far from the first one, in metres. It is before the place
/// where a client pays.
const FURTHER_ON: f32 = 2.0 * THERE;
/// The light of a crossroads reaches this far, in metres.
const LIT: f32 = 16.0;
/// A bandit who was seen gets off as soon as the bike is slower than this, in metres per second.
const HOPS_OFF: f32 = 4.0;

/// What the driver does with a stranger on the seat, for one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    /// How far the place where they said they go is, in metres.
    pub away: f32,
    /// How far the nearest lit crossroads is, in metres.
    pub from_the_lights: f32,
    /// How far the bike is from the middle of the road, in metres.
    pub aside: f32,
    /// How fast the bike is, in metres per second.
    pub speed: f32,
    /// How long this moment lasts, in seconds.
    pub seconds: f32,
}

/// How far `at` is from the middle of the nearest road, in metres.
#[must_use]
pub fn aside(map: &Map, at: (f32, f32)) -> f32 {
    let from = |(x, z): (f32, f32)| (x - at.0).hypot(z - at.1);
    map.streets.iter().map(|street| from(street.nearest(at.0, at.1))).fold(f32::MAX, f32::min)
}

/// How far `at` is from the nearest lit crossroads, in metres.
#[must_use]
pub fn from_the_lights(map: &Map, at: (f32, f32)) -> f32 {
    map.lit.iter().map(|(x, z)| (x - at.0).hypot(z - at.1)).fold(f32::MAX, f32::min)
}

/// What happens now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moment {
    /// The second bike comes up behind.
    SecondBike,
    /// "And then a bit further": a vague stranger names another place.
    FurtherOn,
    /// The bandit sees the lights, and wants to get off.
    WantsOff,
    /// The bandit gets off where there is light.
    GivesUp,
    /// The driver pulled over, and the stranger gets off.
    LetOff,
    /// The bandit is where he wanted to be.
    Robs,
}

/// A stranger on their ride.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ride {
    stranger: super::Stranger,
    trip: Trip,
    ridden: f32,
    /// How long the bike has been moving, in seconds.
    lasted: f32,
    /// How long the driver has been pulled over, in seconds.
    pulled_over: f32,
    followed: bool,
    further_on: bool,
    /// Whether they have been away from the lights: they may get on at a lit crossroads.
    was_in_the_dark: bool,
    wants_off: bool,
}

impl Ride {
    /// This stranger gets on.
    #[must_use]
    pub fn new(stranger: super::Stranger) -> Self {
        Self {
            stranger,
            trip: Trip::default(),
            ridden: 0.0,
            lasted: 0.0,
            pulled_over: 0.0,
            followed: false,
            further_on: false,
            was_in_the_dark: false,
            wants_off: false,
        }
    }

    /// Who it is.
    #[must_use]
    pub fn stranger(&self) -> super::Stranger {
        self.stranger
    }

    /// Whether they still have to name the place where they really go.
    #[must_use]
    pub fn has_more_to_say(&self) -> bool {
        self.stranger.clues.vague && !self.further_on
    }

    /// The driver rides on for a moment. Returns what happens, if anything does.
    pub fn go(&mut self, step: Step) -> Option<Moment> {
        let speed = step.speed.abs();
        self.ridden += speed * step.seconds;
        if speed > STOPPED {
            self.lasted += step.seconds;
        }
        self.was_in_the_dark |= step.from_the_lights > LIT;

        let clues = self.stranger.clues;
        if clues.followed && !self.followed && self.lasted > FOLLOWS_AFTER {
            self.followed = true;
            return Some(Moment::SecondBike);
        }
        if self.stranger.is_bandit {
            if !self.wants_off && self.was_in_the_dark && step.from_the_lights <= LIT {
                self.wants_off = true;
                return Some(Moment::WantsOff);
            }
            if self.wants_off && speed < HOPS_OFF {
                return Some(Moment::GivesUp);
            }
        }
        if self.has_more_to_say() {
            if step.away < FURTHER_ON {
                self.further_on = true;
                return Some(Moment::FurtherOn);
            }
        } else if self.stranger.is_bandit
            && !self.wants_off
            && self.trip.ride(step.away, step.speed) == Stage::Pays
        {
            return Some(Moment::Robs);
        }

        let is_out = speed <= STOPPED && step.aside >= PULLED_OVER && self.ridden > SET_OFF;
        self.pulled_over = if is_out { self.pulled_over + step.seconds } else { 0.0 };
        (self.pulled_over >= LETS_OFF).then_some(Moment::LetOff)
    }
}
