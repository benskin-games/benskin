//! Which animals come to the water, and what each of them can do.

/// An animal that comes to a puddle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Guest {
    /// Rolls on its back in the mud, then drinks.
    Pig,
    /// Drinks.
    Goat,
    /// Drinks.
    Dog,
    /// Drinks.
    Zebu,
}

impl Guest {
    /// All of them.
    pub const ALL: [Self; 4] = [Self::Pig, Self::Goat, Self::Dog, Self::Zebu];

    /// Its length, height and width.
    #[must_use]
    pub fn size(self) -> [f32; 3] {
        match self {
            Self::Pig => [1.1, 0.65, 0.35],
            Self::Goat => [0.95, 0.76, 0.32],
            Self::Dog => [0.95, 0.64, 0.24],
            Self::Zebu => [2.3, 1.5, 0.6],
        }
    }

    /// Whether it plays in the mud.
    #[must_use]
    pub fn plays(self) -> bool {
        self == Self::Pig
    }

    /// How far before its middle its muzzle is while it drinks.
    pub(super) fn muzzle(self) -> f32 {
        match self {
            Self::Pig => 0.45,
            Self::Goat => 0.31,
            Self::Dog => 0.34,
            Self::Zebu => 0.7,
        }
    }

    /// Its speed when it has time.
    pub(super) fn walks(self) -> f32 {
        match self {
            Self::Pig | Self::Goat => 0.6,
            Self::Dog => 0.7,
            Self::Zebu => 1.2,
        }
    }

    /// Its speed when a bike comes.
    pub(super) fn runs(self) -> f32 {
        match self {
            Self::Pig => 3.0,
            Self::Goat | Self::Dog => 3.4,
            Self::Zebu => 4.2,
        }
    }
}
