//! The buildings.

use super::Lot;

mod around;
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
    /// The high crane that takes containers off the ships.
    QuayCrane,
    /// The crane on tyres that stands over the containers of the yard.
    YardCrane,
    /// Containers over and beside each other.
    Containers,
    /// A container that people empty: its doors are open.
    OpenContainer,
    /// Trunks from the forest that wait for a ship.
    Logs,
    /// The customs house, with a gallery.
    CustomsHouse,
    /// The gate of the port: a wide roof over two lanes, with a barrier in each.
    PortGate,
    /// Sacks, barrels and crates on the ground.
    PortGoods,
    /// A container that became a bar for the dockers.
    DockerBar,
    /// A bar on the beach: a roof of palm leaves, and tables in the sand.
    BeachTerrace,
    /// A long truck with containers. It stands along the street and looks to its right.
    PortTruck,
    /// The machine that carries a container in front of it.
    ContainerLifter,
    /// A small machine that carries barrels.
    Forklift,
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
    pub const ALL: [Self; 118] = [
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
        Self::QuayCrane,
        Self::YardCrane,
        Self::Containers,
        Self::OpenContainer,
        Self::Logs,
        Self::CustomsHouse,
        Self::PortGate,
        Self::PortGoods,
        Self::DockerBar,
        Self::BeachTerrace,
        Self::PortTruck,
        Self::ContainerLifter,
        Self::Forklift,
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
