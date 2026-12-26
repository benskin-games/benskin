//! The ground near the two ends of a main street, which may have many parts.

use super::{Relief, patterns::mix};
use crate::map::{MAIN_SETBACK, Street, smooth};

/// How far from its ends a main street starts to become as narrow as the others.
pub(super) const NARROWS: f32 = 20.0;
/// How much of the unevenness of the ground remains at the very end of a main street.
const LEFT_AT_THE_ENDS: f32 = 0.5;

impl Relief {
    /// How much of the unevenness remains near an end of a main street. The ground is made of other
    /// cells there than on the street that goes on, and a small unevenness fits both.
    pub(super) fn flatter_at_the_ends(&self, x: f32, z: f32) -> f32 {
        let main = self.streets.iter().filter(|street| street.main);
        let away = main.map(|street| {
            let place = street.locate(x, z);
            // Another street that passes the same line far away stays as it is.
            self.to_an_end(street, place.along).abs().max(place.across.abs() - MAIN_SETBACK)
        });
        mix(LEFT_AT_THE_ENDS, 1.0, smooth(0.0, NARROWS, away.fold(NARROWS, f32::min)))
    }

    /// How far this place on a part of the main street is from the nearest end of the whole street.
    pub(super) fn to_an_end(&self, street: &Street, along: f32) -> f32 {
        let goes_on = |end: (f32, f32)| {
            let mut main = self.streets.iter().filter(|it| it.main && *it != street);
            main.any(|it| it.from == end || it.to == end)
        };
        let ends = [(street.from, along), (street.to, street.length() - along)];
        let ends = ends.into_iter().filter(|(end, _)| !goes_on(*end));
        ends.map(|(_, away)| away)
            .min_by(|one, other| one.abs().total_cmp(&other.abs()))
            .unwrap_or(NARROWS)
    }
}
