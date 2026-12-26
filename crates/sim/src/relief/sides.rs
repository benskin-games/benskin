//! Where the ground of the streets goes down to the level ground of the lots.
//!
//! Every house stands on level ground: it starts where the slope beside its street ends.

use super::{Relief, SIDE_STREET, ends::NARROWS, mix};
use crate::map::{HALF_WIDTH, Life, MAIN_SETBACK, Street, Vehicle, smooth};

/// The ground beside a street goes down to level ground between these distances from its middle.
const SIDES: (f32, f32) = (5.0, SIDE_STREET);
/// The same beside a main street. The slope is straight, so that the wide triangles of the ground
/// there show exactly this shape, and whatever stands on it touches it.
const MAIN_SIDES: (f32, f32) = (6.0, MAIN_SETBACK);

/// The ground of a street is level this far past its end, where a house may stand.
const PAST_AN_END: f32 = 3.0;
/// Cars and rain make the bumps of a road, and feet tread the ground beside it smooth: between these
/// distances from its middle, the bumps go away. Vehicles park there.
const TRODDEN: (f32, f32) = (4.0, 5.0);
/// The same on a main street, whose road is wider.
const MAIN_TRODDEN: (f32, f32) = (5.0, 6.0);
/// The same where traders put their goods on the road.
const TRADERS_TRODDEN: (f32, f32) = (1.8, 2.6);

fn trodden(street: &Street) -> (f32, f32) {
    match street.life {
        _ if street.main => MAIN_TRODDEN,
        Life::Trade | Life::Crafts => TRADERS_TRODDEN,
        _ => TRODDEN,
    }
}

impl Relief {
    /// How much of the bumps of a road is here: 1 where cars drive, and 0 where people tread.
    pub(super) fn driven_on(&self, x: f32, z: f32) -> f32 {
        if self.streets.is_empty() {
            return 1.0;
        }
        let roads = self.streets.iter().map(|street| {
            let (place, (from, to)) = (street.locate(x, z), trodden(street));
            (1.0 - smooth(from, to, place.across.abs()))
                * (1.0 - smooth(0.0, HALF_WIDTH, place.beyond))
        });
        roads.fold(0.0, f32::max)
    }

    /// How far each tyre of a vehicle is above or in the ground when it stands there, in metres. Two
    /// tyres are as much above it as the other two are in it.
    pub(crate) fn twist(&self, vehicle: &Vehicle) -> f32 {
        let ((x, z), (ahead_x, ahead_z)) = (vehicle.area.middle(), vehicle.towards);
        let [left, right, rear_left, rear_right] = vehicle.kind.tyres().map(|(aside, ahead)| {
            let at = (aside * ahead_z + ahead * ahead_x, ahead * ahead_z - aside * ahead_x);
            self.height(x + at.0, z + at.1)
        });
        (left - right - rear_left + rear_right).abs() / 4.0
    }

    /// What the roads and their wear add to the ground, without any hole.
    pub(super) fn unevenness(&self, x: f32, z: f32) -> f32 {
        let Some(seed) = self.seed else { return 0.0 };
        if self.streets.is_empty() {
            return if self.has_streets { 0.0 } else { self.rough(seed, x, z) };
        }
        // How uneven the ground is: 1 on the roads, and 0 on the level ground of the lots.
        let mut uneven = 0.0f32;
        let mut slope = None;
        for street in &self.streets {
            let place = street.locate(x, z);
            let across = place.across.abs();
            let ends = 1.0 - smooth(0.0, PAST_AN_END, place.beyond);
            let side = ends * (1.0 - smooth(SIDES.0, SIDES.1, across));
            // Near its ends, a main street is as narrow as the street that goes on from there.
            let wide = if street.main && place.beyond <= 0.0 {
                smooth(0.0, NARROWS, self.to_an_end(street, place.along))
            } else {
                0.0
            };
            let (edge, level) = MAIN_SIDES;
            if across <= edge {
                uneven = uneven.max(mix(side, 1.0, wide));
                continue;
            }
            uneven = uneven.max(side);
            let left = wide * (level - across) / (level - edge);
            if left > slope.map_or(0.0, |(left, _)| left) {
                slope = Some((left, street.point(place.along, edge.copysign(place.across))));
            }
        }
        let ground = if uneven > 0.0 { uneven * self.rough(seed, x, z) } else { 0.0 };
        slope.map_or(ground, |(left, (x, z))| mix(ground, self.rough(seed, x, z), left))
    }
}
