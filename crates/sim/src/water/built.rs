//! What people built over the water and beside it: bridges and quays.

use super::{Bridge, BridgeKind, Quay, Waters};
use crate::map::Lot;

/// The road of a street may get so much wider with each metre from the end of a bridge.
const TAPERS: f32 = 2.0;

/// A road that people built over the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Built {
    pub(crate) kind: BridgeKind,
    /// How far inside its edge a place is, in metres: less than 0 beside it.
    pub(crate) inside: f32,
    /// A street that is wider than its bridge has no road beside the rails: `inside` its own edge is
    /// this at most.
    pub(crate) most: f32,
}

impl Waters {
    /// The bridge whose planks or stones lie over `x`, `z`.
    #[must_use]
    pub fn bridge_at(&self, x: f32, z: f32) -> Option<&Bridge> {
        self.bridges.iter().find(|bridge| bridge.area().contains(x, z))
    }

    /// The road that people built over the ground nearest to a place, up to `within` metres from it.
    pub(crate) fn built_near(&self, x: f32, z: f32, within: f32) -> Option<Built> {
        let bridges = self.bridges.iter().map(|bridge| {
            let (along, across) = bridge.area().margins(x, z);
            let most = across + TAPERS * (-along).max(0.0);
            Built { kind: bridge.kind, inside: bridge.area().inside(x, z), most }
        });
        // The quay has stones like those of a paved street.
        let quays = self.quays.iter().map(|quay| {
            let inside = Lot::from(quay.area).inside(x, z);
            Built { kind: BridgeKind::Paving, inside, most: f32::INFINITY }
        });
        let near = bridges.chain(quays).filter(|it| it.inside > -within);
        near.max_by(|one, other| one.inside.total_cmp(&other.inside))
    }

    /// Whether this place is on a quay.
    #[must_use]
    pub fn has_a_quay_at(&self, x: f32, z: f32) -> bool {
        self.quays.iter().any(|quay| quay.area.contains(x, z))
    }

    /// Whether the people of a quay need this place, so that nothing grows there.
    #[must_use]
    pub fn is_worked_on(&self, x: f32, z: f32) -> bool {
        self.quays.iter().any(|quay| quay.area.distance(x, z) < Quay::WORKED_ON)
    }

    /// Whether people built something over the ground here: a bridge, a quay or a deck.
    #[must_use]
    pub fn is_built_over(&self, x: f32, z: f32) -> bool {
        self.bridge_at(x, z).is_some() || self.has_a_quay_at(x, z) || self.has_a_deck_at(x, z)
    }
}
