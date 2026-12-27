//! The tarred roads from one town to the next. The state keeps them smooth: no hole stays in them, and
//! a bike at its top speed keeps its wheels on the ground.

use super::{HALF_WIDTH, QUALITY_CHANGES_OVER, Street, WORN, smooth, street::apart};
use crate::region::Gate;

/// A road this close to a gate goes through it, in metres.
const AT_THE_GATE: f32 = 1.0;
/// The ground beside a highway becomes as uneven as anywhere else between these distances from its
/// middle, in metres.
const BESIDE: (f32, f32) = (HALF_WIDTH + 1.0, HALF_WIDTH + 9.0);

impl Street {
    /// How far from it the ground is smoother because of it, in metres.
    pub(crate) const HIGHWAY_REACHES: f32 = QUALITY_CHANGES_OVER;

    /// How much of the smooth ground of a highway is at `x`, `z`: 1 on it, and 0 far from it.
    fn evens(&self, x: f32, z: f32) -> f32 {
        if !self.highway {
            return 0.0;
        }
        let place = self.locate(x, z);
        let beside = 1.0 - smooth(BESIDE.0, BESIDE.1, place.across.abs());
        beside * (1.0 - smooth(0.0, Self::HIGHWAY_REACHES, place.beyond))
    }
}

/// How much of the ground at `x`, `z` belongs to a highway, from 0 to 1.
pub(crate) fn evenness(streets: &[Street], x: f32, z: f32) -> f32 {
    streets.iter().map(|street| street.evens(x, z)).fold(0.0, f32::max)
}

/// Makes a highway of each lane with asphalt that goes through a gate, from its start to its end. A path
/// to a village stays a path.
pub(crate) fn join_the_towns(streets: &mut [Street], gates: &[Gate]) {
    let goes_through = |street: &&Street| {
        let ends = [street.from, street.to];
        let is_at = |gate: &Gate| ends.iter().any(|end| apart(*end, gate.at) < AT_THE_GATE);
        !street.is_path() && street.quality > WORN && gates.iter().any(is_at)
    };
    let lanes: Vec<u16> = streets.iter().filter(goes_through).map(|street| street.lane).collect();
    for street in streets.iter_mut().filter(|street| lanes.contains(&street.lane)) {
        street.highway = true;
    }
}

#[cfg(test)]
mod tests;
