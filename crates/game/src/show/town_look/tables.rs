//! The plastic tables of a bar, and what stands on a table.

use std::f32::consts::FRAC_PI_2;

use benskin_sim::map::{BuildingKind, CHAIR};
use bevy::prelude::*;

use super::{Part, models::at};

/// How high the top of a plastic table is, in metres.
const TABLE_TOP: f32 = 0.72;

/// A table with a chair on two sides.
fn table(x: f32, chair: &'static str) -> [Part; 3] {
    let (right, back) = CHAIR;
    [
        at("prop-plastic-table", x, 0.0, 0.0),
        at(chair, x - right, back, FRAC_PI_2),
        at(chair, x + right, -back, -FRAC_PI_2),
    ]
}

/// The tables of a bar, with these chairs.
pub(super) fn tables(look: u8, chairs: [&'static str; 2]) -> impl Iterator<Item = Part> {
    let places = BuildingKind::Terrace.tables(look).iter();
    places.zip(chairs).flat_map(|(x, chair)| table(*x, chair))
}

/// A model on the plastic table at `x`, `z`.
pub(super) fn on_a_table(name: &'static str, x: f32, z: f32) -> Part {
    Part::Model(name, Transform::from_xyz(x, TABLE_TOP, z))
}
