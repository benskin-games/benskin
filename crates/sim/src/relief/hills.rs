//! The hills under the uneven ground.

use super::{Nearby, Relief};
use crate::map::{Area, Behind, Hill, Map};

impl Relief {
    /// The same ground, with the one of each map behind the gates of `map`, out of what `of` finds.
    #[must_use]
    pub fn and_behind(self, map: &Map, of: impl Fn(&Map) -> Self) -> Self {
        let nearby = self.nearby.map(|_| Nearby::default());
        Self { behind: Behind::of(map, of), nearby, ..self }
    }

    /// The same ground on these hills.
    #[must_use]
    pub fn on_hills(self, hills: Vec<Hill>) -> Self {
        Self { hills, nearby: self.nearby.map(|_| Nearby::default()), ..self }
    }

    /// Only the hills of this ground: smooth, without any hole or bump.
    #[must_use]
    pub fn smooth(&self) -> Self {
        let hills = Self::flat().on_hills(self.hills.clone());
        let behind = self.behind.each(Self::smooth);
        Self { waters: self.waters.clone(), behind, ..hills }
    }

    /// How far the hills lift the ground here, in metres. Everything uneven comes on top.
    #[must_use]
    pub fn lifted(&self, x: f32, z: f32) -> f32 {
        self.behind.mixed((x, z), || self.own_lifted(x, z), |it, x, z| it.lifted(x, z))
    }

    fn own_lifted(&self, x: f32, z: f32) -> f32 {
        self.hills.iter().map(|hill| hill.lifts(x, z)).sum()
    }

    /// The height of a bank or of a bed here: 0 where the ground has no water near it.
    #[must_use]
    pub fn bed(&self, x: f32, z: f32) -> f32 {
        self.waters.bed(x, z)
    }

    /// How steep the hills are here for whoever goes along the unit vector `towards`, as a share:
    /// positive when it climbs. The bumps of the road do not count.
    #[must_use]
    pub fn steep(&self, x: f32, z: f32, towards: (f32, f32)) -> f32 {
        if self.hills.is_empty() && self.behind.is_empty() {
            return 0.0;
        }
        rise((x, z), towards, |x, z| self.lifted(x, z))
    }

    /// The same for a rider, who also climbs out of a brook.
    #[must_use]
    pub fn steep_with_banks(&self, x: f32, z: f32, towards: (f32, f32)) -> f32 {
        self.steep(x, z, towards) + rise((x, z), towards, |x, z| self.bed(x, z))
    }

    /// Angle at which something `length` long rests on the ground, in radians: positive when it
    /// climbs. It is centred at `x`, `z` and points along the unit vector `towards`.
    #[must_use]
    pub fn climb(&self, x: f32, z: f32, towards: (f32, f32), length: f32) -> f32 {
        let (ahead_x, ahead_z) = (towards.0 * length / 2.0, towards.1 * length / 2.0);
        let rise = self.height(x + ahead_x, z + ahead_z) - self.height(x - ahead_x, z - ahead_z);
        (rise / length).atan()
    }

    /// Whether a hill lifts any ground of `area`.
    #[must_use]
    pub fn is_hilly(&self, area: &Area) -> bool {
        self.hills.iter().any(|hill| hill.touches(area))
            || self.behind.parts(area).any(|(_, it, area)| it.is_hilly(&area))
    }
}

/// How much `height` rises around a place, as a share of the way along the unit vector `towards`.
fn rise((x, z): (f32, f32), towards: (f32, f32), height: impl Fn(f32, f32) -> f32) -> f32 {
    const REACH: f32 = 0.5;
    let at = |far: f32| height(x + towards.0 * far, z + towards.1 * far);
    (at(REACH) - at(-REACH)) / (2.0 * REACH)
}
