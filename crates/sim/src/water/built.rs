//! The roads that people built over the ground: bridges and quays.

use super::{BridgeKind, Waters};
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
}
