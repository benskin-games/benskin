//! The buildings.

use super::Lot;

/// Size along the street and across it of what traders put on the road.
pub(super) const GOODS_SIZE: (f32, f32) = (6.0, 1.6);

/// What a building is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildingKind {
    /// A small house with a roof of metal sheets.
    House,
    /// A large house behind a wall with a gate.
    Villa,
    /// A small kitchen of planks.
    Kitchen,
    /// A small shop beside the road.
    Shop,
    /// A bar: quiet by day.
    Bar,
    /// A metal booth where people buy phone credit.
    Callbox,
    /// A market stand: a table under a roof on four posts.
    Stall,
    /// A bank.
    Bank,
    /// A house with one floor above the other.
    TwoStorey,
    /// Several floors of flats.
    TallBuilding,
    /// Several floors that nobody finished.
    Unfinished,
    /// A long low house: a row of rooms to rent, each with its door.
    Rooms,
    /// A large old trading house with a store under its flats.
    TradingHouse,
    /// A high office building of glass.
    GlassOffice,
    /// A yard of old cars and metal.
    Scrapyard,
    /// What traders put on the road to sell.
    Goods,
    /// The tables and chairs in front of a bar.
    Terrace,
    /// The goods in front of a shop.
    Display,
    /// The hut of a police check.
    PoliceHut,
    /// The monument beside the crossroads. Everybody finds their way by it.
    Monument,
    /// A small house with a veranda that is wide enough for a bike: see
    /// [`shortcut`](crate::shortcut).
    Veranda,
    /// A piece of the wall around the yard of a shortcut.
    YardWall,
    /// A house of planks on posts, above the wet ground.
    StiltHouse,
    /// The round hall of the market, four floors high.
    MarketHall,
    /// The gate of the bus station, with its booth and its high mast of lamps.
    StationGate,
    /// The water tower of the housing estate.
    WaterTower,
    /// The hall of a chief, under a high roof of straw.
    ChiefHall,
    /// The high tower of a ministry, behind blades of concrete. It shows from far away.
    MinistryTower,
    /// A long ministry of six floors, with flags in front of it.
    MinistrySlab,
    /// The offices of a ministry behind railings, with a guard at the gate.
    MinistryOffice,
    /// The round hall of the council.
    CouncilHall,
    /// Three carved poles among plants, in the middle of a roundabout.
    CarvedPoles,
    /// The old railway station, on a base of stones.
    RailwayStation,
    /// The long store of the station, with a platform for sacks of coffee.
    GoodsShed,
    /// The gate tower of a market, with a way through.
    MarketGate,
    /// The long hall of a market, with walls of openwork.
    CoveredMarket,
    /// The painted cone of the Lele crossroads.
    LeleMonument,
    /// The town hall, on a base of dark stones.
    TownHall,
    /// The stand from where people watch the parades.
    ParadeStand,
    /// A goods wagon on the last rails of the closed railway.
    OldWagon,
    /// The covered stand of the stadium.
    StadiumStand,
    /// Steps of concrete where people sit in the sun.
    StadiumTerrace,
    /// The arch where people pay to come in, between two booths.
    StadiumGate,
    /// A piece of the wall around the stadium.
    StadiumWall,
    /// One of the high masts with lamps, beside the pitch.
    Floodlight,
    /// A goal, with its net.
    Goal,
    /// The roof of a small market, over tables of concrete.
    MarketShed,
    /// The wall of a quarry, cut in two steps.
    QuarryFace,
    /// The end of a quarry: its wall goes around the pit in an arc.
    QuarryCorner,
    /// The ramp, the hopper and the jaws that break the stones of a quarry, with their long belt.
    StoneCrusher,
    /// The tower that sorts those stones and throws them on two heaps.
    StoneScreen,
    /// A belt on wheels that throws gravel on a tall heap.
    Conveyor,
    /// The scales for trucks at the gate of a quarry, with a hut.
    Weighbridge,
    /// The roofs under which families break stones by hand.
    StoneBreakers,
    /// Gravel that a truck tipped.
    GravelHeap,
    /// Sand that a truck tipped.
    SandHeap,
    /// Rocks that are too large for the crusher.
    Boulders,
    /// An old excavator that rests on its bucket.
    Digger,
    /// An old wheel loader with gravel in its bucket.
    WheelLoader,
    /// The main block of the hospital: four floors with galleries, and a tower with a green cross.
    Hospital,
    /// The way in for emergencies, under a wide roof where bikes and the ambulance stop.
    Emergency,
    /// A long low house of the hospital, with beds.
    Ward,
    /// Six metres of the covered way from one house of the hospital to the next.
    Walkway,
    /// The gate of the hospital, with the house of its guard.
    HospitalGate,
    /// A pharmacy with its green cross.
    Pharmacy,
    /// The lycée: two floors of classrooms behind galleries.
    Lycee,
    /// A row of three classrooms.
    Classrooms,
    /// The gate of the lycée, between two giant pencils.
    LyceeGate,
    /// The flag in the yard of a school.
    FlagMast,
    /// An old wheel rim that a pupil strikes for the break.
    SchoolBell,
    /// A bed on wheels that waits in front of the hospital.
    Stretcher,
    /// A yellow car without wheels in front or glass, on blocks.
    WreckCar,
    /// A small blue car on its sills, with an open door.
    WreckHatchback,
    /// An empty minibus that lost its doors.
    WreckMinibus,
    /// Three flat cars, one on the other.
    WreckStack,
    /// Engines for sale, on a cloth.
    EngineRow,
    /// Doors and bonnets for sale, in a rack.
    PanelRack,
    /// A heap of rusty metal.
    ScrapHeap,
    /// A piece of the fence around a scrapyard, of sheets, bonnets and doors.
    ScrapFence,
    /// The gate of a scrapyard, with a car on top.
    ScrapGate,
    /// A shop of cheap parts, in an old container.
    PartsShop,
    /// The open shed of a mechanic.
    MechanicShed,
}

