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
    /// The large mosque, with its green dome and two minarets. It shows from far away.
    Mosque,
    /// The gate of its court: one arch for bikes and people, between two barred ones.
    MosqueGate,
    /// The place to wash before prayer: taps around a basin, under a roof on arches.
    MosqueWash,
    /// The small old mosque among the houses, with one square minaret.
    OldMosque,
    /// The hearth of the men who grill soya, under a roof on posts, with two tables.
    SoyaGrill,
    /// A butcher who sells beef from the hook.
    Butcher,
    /// The open workshop of a tailor, with robes along its front.
    Tailor,
    /// A narrow shop of planks where people embroider caps and robes.
    Embroiderer,
    /// A small old brick house in a narrow lane.
    LaneHouse,
    /// Two homes under one roof, with a passage between them that a bike can take.
    PassageHouse,
    /// A narrow house of two floors, with a balcony over the lane.
    BalconyHouse,
}

impl BuildingKind {
    /// Every kind.
    pub const ALL: [Self; 58] = [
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
        Self::Mosque,
        Self::MosqueGate,
        Self::MosqueWash,
        Self::OldMosque,
        Self::SoyaGrill,
        Self::Butcher,
        Self::Tailor,
        Self::Embroiderer,
        Self::LaneHouse,
        Self::PassageHouse,
        Self::BalconyHouse,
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
            Self::Mosque => (34.8, 22.6, 24.1),
            Self::MosqueGate => (27.5, 4.7, 8.2),
            Self::MosqueWash => (7.2, 7.2, 6.8),
            Self::OldMosque => (9.6, 13.4, 13.1),
            Self::SoyaGrill => (7.2, 5.0, 3.0),
            Self::Butcher => (5.6, 5.6, 3.6),
            Self::Tailor => (6.4, 6.0, 3.5),
            Self::Embroiderer => (5.3, 4.5, 3.1),
            Self::LaneHouse => (6.4, 7.1, 4.5),
            Self::PassageHouse => (9.4, 6.7, 4.8),
            Self::BalconyHouse => (6.6, 7.7, 7.1),
        }
    }

    /// Whether people build against its walls. The builder of a quarter chose the ground around the
    /// others.
    pub(super) fn has_neighbours(self) -> bool {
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
