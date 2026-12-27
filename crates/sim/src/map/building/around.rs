//! What stands around each kind of building, and what must stay away from it.

use super::BuildingKind;

impl BuildingKind {
    /// Where the plastic tables of a bar stand, along its front, in metres from the middle. This is
    /// for one of the two looks of a [`Terrace`](Self::Terrace). Other kinds have none.
    #[must_use]
    pub fn tables(self, look: u8) -> &'static [f32] {
        match (self, look % 2) {
            (Self::Terrace, 0) => &[-1.95, 0.25],
            (Self::Terrace, _) => &[1.95, -0.25],
            _ => &[],
        }
    }

    /// How far from it nobody parks, in metres. An ambulance or a crowd of pupils needs the room, on its
    /// side of the street.
    pub(in crate::map) fn free_around(self) -> f32 {
        use BuildingKind::{
            Classrooms, Emergency, Hospital, HospitalGate, Lycee, LyceeGate, RepairShop,
        };
        match self {
            Hospital | HospitalGate | Emergency | Lycee | LyceeGate | Classrooms => 12.0,
            // The bikes that wait for the mechanic.
            RepairShop => 5.0,
            _ => 0.0,
        }
    }

    /// Whether it belongs to a quarry. Nobody lives there.
    #[must_use]
    pub fn is_of_a_quarry(self) -> bool {
        use BuildingKind::{
            Boulders, Conveyor, Digger, GravelHeap, QuarryCorner, QuarryFace, SandHeap,
            StoneBreakers, StoneCrusher, StoneScreen, Weighbridge, WheelLoader,
        };
        matches!(
            self,
            QuarryFace
                | QuarryCorner
                | StoneCrusher
                | StoneScreen
                | Conveyor
                | Weighbridge
                | StoneBreakers
                | GravelHeap
                | SandHeap
                | Boulders
                | Digger
                | WheelLoader
        )
    }

    /// Whether people build against its walls. The builder of a quarter chose the ground around the
    /// others.
    pub(in crate::map) fn has_neighbours(self) -> bool {
        matches!(
            self,
            Self::House
                | Self::Villa
                | Self::Kitchen
                | Self::Shop
                | Self::Bar
                | Self::Callbox
                | Self::Stall
                | Self::Bank
                | Self::TwoStorey
                | Self::TallBuilding
                | Self::Unfinished
                | Self::Rooms
                | Self::TradingHouse
                | Self::GlassOffice
                | Self::Scrapyard
                | Self::StiltHouse
                | Self::HillHouse
                | Self::Terrace
                | Self::Display
                | Self::YardWall
                | Self::SoyaGrill
                | Self::Butcher
                | Self::Tailor
                | Self::Embroiderer
                | Self::LaneHouse
                | Self::PassageHouse
                | Self::BalconyHouse
        )
    }

    /// What stands in front of it, on its own ground.
    pub(in crate::map) fn front(self) -> Option<Self> {
        match self {
            Self::Bar => Some(Self::Terrace),
            Self::Shop => Some(Self::Display),
            Self::LectureHall => Some(Self::NoticeBoard),
            _ => None,
        }
    }

    /// How far along the front it stands from the middle, in metres. People walk between tables and
    /// goods, but a board would close the door.
    pub(in crate::map) fn beside_the_door(self) -> f32 {
        if self == Self::NoticeBoard { 9.0 } else { 0.0 }
    }
}
