//! The holes in the ground, with or without water.

/// A round hole: a pothole, or a dip that holds a puddle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hole {
    /// Centre, across the street.
    pub x: f32,
    /// Centre, along the street.
    pub z: f32,
    /// From the centre to the rim, across the street.
    pub half_width: f32,
    /// From the centre to the rim, along the street.
    pub half_length: f32,
    /// From the rim to the bottom.
    pub depth: f32,
    /// Whether the ground around it is level, so water lies in it.
    pub holds_water: bool,
}

impl Hole {
    /// Squared distance to the centre: 0 there, 1 on the rim.
    pub(super) fn distance_squared(&self, x: f32, z: f32) -> f32 {
        let across = (x - self.x) / self.half_width;
        let along = (z - self.z) / self.half_length;
        across * across + along * along
    }

    /// How far water reaches from the centre when its level is `below` the rim, as a share of the
    /// distance to the rim: 1 when the hole is full, 0 when it is empty.
    #[must_use]
    pub fn reach(&self, below: f32) -> f32 {
        let empty = (below / self.depth).clamp(0.0, 1.0).sqrt();
        (1.0 - empty).sqrt()
    }

    pub(super) fn drop(&self, x: f32, z: f32) -> f32 {
        let inside = (1.0 - self.distance_squared(x, z)).max(0.0);
        self.depth * inside * inside
    }
}
