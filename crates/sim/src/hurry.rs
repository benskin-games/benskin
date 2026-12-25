//! How long a client finds normal for their ride, and how fast they lose patience after that.
//!
//! A careful driver who goes straight there is never late, whoever sits behind. Someone in a
//! hurry minds a detour or a break first.

use crate::comfort::Comfort;

/// A careful driver goes this fast, in metres per second.
const CAREFUL: f32 = 4.2;
/// Time to set off, turn and brake that every client accepts, in seconds.
const ON_THE_WAY: f32 = 10.0;

/// How much the time matters to a client, from their situation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hurry {
    /// Something starts without them.
    Rushed,
    /// They have a full day.
    Busy,
    /// They want to get home.
    Ordinary,
    /// They have all day.
    Unhurried,
}

impl Hurry {
    /// Every hurry, from the shortest patience to the longest.
    pub const ALL: [Self; 4] = [Self::Rushed, Self::Busy, Self::Ordinary, Self::Unhurried];

    /// How many times the ride of a careful driver this client finds normal.
    fn accepts(self) -> f32 {
        match self {
            Self::Rushed => 1.2,
            Self::Busy => 1.5,
            Self::Ordinary => 1.8,
            Self::Unhurried => 2.5,
        }
    }

    /// How long a calm client stays once the ride takes too long, in seconds. They complain
    /// halfway.
    fn stays(self) -> f32 {
        match self {
            Self::Rushed => 30.0,
            Self::Busy => 45.0,
            Self::Ordinary => 60.0,
            Self::Unhurried => 90.0,
        }
    }
}

/// The time that one client gives the driver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Deadline {
    hurry: Hurry,
    /// Before the ride takes too long, in seconds.
    left: f32,
}

/// How long a careful driver needs for this many metres, in seconds.
pub(crate) fn careful_ride(metres: f32) -> f32 {
    metres / CAREFUL + ON_THE_WAY
}

impl Deadline {
    /// For a ride of this many metres along the streets.
    #[must_use]
    pub fn new(hurry: Hurry, metres: f32) -> Self {
        Self { hurry, left: careful_ride(metres) * hurry.accepts() }
    }

    /// Lets time pass. Once the ride takes too long, the client loses patience.
    pub fn pass(&mut self, seconds: f32, client: &mut Comfort) {
        let late = (seconds - self.left).clamp(0.0, seconds);
        self.left = (self.left - seconds).max(0.0);
        client.delay(late / self.hurry.stays());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{comfort::Mood, passenger::RIDE_LENGTH};

    const STEP: f32 = 0.1;

    /// When the client complains and when they get off, in seconds after they got on.
    fn loses_patience(hurry: Hurry, metres: f32, mut client: Comfort) -> (f32, f32) {
        let mut deadline = Deadline::new(hurry, metres);
        let mut elapsed = 0.0;
        let mut until = |mood| {
            while client.mood() != mood {
                deadline.pass(STEP, &mut client);
                elapsed += STEP;
            }
            elapsed
        };
        (until(Mood::Worried), until(Mood::WantsOff))
    }

    #[test]
    fn a_careful_driver_who_goes_straight_there_keeps_everyone_calm() {
        for hurry in Hurry::ALL {
            for metres in [70.0, RIDE_LENGTH, 250.0] {
                let (complains, _) = loses_patience(hurry, metres, Comfort::default());
                assert!(complains > metres / CAREFUL + ON_THE_WAY, "{hurry:?}, {metres} m");
            }
        }
    }

    #[test]
    fn the_more_hurried_client_complains_first_and_leaves_first() {
        let all = Hurry::ALL.map(|hurry| loses_patience(hurry, RIDE_LENGTH, Comfort::default()));
        assert!(all.windows(2).all(|pair| pair[0].0 < pair[1].0 && pair[0].1 < pair[1].1));
    }

    #[test]
    fn the_driver_has_time_to_react_to_the_complaint() {
        for hurry in Hurry::ALL {
            let (complains, leaves) = loses_patience(hurry, RIDE_LENGTH, Comfort::default());
            assert!(leaves - complains > 14.0, "{hurry:?}: {complains}, then {leaves}");
        }
    }

    #[test]
    fn a_longer_way_gives_more_time() {
        let leaves = |metres| loses_patience(Hurry::Rushed, metres, Comfort::default()).1;
        assert!(leaves(160.0) > leaves(90.0));
    }

    #[test]
    fn a_client_under_the_rain_gets_angry_sooner() {
        let leaves = |client| loses_patience(Hurry::Busy, RIDE_LENGTH, client).1;
        assert!(leaves(Comfort::with_patience(0.7)) < leaves(Comfort::default()));
    }

    #[test]
    fn a_long_step_costs_only_the_time_after_the_deadline() {
        let mut client = Comfort::default();
        let mut deadline = Deadline { hurry: Hurry::Rushed, left: 100.0 };
        deadline.pass(110.0, &mut client);
        assert_eq!(client.mood(), Mood::Calm);
        deadline.pass(10.0, &mut client);
        assert_eq!(client.mood(), Mood::Worried);
    }
}
