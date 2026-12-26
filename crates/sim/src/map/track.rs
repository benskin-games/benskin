//! The end of a large road that leaves a town and joins nothing: over its last metres the asphalt
//! wears out, and an earth track goes on into the fields.

use super::{Life, Street, WORN, smooth, street::apart};
use crate::region::Gate;

type Point = (f32, f32);

/// How many metres before its end a road starts to wear out, if no other street joins it there.
pub(super) const WEARS_OUT_OVER: f32 = 120.0;
/// The share of these metres, at the very end, that is a track.
const IS_A_TRACK: f32 = 0.3;
/// The quality of the track: bare earth.
pub(super) const TRACK: f32 = 0.13;
/// Two ends this close to each other are one place, in metres. A road this close to a gate goes on
/// behind it.
const ONE_PLACE: f32 = 1.0;

/// How far the two ends of a street are from the place where its road stops.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Stops {
    /// From the start of the street to the end of the road, in metres.
    from: f32,
    /// The same from the end of the street.
    to: f32,
    /// Over how many metres the road wears out.
    over: f32,
}

impl Stops {
    /// The same for a street that goes the other way.
    pub(super) fn turned(self) -> Self {
        Self { from: self.to, to: self.from, ..self }
    }
}

impl Street {
    /// The quality of its road this far from its start, in metres: for the ground and its holes. What a
    /// whole street costs a rider, and so the fare, comes from `quality`: a worn-out end changes no price.
    pub(crate) fn quality_at(&self, along: f32) -> f32 {
        let Some(Stops { from, to, over }) = self.stops else { return self.quality };
        let share = (along / self.length()).clamp(0.0, 1.0);
        let left = (from + (to - from) * share) / over;
        let track = TRACK.min(self.quality);
        track + (self.quality - track) * smooth(IS_A_TRACK, 1.0, left)
    }

    /// Whether it is a large road with asphalt, on which people leave a town.
    fn is_a_way_out(&self) -> bool {
        let is_large = matches!(self.life, Life::OpenRoad | Life::Avenue);
        is_large && !self.main && !self.is_path() && self.quality > WORN
    }
}

/// Finds the large roads that stop somewhere without a gate, and lets them become a track there.
pub(crate) fn end_in_tracks(streets: &mut [Street], gates: &[Gate]) {
    for number in 0..streets.len() {
        let street = streets[number];
        for end in [street.from, street.to] {
            let goes_on = gates.iter().any(|gate| apart(gate.at, end) < ONE_PLACE)
                || others_at(streets, number, end).next().is_some();
            if street.is_a_way_out() && !goes_on {
                end_in_a_track(streets, number, end);
            }
        }
    }
}

/// The other streets that pass this place.
fn others_at(streets: &[Street], number: usize, at: Point) -> impl Iterator<Item = usize> {
    let others = streets.iter().enumerate().filter(move |(other, _)| *other != number);
    others.filter(move |(_, it)| reaches(it, at)).map(|(other, _)| other)
}

fn reaches(street: &Street, (x, z): Point) -> bool {
    let place = street.locate(x, z);
    place.across.abs().max(place.beyond) < ONE_PLACE
}

/// Follows the road back from its end, up to the first place where it meets another street.
fn end_in_a_track(streets: &mut [Street], last: usize, end: Point) {
    let (mut parts, mut number, mut at, mut left) = (Vec::new(), last, end, 0.0);
    loop {
        let street = streets[number];
        let is_forward = apart(street.from, at) < ONE_PLACE;
        let next = left + street.length();
        let (from, to) = if is_forward { (left, next) } else { (next, left) };
        parts.push((number, from, to));
        (at, left) = (if is_forward { street.to } else { street.from }, next);
        let mut others = others_at(streets, number, at);
        let (Some(before), None) = (others.next(), others.next()) else { break };
        let road = streets[before];
        let is_its_end = [road.from, road.to].iter().any(|it| apart(*it, at) < ONE_PLACE);
        if left >= WEARS_OUT_OVER || !is_its_end || !road.is_a_way_out() {
            break;
        }
        number = before;
    }
    let over = left.min(WEARS_OUT_OVER);
    for (number, from, to) in parts {
        streets[number].stops = Some(Stops { from, to, over });
    }
}

#[cfg(test)]
mod tests;
