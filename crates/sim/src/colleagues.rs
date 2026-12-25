//! What the other moto-taxi riders think of the driver, and what comes of it. Free of any engine.
//!
//! They want the same clients. A driver who is fair makes colleagues of them, and one who is not
//! makes rivals. Any rule that asks whether a colleague helps calls [`Respect::helps`]: a police
//! check, a parked bike, a chase or a tool on the roadside. None has a rule of its own.
//!
//! No screen shows a number. The player reads it in a greeting, an insult or a warning.

/// The most that one can think of the driver, for good or for bad.
const MOST: i8 = 10;
/// From here on, the others call the driver a colleague.
const FAIR: i8 = 3;
/// From here down, they call him a rival.
const UNFAIR: i8 = -3;
/// How often riders help someone they do not know yet.
const HELPS_A_STRANGER: f32 = 0.6;
/// How often a rider cuts in while a rival, and while a stranger, talks to a client.
const CUTS_IN: (f32, f32) = (0.6, 0.1);

/// Something that the driver did, and that riders talk about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Deed {
    /// He left a client to a rider who was there too.
    GaveWay,
    /// He stopped for a rider who had broken down.
    Helped,
    /// He rode past a rider who had broken down.
    RodePast,
    /// He took a client who was already bargaining with another rider.
    Stole,
    /// He went ahead of those who waited in the queue.
    JumpedTheQueue,
}

impl Deed {
    /// How much it changes what they think. Trust goes faster than it comes.
    fn weight(self) -> i8 {
        match self {
            Self::GaveWay => 1,
            Self::Helped => 2,
            Self::RodePast => -1,
            Self::Stole | Self::JumpedTheQueue => -2,
        }
    }
}

/// What the other riders call the driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Opinion {
    /// He is fair.
    Colleague,
    /// They do not know yet.
    Stranger,
    /// He is not fair.
    Rival,
}

/// What the other riders remember of the driver. It stays from one day to the next.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Respect(i8);

impl Respect {
    /// What they think after the driver did this.
    #[must_use]
    pub fn after(self, deed: Deed) -> Self {
        Self((self.0 + deed.weight()).clamp(-MOST, MOST))
    }

    /// What they call the driver.
    #[must_use]
    pub fn opinion(self) -> Opinion {
        match self.0 {
            FAIR.. => Opinion::Colleague,
            ..=UNFAIR => Opinion::Rival,
            _ => Opinion::Stranger,
        }
    }

    /// Whether a rider helps the driver now, for a `roll` between 0 and 1.
    #[must_use]
    pub fn helps(self, roll: f32) -> bool {
        match self.opinion() {
            Opinion::Colleague => true,
            Opinion::Stranger => roll < HELPS_A_STRANGER,
            Opinion::Rival => false,
        }
    }

    /// Whether a rider cuts in when the driver wants a client, for a `roll` between 0 and 1. A
    /// colleague never does.
    #[must_use]
    pub fn cuts_in(self, roll: f32) -> bool {
        match self.opinion() {
            Opinion::Colleague => false,
            Opinion::Stranger => roll < CUTS_IN.1,
            Opinion::Rival => roll < CUTS_IN.0,
        }
    }

    /// The text that the game saves.
    #[must_use]
    pub fn to_text(self) -> String {
        format!("respect {}\n", self.0)
    }

    /// Reads the saved text. One that cannot be read starts again from a stranger.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let saved = text.lines().find_map(|line| line.trim().strip_prefix("respect "));
        Self(saved.and_then(|value| value.parse().ok()).unwrap_or(0_i8).clamp(-MOST, MOST))
    }
}

/// What the driver does about a client whom another rider wants too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Go for the client.
    Race,
    /// Leave the client to the other one.
    GiveWay,
}

/// How it ended for the driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contested {
    /// Whether the client gets on the driver's bike.
    pub has_client: bool,
    /// What the others will tell of it.
    pub deed: Option<Deed>,
}

