//! Holes in the road and speed bumps.

use super::Area;
use crate::hazard::Source;

/// A hole in a street that the map digs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pit {
    /// Its middle.
    pub at: (f32, f32),
    /// What fills it, if it is a wide dip and not a pothole.
    pub water: Option<Source>,
}

/// How a speed bump was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BumpKind {
    /// Asphalt, built with the road or by the people who live beside it.
    Built,
    /// Blocks of rubber, bolted on the road next to each other.
    Laid,
}

impl BumpKind {
    /// From the road to the top, in metres.
    #[must_use]
    pub fn height(self) -> f32 {
        match self {
            Self::Built => 0.1,
            Self::Laid => 0.05,
        }
    }

    /// Length along the street, in metres.
    #[must_use]
    pub fn length(self) -> f32 {
        match self {
            Self::Built => 2.0,
            Self::Laid => 0.6,
        }
    }
}

/// A speed bump, from one side of a street to the other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedBump {
    /// How it was made.
    pub kind: BumpKind,
    /// Its middle, in the middle of the street.
    pub at: (f32, f32),
    /// Whether its street goes along `x`.
    pub is_across: bool,
}

impl SpeedBump {
    /// Length across the street, in metres. The asphalt of the best road goes a little further.
    pub const WIDTH: f32 = 8.5;

    /// One that was built on a street along `z`, such as the main street.
    #[must_use]
    pub fn built(z: f32) -> Self {
        Self { kind: BumpKind::Built, at: (0.0, z), is_across: false }
    }

    /// Distance from its middle to `x`, `z`: across the street, then along it.
    #[must_use]
    pub fn locate(&self, x: f32, z: f32) -> (f32, f32) {
        let (dx, dz) = ((x - self.at.0).abs(), (z - self.at.1).abs());
        if self.is_across { (dz, dx) } else { (dx, dz) }
    }

    /// The ground up to `around` metres before and behind it.
    #[must_use]
    pub fn area(&self, around: f32) -> Area {
        let (across, along) = (Self::WIDTH / 2.0, self.kind.length() / 2.0 + around);
        Area::around(self.at, if self.is_across { (along, across) } else { (across, along) })
    }
}
