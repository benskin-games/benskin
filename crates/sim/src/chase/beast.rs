//! The temper of each animal.

use super::Kind;

/// An animal with a temper.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Beast {
    /// A stray dog. The fastest one.
    Dog,
    /// A goat with strong opinions about trousers.
    Goat,
    /// A hen. She only knows people on foot.
    Hen,
}

impl Beast {
    /// Every animal.
    pub const ALL: [Self; 3] = [Self::Dog, Self::Goat, Self::Hen];

    /// Length in the direction it goes, height, and width, in metres.
    #[must_use]
    pub fn size(self) -> [f32; 3] {
        match self {
            Self::Dog => [1.05, 0.64, 0.22],
            Self::Goat => [0.95, 0.76, 0.3],
            Self::Hen => [0.4, 0.4, 0.25],
        }
    }

    /// Whom it runs after when it is cross. Dogs and goats also defend their ground against people.
    #[must_use]
    pub fn hunts(self) -> Kind {
        match self {
            Self::Dog | Self::Goat => Kind::Bike,
            Self::Hen => Kind::Person,
        }
    }

    /// How fast it runs. A bike gets away at more than half its top speed.
    #[must_use]
    pub fn runs(self) -> f32 {
        match self {
            Self::Dog => 9.5,
            Self::Goat => 7.5,
            Self::Hen => 4.2,
        }
    }

    /// How fast it goes home.
    pub(super) fn trots(self) -> f32 {
        match self {
            Self::Dog => 2.6,
            Self::Goat => 1.3,
            Self::Hen => 0.8,
        }
    }

    /// How far it notices someone.
    pub(super) fn notices(self) -> f32 {
        match self {
            Self::Dog => 20.0,
            Self::Goat => 14.0,
            Self::Hen => 5.0,
        }
    }

    /// How long it runs before it is out of breath.
    pub(super) fn breath(self) -> f32 {
        match self {
            Self::Dog => 7.0,
            Self::Goat => 5.0,
            Self::Hen => 6.0,
        }
    }

    /// How long it holds on when it bites, and how often it bites.
    pub(super) fn bite(self) -> (f32, u8) {
        match self {
            Self::Dog => (1.1, 1),
            Self::Goat => (0.7, 1),
            Self::Hen => (0.35, 3),
        }
    }
}
