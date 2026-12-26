//! The buildings.

use super::Lot;

mod size;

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

/// Where the chair on the right of a plastic table stands, seen from the table: along the front, and
/// towards the wall, in metres. The one on the left stands opposite. Both look at the table.
pub const CHAIR: (f32, f32) = (0.68, 0.1);

impl BuildingKind {
    /// Every kind.
    pub const ALL: [Self; 81] = [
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
