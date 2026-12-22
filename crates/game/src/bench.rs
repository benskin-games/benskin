//! The ride that `just bench` measures: the real street, alone, the same way each time.

use bevy::prelude::*;

/// The seed of the ride. Another seed gives another path, so runs would not compare.
pub const SEED: u64 = 16;

/// Rides the street for as long as the app runs.
pub struct RidePlugin {
    /// Chooses the path.
    pub seed: u64,
}

impl Default for RidePlugin {
    fn default() -> Self {
        Self { seed: SEED }
    }
}

impl Plugin for RidePlugin {
    fn build(&self, _app: &mut App) {
        todo!("seed {}", self.seed)
    }
}
