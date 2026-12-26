//! A quay: level ground of stone that people built out into the sea, with a ship beside it.

use super::{Bridge, course::Point};
use crate::map::{Area, Lot};

/// A quay. Its long side looks out to sea, towards the highest `z`, and its back is on dry land.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quay {
    /// All of it, with its walls.
    pub area: Area,
}

/// One piece of the wall of a quay.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallPiece {
    /// The middle of its top.
    pub at: Point,
    /// Which way its outer side looks, with the length 1.
    pub towards: (f32, f32),
    /// How long it is.
    pub length: f32,
}

impl Quay {
    /// How high it lies over the ground: as high as a bridge.
    pub const HEIGHT: f32 = Bridge::HEIGHT;
    /// How long a piece of its wall is, and how thick.
    pub const PIECE: (f32, f32) = (20.0, 3.4);
    /// The length and the width of the ship.
    pub const SHIP: (f32, f32) = (76.8, 14.2);
    /// So far around it people and machines leave no plant, in metres.
    pub(super) const WORKED_ON: f32 = 40.0;
    /// Between the wall and the ship. The tyres of the wall fill a part of it.
    const GAP: f32 = 0.9;

    /// The pieces of its wall: along the sea, then one at each end.
    #[must_use]
    pub fn walls(&self) -> Vec<WallPiece> {
        let ((west, back), (east, face)) = (self.area.low, self.area.high);
        let (long, thick) = Self::PIECE;
        let count = ((east - west) / long).round().max(1.0);
        let length = (east - west) / count;
        let along_the_sea = (0..count as u16).map(|at| WallPiece {
            at: (west + (f32::from(at) + 0.5) * length, face - thick / 2.0),
            towards: (0.0, 1.0),
            length,
        });
        let ends = [(west + thick / 2.0, -1.0), (east - thick / 2.0, 1.0)].map(|(x, side)| {
            let length = face - thick - back;
            WallPiece { at: (x, back + length / 2.0), towards: (side, 0.0), length }
        });
        along_the_sea.chain(ends).collect()
    }

    /// The ground between its walls.
    #[must_use]
    pub fn deck(&self) -> Area {
        let (_, thick) = Self::PIECE;
        let (low, high) = (self.area.low, self.area.high);
        Area { low: (low.0 + thick, low.1), high: (high.0 - thick, high.1 - thick) }
    }

    /// Where the ship lies.
    #[must_use]
    pub fn ship(&self) -> Lot {
        let (long, wide) = Self::SHIP;
        let (x, _) = self.area.middle();
        let z = self.area.high.1 + Self::GAP + wide / 2.0;
        Lot::around((x, z), (long / 2.0, wide / 2.0), (1.0, 0.0))
    }
}

#[cfg(test)]
mod tests;
