//! The buildings.

mod all;
mod around;
mod built;
mod size;

pub use built::Building;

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
    /// The home of a fisherman, of old boards under rusty sheets.
    BoardHouse,
    /// The home of a fisherman, of old cement walls with openwork blocks.
    BlockHouse,
    /// The bar on the beach.
    FishersBar,
    /// The shelter where the boats sell their fish.
    FishShelter,
    /// A small shed where fish is smoked over drums.
    Smokehouse,
    /// The lighthouse of the fishing village.
    Lighthouse,
    /// The faculty of the university, with its red tower and its clock.
    Faculty,
    /// A lecture hall, between lawns.
    LectureHall,
    /// The board in front of a lecture hall, with the marks and the rooms.
    NoticeBoard,
    /// Rooms to rent for students, on three floors.
    StudentRooms,
    /// A hut where students pay for copies.
    CopyShop,
    /// Round concrete roofs on one foot, where students sit in the shade.
    MushroomRoofs,
    /// The gate of the university, wide enough for two cars.
    CampusGate,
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
    /// A repair shop: a driver repairs the bike at its counter.
    RepairShop,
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
