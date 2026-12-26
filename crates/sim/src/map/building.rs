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
    /// The power station: a hall of engines and two towers of exhaust pipes.
    PowerStation,
    /// The fenced yard of transformers, where the power lines of the town start.
    TransformerYard,
    /// The fuel of the power station, in three round tanks.
    FuelTanks,
    /// A long store with a dock for trucks.
    Warehouse,
    /// A store with its gable on the road, and a high door that slides.
    Depot,
    /// Where drinks are bottled, below a giant bottle.
    BottlingWorks,
    /// A factory of bricks with a chimney.
    Factory,
    /// A small house on a base of stones, which stays level where the ground falls away.
    HillHouse,
    /// The mast of the telephone networks, in its yard, on top of a hill.
    HillMast,
    /// The smaller roof of a market, on posts, over its tables.
    HillShed,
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
    /// A large church of concrete arches, with a front of coloured glass and a bell tower at its side.
    Cathedral,
    /// A round church under two wide roofs, with an open bell tower.
    RoundChurch,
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
    /// The landmark of the market town: a painted rider climbs a road with his luggage piled high.
    RiderMonument,
    /// One giant drum with three small ones around it, near the market of that town.
    DrumMonument,
    /// The statue of a zebu on its high base, in the middle of the cattle market.
    ZebuStatue,
    /// A pen with a fence of wooden poles, for the zebus that wait for a buyer.
    CattlePen,
    /// Four stalls under one roof, for the pigs and the goats.
    CattleShed,
    /// A ramp of earth and logs: the zebus walk up into a truck.
    CattleRamp,
    /// Trays of cocoa beans that roll out from under a small roof into the sun.
    CocoaDryer,
    /// The open shed where a plantation washes and packs its bananas.
    BananaShed,
    /// The statue of the large town: a fisherman throws his net from his boat.
    FisherStatue,
    /// The statue of the mountain town: a man who laid the rails, with his hammer.
    RailwayStatue,
    /// The statue of the market town: a trader with a basin on her head.
    TraderStatue,
    /// The statue of the town on the slope: a runner climbs the mountain over black stones.
    RunnerStatue,
    /// A tree older than the road beside it, with a trunk as wide as a hut.
    OldBaobab,
    /// The highest tree of the forest: its roots stand like walls around its foot.
    KapokTree,
    /// A cocoa tree full of ripe pods.
    CocoaTree,
    /// A banana plant with its bunch.
    BananaTree,
    /// A house of the forest: walls of earth on poles, under a roof of raffia.
    EarthHouse,
    /// The open hut where the men of a forest village sit: a roof of raffia over two benches and a fire.
    OpenHut,
}

/// Where the chair on the right of a plastic table stands, seen from the table: along the front, and
/// towards the wall, in metres. The one on the left stands opposite. Both look at the table.
pub const CHAIR: (f32, f32) = (0.68, 0.1);

impl BuildingKind {
    /// Every kind.
    pub const ALL: [Self; 77] = [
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
        Self::PowerStation,
        Self::TransformerYard,
        Self::FuelTanks,
        Self::Warehouse,
        Self::Depot,
        Self::BottlingWorks,
        Self::Factory,
        Self::HillHouse,
        Self::HillMast,
        Self::HillShed,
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
        Self::Cathedral,
        Self::RoundChurch,
        Self::ParadeStand,
        Self::OldWagon,
        Self::StadiumStand,
        Self::StadiumTerrace,
        Self::StadiumGate,
        Self::StadiumWall,
        Self::Floodlight,
        Self::Goal,
        Self::MarketShed,
        Self::RiderMonument,
        Self::DrumMonument,
        Self::ZebuStatue,
        Self::CattlePen,
        Self::CattleShed,
        Self::CattleRamp,
        Self::CocoaDryer,
        Self::BananaShed,
        Self::FisherStatue,
        Self::RailwayStatue,
        Self::TraderStatue,
        Self::RunnerStatue,
        Self::OldBaobab,
        Self::KapokTree,
        Self::CocoaTree,
        Self::BananaTree,
        Self::EarthHouse,
        Self::OpenHut,
    ];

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
            Self::PowerStation => (30.0, 20.4, 28.8),
            Self::TransformerYard => (16.8, 12.4, 7.3),
            Self::FuelTanks => (19.2, 12.4, 7.7),
            Self::Warehouse => (24.9, 15.1, 8.6),
            Self::Depot => (17.1, 20.8, 8.7),
            Self::BottlingWorks => (27.2, 16.2, 16.0),
            Self::Factory => (23.2, 15.2, 18.5),
            Self::HillHouse => (8.0, 7.3, 5.7),
            Self::HillMast => (9.4, 9.2, 38.1),
            Self::HillShed => (9.8, 6.6, 3.9),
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
            Self::Cathedral => (23.0, 28.1, 21.8),
            Self::RoundChurch => (27.6, 25.46, 18.1),
            Self::ParadeStand => (23.3, 9.6, 8.0),
            Self::OldWagon => (17.0, 2.6, 3.6),
            Self::StadiumStand => (46.4, 13.1, 9.9),
            Self::StadiumTerrace => (32.2, 6.9, 4.5),
            Self::StadiumGate => (14.4, 6.2, 8.2),
            Self::StadiumWall => (8.0, 0.43, 2.86),
            Self::Floodlight => (4.1, 1.8, 22.2),
            Self::Goal => (7.6, 2.0, 2.6),
            Self::MarketShed => (15.4, 8.0, 4.6),
            Self::RiderMonument => (8.8, 8.8, 5.7),
            Self::DrumMonument => (9.1, 9.1, 9.3),
            Self::ZebuStatue => (6.1, 4.7, 8.1),
            Self::CattlePen => (8.1, 6.6, 1.6),
            Self::CattleShed => (13.3, 8.0, 4.4),
            Self::CattleRamp => (5.9, 2.6, 2.6),
            Self::CocoaDryer => (9.7, 3.3, 3.0),
            Self::BananaShed => (14.2, 8.7, 5.4),
            Self::FisherStatue => (5.2, 3.9, 6.0),
            Self::RailwayStatue => (2.5, 2.2, 4.6),
            Self::TraderStatue => (2.6, 2.6, 5.2),
            Self::RunnerStatue => (4.1, 1.4, 5.0),
            Self::OldBaobab => (13.2, 11.6, 12.7),
            Self::KapokTree => (9.9, 9.0, 9.0),
            Self::CocoaTree => (4.3, 1.2, 4.5),
            Self::BananaTree => (3.7, 1.8, 3.6),
            Self::EarthHouse => (8.0, 6.0, 4.1),
            Self::OpenHut => (7.4, 5.8, 3.8),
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
                | Self::HillHouse
                | Self::Terrace
                | Self::Display
                | Self::YardWall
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
