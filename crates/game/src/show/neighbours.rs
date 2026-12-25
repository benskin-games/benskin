//! The people of the town who only live there: their models and how fast they walk. Nobody rides with
//! the driver as one of them, so a player never waits for a client who is none.

use crate::walking::Movement;

/// Someone who walks through the town.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Neighbour {
    /// With long braids.
    Hairdresser,
    /// In a wide kaba, with a scarf on her head.
    KabaWoman,
    /// In dusty work clothes and a helmet.
    Mason,
    /// With a yellow veil.
    MilkSeller,
    /// In the robe of the grassfields.
    Notable,
    /// In white.
    Nurse,
    /// In a dark suit.
    Pastor,
    /// In a pressed safari suit.
    Pensioner,
    /// In a red blouse and a wrapper.
    PregnantWoman,
    /// In the colours of the national team.
    Supporter,
    /// In an orange suit of printed cloth.
    Teacher,
    /// In a wide blue boubou.
    Wholesaler,
    /// He carries loads at the market.
    Porter,
    /// In orange, with red gloves.
    RefuseCollector,
}

impl Neighbour {
    /// Everyone.
    pub const ALL: [Self; 14] = [
        Self::Hairdresser,
        Self::KabaWoman,
        Self::Mason,
        Self::MilkSeller,
        Self::Notable,
        Self::Nurse,
        Self::Pastor,
        Self::Pensioner,
        Self::PregnantWoman,
        Self::Supporter,
        Self::Teacher,
        Self::Wholesaler,
        Self::Porter,
        Self::RefuseCollector,
    ];

    /// The name of their model.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Hairdresser => "passenger-hairdresser",
            Self::KabaWoman => "passenger-kaba-woman",
            Self::Mason => "passenger-mason",
            Self::MilkSeller => "passenger-milk-seller",
            Self::Notable => "passenger-notable",
            Self::Nurse => "passenger-nurse",
            Self::Pastor => "passenger-pastor",
            Self::Pensioner => "passenger-pensioner",
            Self::PregnantWoman => "passenger-pregnant-woman",
            Self::Supporter => "passenger-supporter",
            Self::Teacher => "passenger-teacher",
            Self::Wholesaler => "passenger-wholesaler",
            Self::Porter => "street-porter",
            Self::RefuseCollector => "street-refuse-collector",
        }
    }

    /// The speeds at which their feet do not slide, measured in the clips of their files.
    fn steps(self) -> (f32, f32) {
        match self {
            Self::Hairdresser => (1.37, 4.60),
            Self::KabaWoman => (1.40, 4.29),
            Self::Mason => (1.42, 4.78),
            Self::MilkSeller => (1.49, 5.13),
            Self::Notable => (1.37, 4.77),
            Self::Nurse => (1.29, 4.43),
            Self::Pastor => (1.47, 5.04),
            Self::Pensioner => (1.36, 4.65),
            Self::PregnantWoman => (1.37, 4.71),
            Self::Supporter => (1.36, 4.20),
            Self::Teacher => (1.27, 4.19),
            Self::Wholesaler => (1.30, 4.50),
            Self::Porter => (1.39, 4.67),
            Self::RefuseCollector => (1.55, 5.21),
        }
    }

    pub(crate) fn walking(self) -> Movement {
        ("walk", self.steps().0)
    }

    pub(crate) fn running(self) -> Movement {
        ("run", self.steps().1)
    }

    /// Whether they are used to a load on their head.
    pub(crate) fn carries(self) -> bool {
        matches!(self, Self::KabaWoman | Self::MilkSeller | Self::Porter | Self::PregnantWoman)
    }
}
