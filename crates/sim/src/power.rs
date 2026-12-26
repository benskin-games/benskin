//! The electric network: poles beside the streets, the cables between them, and the wires that go
//! from a pole to a house or a shop.
//!
//! Some people pull their own wire over the street. It hangs so low that it closes a part of the
//! road: the driver goes around it, on the side of the pole. [`plan`] says where everything goes.
//!
//! Lengths are in metres. All heights are above the ground at that place.

use crate::{country::Laid, map::Map};
use high::HighVoltage;

mod behind;
mod branch;
pub mod high;
mod plan;

/// How many points draw a hanging cable.
pub const POINTS: usize = 13;
/// A cable lower than this is in the way of a driver on a bike.
pub const IN_THE_WAY: f32 = 2.0;

/// A pole. Its place in [`Network::poles`] is its number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pole {
    /// Its foot.
    pub at: (f32, f32),
    /// Its top.
    pub height: f32,
    /// Which way its crossbar points: over the road.
    pub towards: (f32, f32),
}

/// Where a cable that starts at a pole ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum End {
    /// At the pole with this number.
    Pole(usize),
    /// At the wall or the roof of a building.
    House {
        /// The place on the ground under it.
        at: (f32, f32),
        /// How high it is.
        height: f32,
    },
}

/// What a cable is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CableKind {
    /// It goes from pole to pole.
    Line,
    /// It brings light to a house or a shop.
    Service,
    /// Somebody pulled it over the street without asking. It hangs low.
    Low,
}

/// A cable. When one of its ends moves, its length stays.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cable {
    /// What it is for.
    pub kind: CableKind,
    /// The number of the pole where it starts.
    pub from: usize,
    /// How high it leaves that pole. A line ends as high at the other pole.
    pub height: f32,
    /// Where it ends.
    pub to: End,
    /// How long it is.
    pub length: f32,
}

/// All poles and cables of a map.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Network {
    /// The poles.
    pub poles: Vec<Pole>,
    /// The cables.
    pub cables: Vec<Cable>,
    /// The large line that brings the power from far away.
    pub high: HighVoltage,
}

impl Network {
    /// The network of a map. The same map always gives the same one. A map that shows what is behind
    /// its gates has the poles and the cables there too, after its own ones.
    #[must_use]
    pub fn of(map: &Map) -> Self {
        let own = plan::Around::new(map.alone()).network();
        let mut all = Self::default();
        all.add(&own, Laid { at: (0.0, 0.0), turn: 0.0 }, |place| map.is_own(place));
        for (join, there) in map.joins() {
            all.add(&Self::of(there), join.laid(), |place| join.shows(place));
        }
        all
    }

    /// The cables that start or end at a pole.
    pub fn cables_of(&self, pole: usize) -> impl Iterator<Item = &Cable> {
        self.cables.iter().filter(move |it| it.from == pole || it.to == End::Pole(pole))
    }

    /// The two ends of a cable while its poles stand: `x`, the height above the ground, and `z`.
    #[must_use]
    pub fn ends(&self, cable: &Cable) -> [[f32; 3]; 2] {
        let up = |(x, z): (f32, f32), height| [x, height, z];
        let other = match cable.to {
            End::Pole(pole) => up(self.poles[pole].at, cable.height),
            End::House { at, height } => up(at, height),
        };
        [up(self.poles[cable.from].at, cable.height), other]
    }
}

/// The points of a cable of this length that hangs between two places, from one to the other. A
/// place is `x`, a height and `z`. A cable that is too short is a straight line.
///
/// A point may be below the ground, after an end came down: the caller lifts it.
#[must_use]
pub fn hang(one: [f32; 3], other: [f32; 3], length: f32) -> [[f32; 3]; POINTS] {
    let sag = sag(apart(one, other), length);
    std::array::from_fn(|point| {
        let share = point as f32 / (POINTS - 1) as f32;
        let mut at: [f32; 3] =
            std::array::from_fn(|axis| one[axis] + (other[axis] - one[axis]) * share);
        at[1] -= 4.0 * sag * share * (1.0 - share);
        at
    })
}

/// How far the middle of a cable hangs below the straight line between its ends.
fn sag(span: f32, length: f32) -> f32 {
    let more = (length - span).max(0.0);
    // The first is right for a cable that is almost straight, the second for one that hangs down
    // from two ends side by side.
    (0.375 * span * more).sqrt().max(more / 2.0)
}

/// The length of a cable whose middle hangs this far below the straight line between its ends.
fn length(span: f32, sag: f32) -> f32 {
    span + 8.0 * sag * sag / (3.0 * span)
}

fn apart(one: [f32; 3], other: [f32; 3]) -> f32 {
    (0..3).map(|axis| (other[axis] - one[axis]).powi(2)).sum::<f32>().sqrt()
}

#[cfg(test)]
mod tests;
