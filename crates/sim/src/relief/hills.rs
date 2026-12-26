//! The hills under the uneven ground.

use super::Relief;
use crate::map::{Area, Hill};

impl Relief {
    /// The same ground on these hills.
    #[must_use]
    pub fn on_hills(self, hills: Vec<Hill>) -> Self {
        Self { hills, ..self }
    }

    /// Only the hills of this ground: smooth, without any hole or bump.
    #[must_use]
    pub fn smooth(&self) -> Self {
        let hills = Self::flat().on_hills(self.hills.clone());
        Self { waters: self.waters.clone(), ..hills }
    }

    /// How far the hills lift the ground here, in metres. Everything uneven comes on top.
    #[must_use]
    pub fn lifted(&self, x: f32, z: f32) -> f32 {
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
        const REACH: f32 = 0.5;
        if self.hills.is_empty() {
            return 0.0;
        }
        let at = |far: f32| self.lifted(x + towards.0 * far, z + towards.1 * far);
        (at(REACH) - at(-REACH)) / (2.0 * REACH)
    }

    /// Whether a hill lifts any ground of `area`.
    #[must_use]
    pub fn is_hilly(&self, area: &Area) -> bool {
        self.hills.iter().any(|hill| hill.touches(area))
    }
}
