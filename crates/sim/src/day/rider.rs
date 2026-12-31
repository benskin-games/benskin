//! How a simulated rider decides at a police check.

use fastrand::Rng;

use super::{
    AfterAHit, CLUE_READING_CHANCE, CLUE_READING_CHANCE_IN_A_HURRY, Care, Drinks, Driver,
    FallenPole, Moves, SecondClient, Shortcuts, Trust,
};
use crate::checkpoint::{Officer, Response};

/// How a simulated rider decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rider {
    /// Stops at every checkpoint.
    AlwaysStops,
    /// Bargains at every checkpoint.
    AlwaysNegotiates,
    /// Flees every checkpoint.
    AlwaysFlees,
    /// Reads the clues, and is wrong one time in five.
    ReadsClues,
    /// Turns off before every checkpoint, onto a bad road around it. Stops for a second officer.
    AlwaysTurnsOff,
    /// Turns off as well, and reads the clues of a second officer.
    TurnsOffThenReads,
}

impl Rider {
    /// Every way of deciding.
    pub const ALL: [Self; 6] = [
        Self::AlwaysStops,
        Self::AlwaysNegotiates,
        Self::AlwaysFlees,
        Self::ReadsClues,
        Self::AlwaysTurnsOff,
        Self::TurnsOffThenReads,
    ];

    pub(super) fn turns_off(self) -> bool {
        matches!(self, Self::AlwaysTurnsOff | Self::TurnsOffThenReads)
    }

    /// The answer to an officer whom they meet.
    pub(super) fn at_checkpoint(self, officer: Officer, warned: bool, rng: &mut Rng) -> Response {
        let reads = if warned { CLUE_READING_CHANCE } else { CLUE_READING_CHANCE_IN_A_HURRY };
        match self {
            Self::AlwaysStops | Self::AlwaysTurnsOff => Response::Stop,
            Self::AlwaysNegotiates => Response::Negotiate,
            Self::AlwaysFlees => Response::Flee,
            Self::ReadsClues | Self::TurnsOffThenReads if rng.f32() >= reads => Response::Stop,
            Self::ReadsClues | Self::TurnsOffThenReads => match officer {
                Officer::Honest => Response::Stop,
                Officer::Corrupt => Response::Negotiate,
                Officer::Impostor => Response::Flee,
            },
        }
    }
}

impl From<Rider> for Driver {
    /// A bare bike, no money, and no purchase.
    fn from(rider: Rider) -> Self {
        Self {
            rider,
            kit: Default::default(),
            wallet: Default::default(),
            buys: None,
            broken: Default::default(),
            repairs_at_once: false,
            habit: Default::default(),
            sleeps: None,
            loan: Default::default(),
            forgets_the_light: false,
            manners: Default::default(),
            respect: Default::default(),
            trust: Trust::ReadsClues,
            shortcuts: Shortcuts::Never,
            owners: Default::default(),
            second: SecondClient::Never,
            drinks: Drinks::Never,
            moves: Moves::Never,
            care: Care::default(),
            pole: FallenPole::GoesAround,
            closed: None,
            after_a_hit: AfterAHit::Pays,
            is_wanted: false,
        }
    }
}
