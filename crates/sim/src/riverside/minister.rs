//! The fish that speaks: a former minister, in a suit. He makes great speeches, and whoever stops to
//! listen loses a share of the cash that they carry.
//!
//! No button asks for a choice. To ride on is to refuse him, also in the middle of his speech. Who has
//! the money on the phone loses nothing. Only someone who fishes, and rides with the driver after a
//! theft, can end this.

use super::{Bond, End};
use crate::tariffs::Tariffs;

/// He speaks with a driver who is this close, in metres.
pub const HEARS: f32 = 13.0;
/// A driver slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.5;
/// How long the driver stands there before he takes it for interest, in seconds.
const LISTENS: f32 = 0.8;
/// How long his speech is, in seconds. Until then, the driver can still ride off.
const SPEECH: f32 = 4.5;
/// How long he stays for his last words, in seconds.
const LAST_WORDS: f32 = 3.2;
/// He gives up on a driver who is further away than this, in metres, or who lets him wait for so many
/// seconds.
const TOO_FAR: f32 = 55.0;
const TOO_LONG: f32 = 40.0;

/// What he sees of the driver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// How far away the driver is, in metres.
    pub away: f32,
    /// In metres per second.
    pub speed: f32,
    /// Whether [there is anything to take](takes).
    pub has_cash: bool,
    /// Whether someone who fishes came with the driver.
    pub with_a_fisherman: bool,
}

/// What he does now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// He begins his speech.
    Promises,
    /// The meeting is decided. After a word or two, he is gone.
    Ends(End),
    /// He goes under.
    Dives,
}

/// Where the meeting is.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// He called, and waits. The driver has stood beside him for so long, in seconds.
    Calls {
        stood: f32,
    },
    Speaks,
    LastWords,
    Gone,
}

/// One meeting with him, from his first word on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meeting {
    stage: Stage,
    /// How long this stage lasts already, in seconds.
    since: f32,
}

impl Default for Meeting {
    fn default() -> Self {
        Self { stage: Stage::Calls { stood: 0.0 }, since: 0.0 }
    }
}

impl Meeting {
    fn turns_to(&mut self, stage: Stage, act: Act) -> Option<Act> {
        *self = Self { stage, since: 0.0 };
        Some(act)
    }

    /// The next moment of the meeting, `seconds` after the last one.
    pub fn go(&mut self, look: Look, seconds: f32, bond: &Bond) -> Option<Act> {
        self.since += seconds;
        match &mut self.stage {
            Stage::Calls { stood } => {
                let listens = look.away < HEARS && look.speed < STOPPED;
                *stood = if listens { *stood + seconds } else { 0.0 };
                if *stood >= LISTENS {
                    return if look.with_a_fisherman && bond.wants_revenge() {
                        self.turns_to(Stage::LastWords, Act::Ends(End::Caught))
                    } else if look.has_cash {
                        self.turns_to(Stage::Speaks, Act::Promises)
                    } else {
                        self.turns_to(Stage::LastWords, Act::Ends(End::Lied))
                    };
                }
                let gives_up = look.away > TOO_FAR || self.since > TOO_LONG;
                gives_up.then(|| self.turns_to(Stage::LastWords, Act::Ends(End::Ignored)))?
            }
            Stage::Speaks if look.away > HEARS => {
                self.turns_to(Stage::LastWords, Act::Ends(End::Ignored))
            }
            Stage::Speaks if self.since >= SPEECH => {
                self.turns_to(Stage::LastWords, Act::Ends(End::Stole))
            }
            Stage::LastWords if self.since >= LAST_WORDS => self.turns_to(Stage::Gone, Act::Dives),
            Stage::Speaks | Stage::LastWords | Stage::Gone => None,
        }
    }
}

