//! How two maps lie on each other at a gate.

use super::{Place, SEES, SQUARE};
use crate::{
    country::{Laid, Seam},
    map::{Area, Lot, Map, smooth},
    region::Gate,
};

/// The ground goes from one map to the next over this far on both sides of a gate, in metres.
const MEETS: f32 = 8.0;

/// Where the ground of the next map starts, and how it lies there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Join {
    pub(super) gate: Gate,
    /// From the metres of the next map to those of this one.
    pub(super) laid: Laid,
    /// How much higher the zero of the next map lies than that of this one, in metres.
    rise: f32,
    /// The border between the two maps. Both have the same one.
    border: Border,
}

/// Two lines from a gate, which part the ground of one map from that of the other one.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Border {
    at: Place,
    /// Straight away from each line, to the side of `is_own`.
    inwards: [Place; 2],
    /// Whether the border bends away from the map that says where it lies.
    opens: bool,
    /// Whether the narrow side is the one of this map, and not the one of the next.
    is_own: bool,
}

impl Border {
    /// How far a place is from this map, in metres: below 0 on it.
    fn behind(&self, (x, z): Place) -> f32 {
        let (x, z) = (x - self.at.0, z - self.at.1);
        let [one, other] = self.inwards.map(|inwards| -x * inwards.0 - z * inwards.1);
        // Beyond both lines of a border that bends away from its map, beyond one of any other.
        let outside = if self.opens { one.min(other) } else { one.max(other) };
        if self.is_own { outside } else { -outside }
    }
}

impl Join {
    /// The join at this gate of `map`, which leads to `there`.
    #[must_use]
    pub fn at(map: &Map, gate: Gate, there: &Map) -> Self {
        let laid = gate.to.laid().seen_from(map.region.laid());
        let Seam { narrow, bend } = Seam::between(map.region, gate.to);
        let is_own = narrow == map.region;
        // Both maps use the same gate for the border: the two are some centimetres apart.
        let back = there.gate_to(map.region).filter(|_| !is_own);
        let (at, inwards) =
            back.map_or((gate.at, gate.inwards), |it| (laid.out(it.at), laid.turned(it.inwards)));
        let inwards = [bend[0], -bend[1]].map(|turn| Laid { at: (0.0, 0.0), turn }.turned(inwards));
        let opens = bend.iter().any(|&half| half < 0.0);
        let rise = gate.to.zero() - map.region.zero();
        Self { gate, laid, rise, border: Border { at, inwards, opens, is_own } }
    }

    /// How far behind the border at the gate a place is, in metres: below 0 on this map.
    pub(super) fn behind(&self, place: Place) -> f32 {
        self.border.behind(place)
    }

    /// The same place on the next map, and the share that it has in this ground, if any: from 0 before
    /// the gate to 1 behind it.
    pub(crate) fn there(&self, place: Place) -> Option<(Place, f32)> {
        let behind = self.behind(place);
        let away = (place.0 - self.gate.at.0).hypot(place.1 - self.gate.at.1);
        let is_there = behind > -MEETS && away < SEES + 2.0 * SQUARE;
        is_there.then(|| (self.laid.back(place), smooth(-MEETS, MEETS, behind)))
    }

    /// The same place on the next map, and the share of that map in something that mixes over this many
    /// metres on both sides of the gate.
    pub(crate) fn mixes(&self, place: Place, over: f32) -> Option<(Place, f32)> {
        let away = (place.0 - self.gate.at.0).hypot(place.1 - self.gate.at.1);
        let share = smooth(-over, over, self.behind(place));
        (share > 0.0 && away < SEES + 2.0 * SQUARE).then(|| (self.laid.back(place), share))
    }

    /// The same place on the next map, if it belongs to that one.
    #[must_use]
    pub fn over_there(&self, place: Place) -> Option<Place> {
        self.there(place).filter(|(_, share)| *share >= 0.5).map(|(place, _)| place)
    }

    /// Whether a place of the next map shows on this one.
    pub(crate) fn shows(&self, there: Place) -> bool {
        let (x, z) = self.laid.out(there);
        let away = (x - self.gate.at.0).hypot(z - self.gate.at.1);
        self.over_there((x, z)).is_some() && away < SEES
    }

    /// The turn of a plant of the next map, as a share of a whole one, on this map.
    pub(crate) fn turned_on(&self, turn: f32) -> f32 {
        // A game turns things the other way round than a map does.
        (turn - self.laid.turn / std::f32::consts::TAU).rem_euclid(1.0)
    }

    /// The gate that leads there.
    #[must_use]
    pub fn gate(&self) -> Gate {
        self.gate
    }

    /// How the next map lies on this one.
    #[must_use]
    pub fn laid(&self) -> Laid {
        self.laid
    }

    /// How much higher the zero of the next map lies than that of this one, in metres.
    #[must_use]
    pub fn rise(&self) -> f32 {
        self.rise
    }

    /// The part of the next map that holds all of this area, if any of it can belong there.
    pub(crate) fn part_of(&self, area: &Area) -> Option<Area> {
        let is_near = area.distance(self.gate.at.0, self.gate.at.1) < SEES + 2.0 * SQUARE;
        let corners = Lot::from(*area).corners();
        let is_behind = corners.iter().any(|&corner| self.behind(corner) > -MEETS);
        let half = (area.size().0 / 2.0, area.size().1 / 2.0);
        let ahead = self.laid.turned_back((1.0, 0.0));
        let there = Lot::around(self.laid.back(area.middle()), half, ahead);
        (is_near && is_behind).then(|| there.bounds())
    }

    pub(super) fn lot(&self, lot: &Lot) -> Lot {
        self.laid.lot(lot)
    }
}
