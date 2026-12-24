//! Pieces of the ground, straight or turned with their street.

/// A rectangle on the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    /// The corner with the lowest `x` and `z`.
    pub low: (f32, f32),
    /// The corner with the highest `x` and `z`.
    pub high: (f32, f32),
}

impl Area {
    /// The area around `middle`, this far on each side.
    #[must_use]
    pub fn around(middle: (f32, f32), half: (f32, f32)) -> Self {
        Self {
            low: (middle.0 - half.0, middle.1 - half.1),
            high: (middle.0 + half.0, middle.1 + half.1),
        }
    }

    /// Its middle.
    #[must_use]
    pub fn middle(&self) -> (f32, f32) {
        ((self.low.0 + self.high.0) / 2.0, (self.low.1 + self.high.1) / 2.0)
    }

    /// Its size along `x` and `z`.
    #[must_use]
    pub fn size(&self) -> (f32, f32) {
        (self.high.0 - self.low.0, self.high.1 - self.low.1)
    }

    /// Whether `x`, `z` is inside.
    #[must_use]
    pub fn contains(&self, x: f32, z: f32) -> bool {
        self.distance(x, z) == 0.0
    }

    /// Whether the two areas share more than an edge.
    #[must_use]
    pub fn overlaps(&self, other: &Self) -> bool {
        self.low.0 < other.high.0
            && other.low.0 < self.high.0
            && self.low.1 < other.high.1
            && other.low.1 < self.high.1
    }

    /// Distance from `x`, `z` to the area: 0 inside.
    #[must_use]
    pub fn distance(&self, x: f32, z: f32) -> f32 {
        let across = (self.low.0 - x).max(x - self.high.0).max(0.0);
        let along = (self.low.1 - z).max(z - self.high.1).max(0.0);
        (across * across + along * along).sqrt()
    }

    /// The same area with this much more on each side.
    #[must_use]
    pub fn grown(&self, by: f32) -> Self {
        Self { low: (self.low.0 - by, self.low.1 - by), high: (self.high.0 + by, self.high.1 + by) }
    }
}

/// A rectangle on the ground that looks any way: the ground of a house beside a crooked lane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lot {
    middle: (f32, f32),
    /// Half its size along `ahead` and across it.
    half: (f32, f32),
    /// The direction of its first side, of length 1.
    ahead: (f32, f32),
}

/// Two lots that share less than this, in metres, only touch.
const TOUCH: f32 = 1e-3;

impl Lot {
    /// The ground around `middle`, this far along `ahead` and across it. `ahead` has the length 1.
    #[must_use]
    pub fn around(middle: (f32, f32), half: (f32, f32), ahead: (f32, f32)) -> Self {
        Self { middle, half, ahead }
    }

    /// Its middle.
    #[must_use]
    pub fn middle(&self) -> (f32, f32) {
        self.middle
    }

    /// Its size along the direction it follows, and across it.
    #[must_use]
    pub fn size(&self) -> (f32, f32) {
        (2.0 * self.half.0, 2.0 * self.half.1)
    }

    /// The direction of its first side.
    #[must_use]
    pub fn ahead(&self) -> (f32, f32) {
        self.ahead
    }

    /// Its four corners, one after the other.
    #[must_use]
    pub fn corners(&self) -> [(f32, f32); 4] {
        let ((x, z), (ahead_x, ahead_z)) = (self.middle, self.ahead);
        [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)].map(|(along, across)| {
            let (along, across) = (along * self.half.0, across * self.half.1);
            (x + along * ahead_x - across * ahead_z, z + along * ahead_z + across * ahead_x)
        })
    }

    /// Whether `x`, `z` is inside.
    #[must_use]
    pub fn contains(&self, x: f32, z: f32) -> bool {
        self.distance(x, z) == 0.0
    }

    /// Distance from `x`, `z` to the lot: 0 inside.
    #[must_use]
    pub fn distance(&self, x: f32, z: f32) -> f32 {
        let (dx, dz) = (x - self.middle.0, z - self.middle.1);
        let along = (dx * self.ahead.0 + dz * self.ahead.1).abs() - self.half.0;
        let across = (dz * self.ahead.0 - dx * self.ahead.1).abs() - self.half.1;
        along.max(0.0).hypot(across.max(0.0))
    }

    /// Whether the two share more than an edge.
    #[must_use]
    pub fn overlaps(&self, other: impl Into<Self>) -> bool {
        let other = other.into();
        let (dx, dz) = (other.middle.0 - self.middle.0, other.middle.1 - self.middle.1);
        let reach = self.half.0 + self.half.1 + other.half.0 + other.half.1;
        if dx.abs().max(dz.abs()) >= reach {
            return false;
        }
        // Two rectangles are apart when the direction of one of their sides shows a gap.
        let half_along = |lot: &Self, (x, z): (f32, f32)| {
            let (ahead_x, ahead_z) = lot.ahead;
            lot.half.0 * (ahead_x * x + ahead_z * z).abs()
                + lot.half.1 * (ahead_x * z - ahead_z * x).abs()
        };
        let sides = [self.ahead, other.ahead].map(|(x, z)| [(x, z), (-z, x)]);
        sides.as_flattened().iter().all(|&side| {
            let apart = (dx * side.0 + dz * side.1).abs();
            half_along(self, side) + half_along(&other, side) - apart > TOUCH
        })
    }

    /// The same lot with this much more on each side.
    #[must_use]
    pub fn grown(&self, by: f32) -> Self {
        Self { half: (self.half.0 + by, self.half.1 + by), ..*self }
    }
}

impl From<Area> for Lot {
    fn from(area: Area) -> Self {
        let (width, length) = area.size();
        Self::around(area.middle(), (width / 2.0, length / 2.0), (1.0, 0.0))
    }
}

impl From<&Area> for Lot {
    fn from(area: &Area) -> Self {
        (*area).into()
    }
}

impl From<&Self> for Lot {
    fn from(lot: &Self) -> Self {
        *lot
    }
}