/// What he takes from this much cash, for a `roll` between 0 and 1, in whole coins. Nothing when the
/// driver has less than one coin.
#[must_use]
pub fn takes(cash: i64, roll: f32, tariffs: &Tariffs) -> i64 {
    let coin = tariffs.income.coin;
    if cash < coin {
        return 0;
    }
    let fish = &tariffs.fish;
    let share = f64::from(fish.least + (fish.most - fish.least) * roll.clamp(0.0, 1.0));
    let coins = (cash as f64 * share / coin as f64).round() as i64;
    (coins * coin).clamp(coin, cash)
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 0.1;
    const STANDS: Look = Look { away: 6.0, speed: 0.0, has_cash: true, with_a_fisherman: false };

    fn robbed() -> Bond {
        Bond::default().after(End::Stole, 0)
    }

    /// What happens while the driver does this, for so many seconds.
    fn acts(meeting: &mut Meeting, look: Look, seconds: f32, bond: &Bond) -> Vec<Act> {
        let steps = (seconds / STEP) as u32;
        (0..steps).filter_map(|_| meeting.go(look, STEP, bond)).collect()
    }

    #[test]
    fn who_listens_to_the_end_loses_money() {
        let mut meeting = Meeting::default();
        let all = acts(&mut meeting, STANDS, 20.0, &Bond::default());
        assert_eq!(all, [Act::Promises, Act::Ends(End::Stole), Act::Dives]);
    }

    #[test]
    fn who_rides_off_in_the_middle_of_the_speech_keeps_everything() {
        let mut meeting = Meeting::default();
        assert_eq!(acts(&mut meeting, STANDS, 3.0, &Bond::default()), [Act::Promises]);
        let leaves = Look { away: HEARS + 1.0, speed: 8.0, ..STANDS };
        let all = acts(&mut meeting, leaves, 20.0, &Bond::default());
        assert_eq!(all, [Act::Ends(End::Ignored), Act::Dives]);
    }

    #[test]
    fn who_never_stops_hears_nothing_more() {
        let mut meeting = Meeting::default();
        let passes = Look { speed: 8.0, ..STANDS };
        assert_eq!(acts(&mut meeting, passes, 10.0, &Bond::default()), []);
        let far = Look { away: TOO_FAR + 1.0, ..passes };
        let all = acts(&mut meeting, far, 5.0, &Bond::default());
        assert_eq!(all, [Act::Ends(End::Ignored), Act::Dives]);
    }

    #[test]
    fn without_cash_he_only_promises_a_secret() {
        let mut meeting = Meeting::default();
        let all = acts(&mut meeting, Look { has_cash: false, ..STANDS }, 20.0, &Bond::default());
        assert_eq!(all, [Act::Ends(End::Lied), Act::Dives]);
    }

    #[test]
    fn a_fisherman_catches_him_only_after_a_theft() {
        let with = Look { with_a_fisherman: true, ..STANDS };
        let first = acts(&mut Meeting::default(), with, 20.0, &Bond::default());
        assert!(first.contains(&Act::Ends(End::Stole)));
        let next = acts(&mut Meeting::default(), with, 20.0, &robbed());
        assert_eq!(next, [Act::Ends(End::Caught), Act::Dives]);
        let alone = acts(&mut Meeting::default(), STANDS, 20.0, &robbed());
        assert!(alone.contains(&Act::Ends(End::Stole)));
    }

    #[test]
    fn he_takes_a_share_between_the_two_limits() {
        let tariffs = Tariffs::shipped().unwrap();
        let cash = 10_000;
        let [low, high] = [0.0, 1.0].map(|roll| takes(cash, roll, &tariffs));
        assert_eq!(low, (cash as f32 * tariffs.fish.least).round() as i64);
        assert_eq!(high, (cash as f32 * tariffs.fish.most).round() as i64);
        assert!((low..high).contains(&takes(cash, 0.5, &tariffs)));
    }

    #[test]
    fn he_never_takes_more_than_there_is_and_leaves_a_debt_alone() {
        let tariffs = Tariffs::shipped().unwrap();
        let coin = tariffs.income.coin;
        for cash in [-500, 0, coin - 1] {
            assert_eq!(takes(cash, 1.0, &tariffs), 0);
        }
        for cash in [coin, coin + 1, 3 * coin, 777] {
            let taken = takes(cash, 0.0, &tariffs);
            assert!((coin..=cash).contains(&taken) && taken % coin == 0, "{taken} of {cash}");
        }
    }
}
