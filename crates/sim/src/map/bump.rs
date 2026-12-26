//! Holes in the road and speed bumps.

use fastrand::Rng;

use super::{Area, BuildingKind, Map};
use crate::hazard::Source;

/// No hole of a street is closer than this to a river or its bridge, in metres.
const NO_HOLE: f32 = 12.0;
/// No hole has its middle closer to the goods of a trader, in metres.
const BESIDE_GOODS: f32 = 1.2;
/// Nor has a puddle, whose dip is wider: goods on its slope would hang in the air.
const PUDDLE_BESIDE_GOODS: f32 = 3.0;
/// How far beside the middle of a road its holes lie, at most, as a share of half its width.
const PITS: f32 = 0.45;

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

impl Map {
    /// The holes of every street but those of `skipped` areas: more of them on a worse road.
    #[must_use]
    pub fn pits(&self, skipped: &[Area]) -> Vec<Pit> {
        let mut rng = Rng::with_seed(u64::from(self.seed) ^ 0x9175);
        let crossings = self.crossings();
        // Traders fill the holes under their goods.
        let goods = self.buildings().into_iter().filter(|it| it.kind == BuildingKind::Goods);
        let goods: Vec<_> = goods
            .map(|it| (it.area.grown(BESIDE_GOODS), it.area.grown(PUDDLE_BESIDE_GOODS)))
            .collect();
        let mut pits = Vec::new();
        for (number, street) in self.streets.iter().enumerate() {
            if number >= self.older_streets {
                rng = self.numbers_of(street.from, 0x9175);
            }
            let steps = (street.length() / 12.0) as u16;
            // A rare hole even on the best road.
            let chance = 0.03 + 0.5 * (1.0 - street.quality).powi(2);
            for step in 1..steps {
                let along = street.length() * f32::from(step) / f32::from(steps);
                let dug = rng.f32() < chance;
                // Rain fills many holes that are dry on other days.
                let water = match rng.f32() / (1.0 - street.quality) {
                    ..0.15 => Some(Source::Lasting),
                    0.15..0.75 => Some(Source::Rain),
                    _ => None,
                };
                let across = PITS * street.half_width * (2.0 * rng.f32() - 1.0);
                let at = street.point(along, across);
                let near = |other: &(f32, f32)| (other.0 - at.0).hypot(other.1 - at.1) < 12.0;
                let free = !crossings.iter().any(near)
                    && !self.waters.is_near(at.0, at.1, NO_HOLE)
                    // The banks have no holes, and a hole beside them would end in a step.
                    && self.waters.unevenness(at.0, at.1) >= 1.0
                    && skipped.iter().all(|area| !area.contains(at.0, at.1))
                    && goods.iter().all(|(hole, puddle)| {
                        let kept = if water.is_some() { puddle } else { hole };
                        !kept.contains(at.0, at.1)
                    });
                if dug && free {
                    pits.push(Pit { at, water });
                }
            }
        }
        pits
    }
}
