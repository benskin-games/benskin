//! The street lamps.

use super::{HALF_WIDTH, Map, Street, street::apart};

/// A street lamp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StreetLamp {
    /// Its foot.
    pub at: (f32, f32),
    /// Which way its arm points: over the road.
    pub towards: (f32, f32),
}

/// From one lamp to the next along a street that has them, in metres. They stand on each side in
/// turn.
pub const LAMP_SPACING: f32 = 45.0;
/// From the middle of a street to a lamp, in metres. Goats turn back at 5 metres.
const LAMP_ASIDE: f32 = 6.2;
/// How far a lamp stands from the middle of a crossing, along `x` and `z`, in metres.
const LAMP_CORNER: f32 = 7.0;
/// No lamp of a street stands closer than this to a crossing: it would be in the way.
const LAMP_FREE: f32 = 14.0;

impl Map {
    /// Every street lamp: along the streets that have them, and at the lit crossroads.
    #[must_use]
    pub fn lamps(&self) -> Vec<StreetLamp> {
        if let Some(lamps) = self.and_behind(Self::lamps) {
            return lamps;
        }
        let crossings = self.crossings();
        let mut lamps = Vec::new();
        for street in self.streets.iter().filter(|street| street.has_lamps()) {
            for (number, along) in street.each(LAMP_SPACING) {
                let side = if number % 2 == 0 { 1.0 } else { -1.0 };
                let (at, towards) = (street.place(side, along, LAMP_ASIDE), street.towards(side));
                if !crossings.iter().any(|other| apart(*other, at) < LAMP_FREE) {
                    lamps.push(StreetLamp { at, towards });
                }
            }
        }
        for &(x, z) in &self.lit {
            lamps.extend([-1.0, 1.0].map(|side| StreetLamp {
                at: (x + side * LAMP_CORNER, z + side * LAMP_CORNER),
                towards: (
                    -side * std::f32::consts::FRAC_1_SQRT_2,
                    -side * std::f32::consts::FRAC_1_SQRT_2,
                ),
            }));
        }
        lamps.retain(|StreetLamp { at: (x, z), .. }| {
            // Near a bend, the next street can be closer than its own.
            let is_on = |street: &Street| street.area(HALF_WIDTH + 1.0).contains(*x, *z);
            !self.waters.is_near(*x, *z, 1.0) && !self.streets.iter().any(is_on)
        });
        lamps
    }
}
