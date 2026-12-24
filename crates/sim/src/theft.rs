//! A parked bike can be stolen while the driver is on foot.
//!
//! The thief never surprises anyone. He first hangs around the bike, then works on it with a noise,
//! and only then rides off. He leaves as soon as the driver or a colleague looks after the bike.
//! Which places are safe is in [`place`]. What happens once he rides off is in [`flight`], and what
//! follows a lost bike in [`loan`].
//!
//! Times are in seconds and lengths in metres.

pub mod flight;
pub mod loan;
pub mod place;

/// A driver this close to his bike keeps an eye on it, unless he counts money.
pub const IN_SIGHT: f32 = 4.0;
/// How long the thief hangs around the bike before he touches it: the clue.
pub const CLUE: f32 = 7.0;
/// How long he makes a noise on a bike without a padlock before he rides off.
pub const NOISE: f32 = 5.0;
/// The same on a padlock.
pub const NOISE_ON_A_PADLOCK: f32 = 20.0;
/// How long someone looks after the bike for the money that he gets once.
pub const GUARDED: f32 = 45.0;

/// How often a thief comes by a bike in the dark, with nobody around: once in so many seconds.
const DARK: f32 = 120.0;
/// The same under a lamp or by day.
const LIT: f32 = 480.0;
/// Share of the thieves who still come when someone looks on.
const LOOKED_AT: f32 = 0.4;

/// Who is near the parked bike.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Company {
    /// Nobody.
    #[default]
    Nobody,
    /// Someone who works there. They look on, and guard the bike for money.
    Trader,
    /// Other moto-taxi drivers, who look after the bike for free.
    Colleagues,
}

/// Where the bike stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot {
    /// By day, or under a lamp.
    pub lit: bool,
    /// Who is there.
    pub company: Company,
}

impl Spot {
    /// How many thieves come by in a second, on average.
    fn thieves(self) -> f32 {
        let alone = 1.0 / if self.lit { LIT } else { DARK };
        match self.company {
            Company::Nobody => alone,
            Company::Trader | Company::Colleagues => alone * LOOKED_AT,
        }
    }

    /// Whether a thief dares to work on a padlock here, which takes long.
    fn hides_a_long_noise(self) -> bool {
        !self.lit && self.company == Company::Nobody
    }
}

/// What the thief does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Thief {
    /// Nobody has come yet.
    Away,
    /// He hangs around the bike, since so many seconds.
    HangsAround(f32),
    /// He works on the bike and makes a noise, since so many seconds.
    Works(f32),
    /// He rode off with the bike.
    RodeOff,
    /// He gave up. Nobody else comes during this stop.
    GaveUp,
}

/// What just changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Someone hangs around the bike: the clue.
    SomeoneCame,
    /// A noise comes from the bike. The driver has a few seconds.
    Noise,
    /// The thief left with empty hands.
    GaveUp,
    /// The thief rides off on the bike.
    RodeOff,
}

/// A bike that waits for its driver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parked {
    padlock: bool,
    thief: Thief,
    /// How much danger the bike can stand before a thief comes.
    luck: f32,
    /// How long someone still guards it.
    guarded: f32,
}

impl Parked {
    /// A bike that the driver just left. `chance`, from 0 to 1, decides when a thief comes: a high
    /// one keeps him away for longer.
    #[must_use]
    pub fn new(padlock: bool, chance: f32) -> Self {
        let luck = -(1.0 - chance.clamp(0.0, 0.999)).ln();
        Self { padlock, thief: Thief::Away, luck, guarded: 0.0 }
    }

    /// What the thief does now.
    #[must_use]
    pub fn thief(&self) -> Thief {
        self.thief
    }

    /// Whether someone was paid to look after the bike, and still does.
    #[must_use]
    pub fn is_guarded(&self) -> bool {
        self.guarded > 0.0
    }

    /// Whether the driver can pay someone here to look after the bike now.
    #[must_use]
    pub fn can_be_guarded(&self, spot: Spot) -> bool {
        spot.company == Company::Trader && !self.is_guarded()
    }

    /// Someone looks after the bike from now on, for a while. The caller takes the money.
    pub fn guard(&mut self) {
        self.guarded = GUARDED;
    }

    /// Lets a moment pass. `watched` says whether the driver keeps an eye on the bike, or a client
    /// still sits on it.
    pub fn wait(&mut self, spot: Spot, watched: bool, seconds: f32) -> Option<Event> {
        let is_watched = watched || self.is_guarded();
        self.guarded = (self.guarded - seconds).max(0.0);
        match self.thief {
            Thief::Away => {
                if is_watched {
                    return None;
                }
                self.luck -= spot.thieves() * seconds;
                (self.luck <= 0.0).then(|| self.now(Thief::HangsAround(0.0), Event::SomeoneCame))
            }
            Thief::HangsAround(_) | Thief::Works(_) if is_watched => Some(self.give_up()),
            Thief::HangsAround(since) if since + seconds < CLUE => {
                self.thief = Thief::HangsAround(since + seconds);
                None
            }
            Thief::HangsAround(_) => {
                let too_long = self.padlock && !spot.hides_a_long_noise();
                if spot.company == Company::Colleagues || too_long {
                    Some(self.give_up())
                } else {
                    Some(self.now(Thief::Works(0.0), Event::Noise))
                }
            }
            Thief::Works(since) => {
                let needs = if self.padlock { NOISE_ON_A_PADLOCK } else { NOISE };
                if since + seconds < needs {
                    self.thief = Thief::Works(since + seconds);
                    return None;
                }
                Some(self.now(Thief::RodeOff, Event::RodeOff))
            }
            Thief::RodeOff | Thief::GaveUp => None,
        }
    }

    fn give_up(&mut self) -> Event {
        self.now(Thief::GaveUp, Event::GaveUp)
    }

    fn now(&mut self, thief: Thief, event: Event) -> Event {
        self.thief = thief;
        event
    }
}

#[cfg(test)]
mod tests;
