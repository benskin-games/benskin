//! Which animals there are, and what each of them can do.

/// An animal that lives beside a street.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Begs where people cook and eat.
    Cat,
    /// Lives in the yards of the old quarters, in twos.
    Duck,
    /// A white bird that looks for insects in the grass, in twos.
    Egret,
    /// Grazes where few people live.
    Donkey,
    /// Rests beside the road to the north, where it comes from.
    Camel,
    /// For sale at a cattle market, in a pen or tied under the shed.
    Zebu,
    /// For sale at a cattle market, in a pen.
    Goat,
}

impl Kind {
    /// All of them.
    pub const ALL: [Self; 7] =
        [Self::Cat, Self::Duck, Self::Egret, Self::Donkey, Self::Camel, Self::Zebu, Self::Goat];
    /// Those who live on open ground.
    pub(super) const FREE: [Self; 5] =
        [Self::Cat, Self::Duck, Self::Egret, Self::Donkey, Self::Camel];

    /// Whether it is for sale at a cattle market. Then it is used to people and traffic.
    #[must_use]
    pub fn is_for_sale(self) -> bool {
        matches!(self, Self::Zebu | Self::Goat)
    }

    /// Its length, height and width: those of its model.
    #[must_use]
    pub fn size(self) -> [f32; 3] {
        match self {
            Self::Cat => [0.63, 0.34, 0.12],
            Self::Duck => [0.55, 0.42, 0.21],
            Self::Egret => [0.46, 0.62, 0.19],
            Self::Donkey => [1.54, 1.25, 0.42],
            Self::Camel => [2.69, 2.1, 0.67],
            Self::Zebu => [2.3, 1.6, 0.8],
            Self::Goat => [0.95, 0.76, 0.32],
        }
    }

    /// How many live together.
    pub(super) fn together(self) -> usize {
        match self {
            Self::Duck | Self::Egret => 2,
            _ => 1,
        }
    }

    /// From one home of this kind to the next, at least.
    pub(super) fn spacing(self) -> f32 {
        match self {
            Self::Cat => 80.0,
            Self::Duck | Self::Egret => 110.0,
            _ => 200.0,
        }
    }

    /// How far from its home it strolls.
    pub(super) fn strolls(self) -> f32 {
        match self {
            Self::Cat | Self::Duck => 2.5,
            Self::Egret => 3.5,
            _ => 5.0,
        }
    }

    /// Its speed when it has time.
    pub(super) fn walks(self) -> f32 {
        match self {
            Self::Cat => 0.4,
            Self::Duck => 0.16,
            Self::Egret => 0.38,
            Self::Donkey => 0.95,
            Self::Camel => 1.4,
            Self::Zebu => 0.8,
            Self::Goat => 0.5,
        }
    }

    /// How near someone on foot may come before it runs. A donkey or a camel belongs to someone, and
    /// is used to people.
    pub(super) fn shies_at(self) -> f32 {
        match self {
            Self::Cat | Self::Duck => 3.0,
            Self::Egret => 8.0,
            _ => 0.0,
        }
    }

    /// Its speed when it runs from someone.
    pub(super) fn runs(self) -> f32 {
        match self {
            Self::Cat => 3.0,
            Self::Duck => 1.0,
            Self::Egret => 2.2,
            Self::Donkey => 4.5,
            Self::Camel => 5.0,
            // There is no room to run in a pen.
            Self::Zebu => 2.2,
            Self::Goat => 2.4,
        }
    }
}