/// Two bikes for one client. The first who stops bargains with the client, and to take a client
/// who bargains is theft. `is_first` tells whether that is the driver, `cuts_in` whether the other
/// one then takes the client from him, and `in_time` whether a thief is there before the client is
/// on the other bike.
#[must_use]
pub fn contest(answer: Answer, is_first: bool, cuts_in: bool, in_time: bool) -> Contested {
    match (answer, is_first) {
        (Answer::GiveWay, _) => Contested { has_client: false, deed: Some(Deed::GaveWay) },
        (Answer::Race, true) => Contested { has_client: !cuts_in, deed: None },
        (Answer::Race, false) => Contested { has_client: in_time, deed: Some(Deed::Stole) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEEDS: [Deed; 5] =
        [Deed::GaveWay, Deed::Helped, Deed::RodePast, Deed::Stole, Deed::JumpedTheQueue];

    fn after(deeds: &[Deed]) -> Respect {
        deeds.iter().fold(Respect::default(), |respect, &deed| respect.after(deed))
    }

    #[test]
    fn a_fair_driver_becomes_a_colleague_who_is_always_helped() {
        let fair = after(&[Deed::GaveWay, Deed::Helped]);
        assert_eq!(fair.opinion(), Opinion::Colleague);
        assert!(fair.helps(1.0) && !fair.cuts_in(0.0));
    }

    #[test]
    fn an_unfair_driver_becomes_a_rival_whom_nobody_helps() {
        let unfair = after(&[Deed::Stole, Deed::JumpedTheQueue]);
        assert_eq!(unfair.opinion(), Opinion::Rival);
        assert!(!unfair.helps(0.0) && unfair.cuts_in(0.5));
    }

    #[test]
    fn nobody_is_judged_on_one_deed() {
        for deed in DEEDS {
            assert_eq!(after(&[deed]).opinion(), Opinion::Stranger, "{deed:?}");
        }
        let stranger = Respect::default();
        assert!(stranger.helps(0.2) && !stranger.helps(0.8));
        assert!(stranger.cuts_in(0.0) && !stranger.cuts_in(0.5));
    }

    #[test]
    fn a_driver_who_changes_is_forgiven_and_one_who_turns_bad_is_not_trusted_for_long() {
        let worst = after(&[Deed::Stole; 50]);
        let better = [Deed::GaveWay; 13].iter().fold(worst, |it, &deed| it.after(deed));
        assert_eq!(better.opinion(), Opinion::Colleague);
        let best = after(&[Deed::Helped; 50]);
        let worse = [Deed::Stole; 7].iter().fold(best, |it, &deed| it.after(deed));
        assert_eq!(worse.opinion(), Opinion::Rival);
    }

    #[test]
    fn what_they_think_comes_back_from_the_text() {
        for respect in [after(&[Deed::Stole; 50]), after(&[]), after(&[Deed::Helped; 2])] {
            assert_eq!(Respect::from_text(&respect.to_text()), respect);
        }
    }

    #[test]
    fn a_damaged_text_never_gives_more_than_the_best_deeds() {
        for text in ["", "respect", "respect lots", "respect 900", "noise 4"] {
            assert_eq!(Respect::from_text(text), Respect::default(), "{text}");
        }
        assert_eq!(Respect::from_text("noise 4\nrespect 100\n"), after(&[Deed::Helped; 50]));
    }

    #[test]
    fn whoever_stops_first_has_the_client_and_is_fair() {
        let won = contest(Answer::Race, true, false, false);
        assert_eq!(won, Contested { has_client: true, deed: None });
        let lost = contest(Answer::Race, true, true, true);
        assert_eq!(lost, Contested { has_client: false, deed: None });
    }

    #[test]
    fn a_client_who_already_bargains_can_only_be_stolen() {
        for in_time in [true, false] {
            let stolen = contest(Answer::Race, false, false, in_time);
            assert_eq!(stolen, Contested { has_client: in_time, deed: Some(Deed::Stole) });
        }
    }

    #[test]
    fn giving_way_costs_the_client_and_is_remembered() {
        for is_first in [true, false] {
            let left = contest(Answer::GiveWay, is_first, false, true);
            assert_eq!(left, Contested { has_client: false, deed: Some(Deed::GaveWay) });
        }
    }
}