impl BuildingKind {
    /// Every kind.
    pub const ALL: [Self; 82] = [
        Self::House,
        Self::Villa,
        Self::Kitchen,
        Self::Shop,
        Self::Bar,
        Self::Callbox,
        Self::Stall,
        Self::Bank,
        Self::TwoStorey,
        Self::TallBuilding,
        Self::Unfinished,
        Self::Rooms,
        Self::TradingHouse,
        Self::GlassOffice,
        Self::Scrapyard,
        Self::Goods,
        Self::Terrace,
        Self::Display,
        Self::PoliceHut,
        Self::Monument,
        Self::Veranda,
        Self::YardWall,
        Self::StiltHouse,
        Self::MarketHall,
        Self::StationGate,
        Self::WaterTower,
        Self::ChiefHall,
        Self::MinistryTower,
        Self::MinistrySlab,
        Self::MinistryOffice,
        Self::CouncilHall,
        Self::CarvedPoles,
        Self::RailwayStation,
        Self::GoodsShed,
        Self::MarketGate,
        Self::CoveredMarket,
        Self::LeleMonument,
        Self::TownHall,
        Self::ParadeStand,
        Self::OldWagon,
        Self::StadiumStand,
        Self::StadiumTerrace,
        Self::StadiumGate,
        Self::StadiumWall,
        Self::Floodlight,
        Self::Goal,
        Self::MarketShed,
        Self::QuarryFace,
        Self::QuarryCorner,
        Self::StoneCrusher,
        Self::StoneScreen,
        Self::Conveyor,
        Self::Weighbridge,
        Self::StoneBreakers,
        Self::GravelHeap,
        Self::SandHeap,
        Self::Boulders,
        Self::Digger,
        Self::WheelLoader,
        Self::Hospital,
        Self::Emergency,
        Self::Ward,
        Self::Walkway,
        Self::HospitalGate,
        Self::Pharmacy,
        Self::Lycee,
        Self::Classrooms,
        Self::LyceeGate,
        Self::FlagMast,
        Self::SchoolBell,
        Self::Stretcher,
        Self::WreckCar,
        Self::WreckHatchback,
        Self::WreckMinibus,
        Self::WreckStack,
        Self::EngineRow,
        Self::PanelRack,
        Self::ScrapHeap,
        Self::ScrapFence,
        Self::ScrapGate,
        Self::PartsShop,
        Self::MechanicShed,
    ];

