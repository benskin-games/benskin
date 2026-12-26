//! Where the bike slept, as a line of the savings.

use benskin_sim::region::Region;

use crate::theft::night::Place;

/// No place is farther from the middle of the map, in centimetres.
const FARTHEST: u32 = 1_000_000;

/// A place on the ground, or nothing for one that no map has. Without a map it is in the large town.
pub(super) fn place(text: &str) -> Option<Place> {
    let mut words = text.split(' ');
    let mut number = || words.next()?.parse::<i32>().ok();
    let (x, z, turn) = (number()?, number()?, number()?);
    let region = words.next().map_or(Some(Region::default()), Region::from_key)?;
    let is_near = |centimetres: i32| centimetres.unsigned_abs() < FARTHEST;
    (is_near(x) && is_near(z)).then_some(Place { x, z, turn: turn % 360, region })
}
