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
    /// In an old hat, for a day among the cocoa trees.
    CocoaFarmer,
    /// From the port, in a vest.
    Docker,
    /// From the lake.
    Fisherman,
    /// She sells smoked fish.
    Fishmonger,
    /// White with the dust of the quarry.
    QuarryWorker,
    /// On her way to the university.
    StudentWoman,
    /// With a tape around his neck.
    Tailor,
    /// From the fields of tea.
    TeaPicker,
    /// In a leather apron.
    Welder,
}

impl Neighbour {
    /// Everyone.
    pub const ALL: [Self; 23] = [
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
        Self::CocoaFarmer,
        Self::Docker,
        Self::Fisherman,
        Self::Fishmonger,
        Self::QuarryWorker,
        Self::StudentWoman,
        Self::Tailor,
        Self::TeaPicker,
        Self::Welder,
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
            Self::CocoaFarmer => "passenger-cocoa-farmer",
            Self::Docker => "passenger-docker",
            Self::Fisherman => "passenger-fisherman",
            Self::Fishmonger => "passenger-fishmonger",
            Self::QuarryWorker => "passenger-quarry-worker",
            Self::StudentWoman => "passenger-student-woman",
            Self::Tailor => "passenger-tailor",
            Self::TeaPicker => "passenger-tea-picker",
            Self::Welder => "passenger-welder",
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
            Self::CocoaFarmer => (1.43, 4.70),
            Self::Docker => (1.62, 5.50),
            Self::Fisherman => (1.43, 4.86),
            Self::Fishmonger => (1.37, 4.76),
            Self::QuarryWorker => (1.47, 4.76),
            Self::StudentWoman => (1.41, 4.84),
            Self::Tailor => (1.51, 5.00),
            Self::TeaPicker => (1.38, 4.76),
            Self::Welder => (1.51, 5.00),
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
        matches!(
            self,
            Self::KabaWoman
                | Self::MilkSeller
                | Self::Porter
                | Self::PregnantWoman
                | Self::Fishmonger
        )
    }
}
