//! Where each one of a company is: on the way, in a circle, or on a chair.

use super::{BEHIND, Company, Does};
use crate::{
    townsfolk::{HauntKind, Place, haunts::chair, manners::ONE_BY_ONE},
    way_home::Stroll,
};

/// Two who walk side by side are each this far from the middle of their way, in metres.
const SIDE: f32 = 0.38;
/// Someone who picks tea goes on by this much along the row, and never further than the second number
/// from where they began, in metres. A plant is 4.2 m long.
const ALONG_THE_ROW: (f32, f32) = (0.9, 1.9);

impl Company {
    pub(super) fn goes_into_a_door(&self) -> bool {
        self.way.as_ref().is_some_and(|way| way.from_a_door(way.length()) <= 0.0)
    }

    /// Where this member wants to be now, and which way they look there.
    pub(super) fn wanted(&self, at: usize) -> (Place, Place) {
        match (&self.way, self.does) {
            (Some(way), Does::Walks) => {
                // In front of a door and between walls they line up.
                let near_a_door = 1.0 - (way.from_a_door(self.gone) / ONE_BY_ONE).min(1.0);
                let line =
                    if self.members.len() > 1 && !self.sees.is_wide { 1.0 } else { near_a_door };
                let (side, behind) = match (self.members.len(), at) {
                    (1, _) => (0.0, 0.0),
                    (_, 0) => (-SIDE, 0.0),
                    (_, 1) => (SIDE, BEHIND * line),
                    _ => (0.0, BEHIND * (1.0 + line)),
                };
                let (place, (x, z)) = way.at((self.gone - behind).max(0.0));
                let right = side * (1.0 - line) + self.aside * (1.0 - near_a_door);
                ((place.0 - z * right, place.1 + x * right), (x, z))
            }
            (_, Does::Sits) => chair(self.stand.0, self.stand.1, at),
            _ => self.in_the_circle(at),
        }
    }

    /// The next leaves are a step away, on the left or on the right.
    pub(super) fn goes_along_the_row(&mut self) {
        let (step, most) = ALONG_THE_ROW;
        let step = if self.dice.bool() { step } else { -step };
        let gone =
            if (self.gone + step).abs() > most { self.gone - step } else { self.gone + step };
        let (place, (x, z)) = self.stand;
        let on = gone - self.gone;
        self.stand.0 = (place.0 - z * on, place.1 + x * on);
        self.gone = gone;
        self.does = Does::Stands(self.kind, self.stays());
    }

    /// Whether two can walk side by side here and right ahead.
    pub(super) fn is_wide(&self, way: &Stroll) -> bool {
        [0.0, SIDE, 2.0 * SIDE].iter().all(|ahead| {
            let (at, (x, z)) = way.at(self.gone + ahead);
            [-SIDE, SIDE].iter().all(|side| {
                let right = side * 1.3 + self.aside;
                way.is_free((at.0 - z * right, at.1 + x * right))
            })
        })
    }

    /// People who talk stand in a circle and look at each other.
    fn in_the_circle(&self, at: usize) -> (Place, Place) {
        let (middle, towards) = self.stand;
        let count = self.members.len();
        if count == 1 {
            return (middle, towards);
        }
        let turn = std::f32::consts::TAU * at as f32 / count as f32;
        let (sin, cos) = turn.sin_cos();
        // The first two stand across the way that one alone would look, so both face the street.
        let out = (-towards.1 * cos - towards.0 * sin, towards.0 * cos - towards.1 * sin);
        let radius = if count == 2 { 0.48 } else { 0.55 };
        let place = (middle.0 + out.0 * radius, middle.1 + out.1 * radius);
        let looks = if matches!(self.does, Does::Stands(HauntKind::Counter, _)) {
            towards
        } else {
            (-out.0, -out.1)
        };
        (place, looks)
    }
}
