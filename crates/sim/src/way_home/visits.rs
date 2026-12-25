//! The ways of those who come out of a door to see something in the street.

use super::{Area, DETOUR, Door, Lot, Place, Squares, Ways, length, minus};

/// How many places someone tries around what they want to see.
const PLACES: u8 = 16;
/// Room between two of them, in metres.
const ROOM: f32 = 1.0;

impl Ways {
    /// The numbers of the doors within this many metres of a place, the nearest first.
    #[must_use]
    pub fn doors_near(&self, at: Place, within: f32) -> Vec<usize> {
        let away = |door: &Door| length(minus(door.step, at));
        let doors = self.doors.iter().map(away).enumerate();
        let mut near: Vec<_> = doors.filter(|&(_, metres)| metres <= within).collect();
        near.sort_by(|one, other| one.1.total_cmp(&other.1));
        near.into_iter().map(|(number, _)| number).collect()
    }

    /// Where someone from this door stands to see a place: on the first of the `rings` around it, in
    /// metres, with room for them, on their side of it. They stay away from those who are `taken`, and
    /// off the road unless `on_the_road` allows it.
    #[must_use]
    pub fn view(
        &self,
        door: usize,
        at: Place,
        rings: &[f32],
        on_the_road: bool,
        taken: &[Place],
    ) -> Option<Place> {
        let step = self.doors.get(door)?.step;
        let is_free = |&(x, z): &Place| {
            let holds = |lots: &[Lot]| lots.iter().any(|lot| lot.contains(x, z));
            let is_alone = taken.iter().all(|&other| length(minus(other, (x, z))) >= ROOM);
            is_alone
                && !holds(&self.walls)
                && !holds(&self.goods)
                && (on_the_road || !holds(&self.roads))
        };
        rings.iter().find_map(|ring| {
            (0..PLACES)
                .map(|number| std::f32::consts::TAU * f32::from(number) / f32::from(PLACES))
                .map(|angle| (at.0 + ring * angle.cos(), at.1 + ring * angle.sin()))
                .filter(is_free)
                .min_by(|one, other| {
                    let away = |place: &Place| length(minus(*place, step));
                    away(one).total_cmp(&away(other))
                })
        })
    }

    /// The corners of the way from inside this door to a place.
    #[must_use]
    pub fn visit(&self, door: usize, place: Place) -> Option<Vec<Place>> {
        let door = self.doors.get(door)?;
        let low = (door.step.0.min(place.0), door.step.1.min(place.1));
        let high = (door.step.0.max(place.0), door.step.1.max(place.1));
        let around = Area { low, high }.grown(DETOUR);
        let mut corners = Squares::of(self, &around).way(&[place], door.step)?;
        corners.extend(&door.inside);
        corners.reverse();
        Some(corners)
    }
}
