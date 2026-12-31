//! What a police check tells the rest of the game.

use benskin_sim::{
    Outcome,
    checkpoint::{Officer, Response},
};
use bevy::prelude::*;

/// The player answered a check.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checked {
    /// Who it was.
    pub officer: Officer,
    /// What the player did.
    pub response: Response,
    /// Whether the officers saw them ride in the rain without a light.
    pub lacks_light: bool,
    /// Whether the driver smelt of alcohol.
    pub smells: bool,
    /// Whether it took the price of a flight after a hit on someone.
    pub fled: bool,
    /// What it cost.
    pub outcome: Outcome,
}
