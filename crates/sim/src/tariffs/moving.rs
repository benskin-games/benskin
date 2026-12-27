//! The prices of a move. Their rule is in [`crate::moving`].

use serde::Deserialize;

/// Money around someone who moves house, or who brings an animal home.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovingTariffs {
    /// Added to the fare for each thing on the rack.
    pub piece: i64,
    /// The same for a large animal.
    pub animal: i64,
    /// The same for a heavy thing that only goes in a box.
    pub heavy: i64,
    /// Kept back for each thing that stayed on the road.
    pub lost: i64,
    /// The same for a large animal.
    pub lost_animal: i64,
    /// The same for a heavy thing.
    pub lost_heavy: i64,
}

impl MovingTariffs {
    /// Nobody moves things for free, and a lost one always costs something.
    pub(super) fn is_valid(&self) -> bool {
        let Self { piece, animal, heavy, lost, lost_animal, lost_heavy } = *self;
        [piece, animal, heavy, lost, lost_animal, lost_heavy].iter().all(|&price| price > 0)
    }
}
