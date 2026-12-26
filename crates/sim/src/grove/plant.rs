//! One plant of a grove, and how far it reaches.

use crate::map::ObjectKind;

/// How far its leaves reach from its middle, at its usual size.
fn spread(kind: ObjectKind) -> f32 {
    match kind {
        ObjectKind::LargeTree | ObjectKind::Palm => 3.9,
        ObjectKind::BananaPlant => 2.8,
        ObjectKind::SmallTree => 2.3,
        _ => 1.2,
    }
}

/// A plant of a grove.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plant {
    /// What it is: one of the kinds that people plant too.
    pub kind: ObjectKind,
    /// Its foot.
    pub at: (f32, f32),
    /// Its size, as a share of the usual one.
    pub size: f32,
    /// Which way it looks, as a share of a whole turn.
    pub turn: f32,
}

impl Plant {
    /// How far its leaves reach from its foot.
    #[must_use]
    pub fn spread(&self) -> f32 {
        spread(self.kind) * self.size
    }

    /// Half the width of its trunk, if it stops a bike.
    #[must_use]
    pub fn trunk(&self) -> Option<f32> {
        self.kind.trunk().map(|(half, ..)| half * self.size)
    }
}

/// How far a plant reaches, or `None` for what does not grow.
pub(super) fn spread_of_a_plant(kind: ObjectKind) -> Option<f32> {
    use ObjectKind::{BananaPlant, Bush, LargeTree, Palm, SmallTree};
    matches!(kind, LargeTree | SmallTree | Palm | BananaPlant | Bush).then(|| spread(kind))
}