    /// Its size along the street, across it, and its height, in metres: that of its model.
    #[must_use]
    pub fn size(self) -> (f32, f32, f32) {
        match self {
            Self::House => (7.8, 7.6, 4.2),
            Self::Villa => (12.7, 12.4, 8.3),
            Self::Kitchen => (4.1, 3.7, 2.8),
            Self::Shop => (6.0, 5.7, 3.6),
            Self::Bar => (6.5, 6.4, 3.9),
            Self::Callbox => (2.1, 2.0, 2.7),
            Self::Stall => (3.3, 2.3, 2.4),
            Self::Bank => (9.4, 9.0, 8.6),
            Self::TwoStorey => (9.2, 8.7, 7.7),
            Self::TallBuilding => (12.3, 10.2, 17.7),
            Self::Unfinished => (11.0, 8.9, 12.3),
            Self::Rooms => (17.8, 6.6, 3.7),
            Self::TradingHouse => (16.0, 11.0, 10.5),
            Self::GlassOffice => (13.8, 11.8, 31.8),
            Self::Scrapyard => (9.4, 9.4, 3.3),
            Self::Goods => (GOODS_SIZE.0, GOODS_SIZE.1, 1.0),
            Self::Terrace => (5.6, 1.7, 0.9),
            Self::Display => (4.0, 0.9, 0.9),
            Self::PoliceHut => (5.27, 4.35, 4.4),
            Self::Monument => (9.52, 9.52, 14.6),
            Self::Veranda => (12.2, 8.48, 4.15),
            Self::YardWall => (2.04, 0.46, 2.67),
            Self::StiltHouse => (6.9, 7.0, 6.0),
            Self::MarketHall => (28.7, 14.9, 17.7),
            Self::StationGate => (15.6, 2.9, 18.4),
            Self::WaterTower => (10.6, 10.5, 25.2),
            Self::ChiefHall => (13.0, 13.0, 15.0),
            Self::MinistryTower => (22.8, 21.0, 58.0),
            Self::MinistrySlab => (38.0, 21.5, 24.5),
            Self::MinistryOffice => (26.6, 21.5, 14.4),
            Self::CouncilHall => (22.8, 23.3, 15.6),
            Self::CarvedPoles => (10.1, 10.1, 10.6),
            Self::RailwayStation => (15.5, 12.5, 7.4),
            Self::GoodsShed => (27.2, 14.7, 6.9),
            Self::MarketGate => (9.6, 7.4, 10.6),
            Self::CoveredMarket => (30.9, 14.1, 6.5),
            Self::LeleMonument => (6.1, 6.1, 7.7),
            Self::TownHall => (28.1, 11.8, 7.2),
            Self::ParadeStand => (23.3, 9.6, 8.0),
            Self::OldWagon => (17.0, 2.6, 3.6),
            Self::StadiumStand => (46.4, 13.1, 9.9),
            Self::StadiumTerrace => (32.2, 6.9, 4.5),
            Self::StadiumGate => (14.4, 6.2, 8.2),
            Self::StadiumWall => (8.0, 0.43, 2.86),
            Self::Floodlight => (4.1, 1.8, 22.2),
            Self::Goal => (7.6, 2.0, 2.6),
            Self::MarketShed => (15.4, 8.0, 4.6),
            Self::QuarryFace => (32.0, 21.4, 14.8),
            Self::QuarryCorner => (53.8, 23.8, 11.4),
            Self::StoneCrusher => (15.7, 24.9, 7.5),
            Self::StoneScreen => (18.1, 17.9, 7.0),
            Self::Conveyor => (22.7, 9.9, 7.2),
            Self::Weighbridge => (17.2, 8.2, 3.7),
            Self::StoneBreakers => (14.0, 7.8, 2.5),
            Self::GravelHeap => (13.8, 8.3, 2.7),
            Self::SandHeap => (13.8, 8.3, 2.8),
            Self::Boulders => (7.6, 4.8, 2.3),
            Self::Digger => (9.7, 2.9, 4.2),
            Self::WheelLoader => (8.1, 2.8, 3.4),
            Self::Hospital => (39.2, 21.8, 22.4),
            Self::Emergency => (19.0, 16.6, 6.6),
            Self::Ward => (23.6, 12.2, 6.5),
            Self::Walkway => (6.04, 3.04, 3.24),
            Self::HospitalGate => (29.12, 3.8, 6.7),
            Self::Pharmacy => (9.9, 10.2, 5.23),
            Self::Lycee => (40.86, 12.68, 9.74),
            Self::Classrooms => (26.66, 10.25, 4.64),
            Self::LyceeGate => (22.58, 3.02, 6.56),
            Self::FlagMast => (4.0, 4.04, 7.61),
            Self::SchoolBell => (1.7, 0.34, 2.31),
            Self::Stretcher => (2.01, 0.7, 1.8),
            Self::WreckCar => (4.42, 1.73, 1.42),
            Self::WreckHatchback => (3.57, 3.22, 1.35),
            Self::WreckMinibus => (4.43, 1.77, 2.05),
            Self::WreckStack => (4.65, 2.16, 2.7),
            Self::EngineRow => (3.71, 2.16, 0.8),
            Self::PanelRack => (3.6, 1.28, 1.62),
            Self::ScrapHeap => (3.91, 2.77, 1.1),
            Self::ScrapFence => (6.31, 0.63, 2.38),
            Self::ScrapGate => (9.23, 1.88, 5.99),
            Self::PartsShop => (6.67, 4.57, 3.88),
            Self::MechanicShed => (9.27, 7.21, 3.74),
        }
    }

    /// How far from it nobody parks, in metres. An ambulance or a crowd of pupils needs the room, on its
    /// side of the street.
    pub(super) fn free_around(self) -> f32 {
        use BuildingKind::{Classrooms, Emergency, Hospital, HospitalGate, Lycee, LyceeGate};
        match self {
            Hospital | HospitalGate | Emergency | Lycee | LyceeGate | Classrooms => 12.0,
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

    /// What stands in front of it, on its own ground.
    pub(super) fn front(self) -> Option<Self> {
        match self {
            Self::Bar => Some(Self::Terrace),
            Self::Shop => Some(Self::Display),
            _ => None,
        }
    }
}

/// A building, or goods as large as a box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Building {
    /// What it is.
    pub kind: BuildingKind,
    /// The ground it takes. Its first side follows the street.
    pub area: Lot,
    /// Its height.
    pub height: f32,
    /// Which way its front looks: towards its street.
    pub towards: (f32, f32),
    /// Tells it apart from the others of its kind, so that they need not all look the same.
    pub variant: u8,
}
