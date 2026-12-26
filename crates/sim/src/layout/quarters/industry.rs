//! The factories, in the north: the power station, a bottling works, stores, and trucks that wait at
//! the gates.

use super::Standing;
use crate::map::BuildingKind::{
    self, BottlingWorks, Factory, FuelTanks, PowerStation, TransformerYard,
};

/// What stands at one spot. The stores and the trucks come with `Life::Works`, along the streets.
///
/// The chimneys of the factories are higher than the wires of the high voltage, so none of them is
/// below that line. The power lines of the town start at the yard of transformers.
pub(super) const STANDING: [Standing; 9] = [
    at(PowerStation, (307.8, -820.0), (1.0, 0.0)),
    at(TransformerYard, (313.8, -851.0), (0.9798, 0.1998)),
    at(FuelTanks, (340.3, -827.5), (-1.0, 0.0)),
    at(BottlingWorks, (389.1, -732.1), (-1.0, 0.0)),
    at(Factory, (472.2, -776.5), (0.9982, -0.0605)),
    at(Factory, (487.9, -819.0), (-0.8593, 0.5115)),
    at(Factory, (467.3, -717.7), (0.9422, 0.335)),
    at(Factory, (453.6, -862.0), (-0.6982, 0.7159)),
    at(Factory, (417.6, -658.6), (0.1683, -0.9857)),
];

const fn at(kind: BuildingKind, at: (f32, f32), towards: (f32, f32)) -> Standing {
    Standing { kind, at, towards }
}
