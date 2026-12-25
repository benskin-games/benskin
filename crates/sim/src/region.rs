//! Every map of the game, and how a rider goes from one to the next.
//!
//! No map can be as large as the country, so each town is a map of its own, and so is each road
//! between two towns. A road leaves its map at a [`Gate`]. On the other side of it, the rider comes
//! in at the gate that leads back.

use crate::map::Map;

/// One map of the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Region {
    /// The town where every game begins.
    #[default]
    LargeTown,
    /// The road between the large town and the mountain town.
    FirstRoad,
    /// A cooler and greener town, below a mountain.
    MountainTown,
    /// The road between the mountain town and the market town.
    SecondRoad,
    /// A town with a large weekly market.
    MarketTown,
}

impl Region {
    /// Every map, in the order of the road.
    pub const ALL: [Self; 5] =
        [Self::LargeTown, Self::FirstRoad, Self::MountainTown, Self::SecondRoad, Self::MarketTown];

    /// Its name in a text that the game keeps. Players have these texts: another name would lose
    /// where they are.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::LargeTown => "large-town",
            Self::FirstRoad => "first-road",
            Self::MountainTown => "mountain-town",
            Self::SecondRoad => "second-road",
            Self::MarketTown => "market-town",
        }
    }

    /// The map with this [`key`](Self::key).
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|it| it.key() == key)
    }

    /// The name of the town, the same in every language. A road has none, and nobody has named the
    /// large town yet.
    #[must_use]
    pub fn name(self) -> Option<&'static str> {
        match self {
            Self::MountainTown => Some("Nkongsamba"),
            Self::MarketTown => Some("Mbouda"),
            Self::LargeTown | Self::FirstRoad | Self::SecondRoad => None,
        }
    }

    /// Whether it is a town, and not a road between two of them.
    #[must_use]
    pub fn is_town(self) -> bool {
        !matches!(self, Self::FirstRoad | Self::SecondRoad)
    }

    /// The next town for a rider who comes from the map `from` and enters this one.
    #[must_use]
    pub fn town_after(self, from: Self) -> Self {
        match (self, from) {
            (Self::FirstRoad, Self::LargeTown) | (Self::SecondRoad, Self::MarketTown) => {
                Self::MountainTown
            }
            (Self::FirstRoad, _) => Self::LargeTown,
            (Self::SecondRoad, _) => Self::MarketTown,
            _ => self,
        }
    }
}

/// How far before the end of its road a gate takes a rider, in metres.
const TAKES_AT: f32 = 5.0;
/// How far from the middle of the road it still does, in metres: up to both edges of the ground
/// that a bike can ride on, so that nobody ends behind it.
const TAKES_BESIDE: f32 = 9.0;
/// How far inside the map a rider comes in, in metres: they do not leave again at once.
const COMES_IN_AT: f32 = 25.0;

/// Where a road leaves the map towards another one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gate {
    /// The end of the road.
    pub at: (f32, f32),
    /// The direction from there into the map, along the road, with the length 1.
    pub inwards: (f32, f32),
    /// The map on the other side.
    pub to: Region,
}

impl Gate {
    /// The gate at the end `at` of a road that comes from `before`.
    pub(crate) fn new(at: (f32, f32), before: (f32, f32), to: Region) -> Self {
        let (x, z) = (before.0 - at.0, before.1 - at.1);
        let length = x.hypot(z);
        Self { at, inwards: (x / length, z / length), to }
    }

    /// Whether a rider at `x`, `z` goes through it.
    #[must_use]
    pub fn takes(&self, x: f32, z: f32) -> bool {
        let (dx, dz) = (x - self.at.0, z - self.at.1);
        let inside = dx * self.inwards.0 + dz * self.inwards.1;
        let across = dz * self.inwards.0 - dx * self.inwards.1;
        inside < TAKES_AT && across.abs() < TAKES_BESIDE
    }

    /// Where a rider who comes through it stands. They look [`inwards`](Self::inwards).
    #[must_use]
    pub fn comes_in(&self) -> (f32, f32) {
        let (x, z) = self.inwards;
        (self.at.0 + x * COMES_IN_AT, self.at.1 + z * COMES_IN_AT)
    }
}

impl Map {
    /// The gate that takes a rider at `x`, `z` to another map.
    #[must_use]
    pub fn leaves(&self, x: f32, z: f32) -> Option<&Gate> {
        self.gates.iter().find(|gate| gate.takes(x, z))
    }

    /// The gate where a rider comes in from the map `from`.
    #[must_use]
    pub fn gate_to(&self, from: Region) -> Option<&Gate> {
        self.gates.iter().find(|gate| gate.to == from)
    }
}

#[cfg(test)]
mod tests;
