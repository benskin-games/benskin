//! How much happens beside a street, and what stands there.

use fastrand::Rng;

use super::{BuildingKind, ObjectKind, PASSAGE, VehicleKind};

/// Who lives and works along a street. Packed streets are next to almost empty ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Life {
    /// A heavy axis: tall buildings and banks, next to small shops.
    Axis,
    /// A large road that joins quarters: shops and houses of two floors, with lamps.
    Avenue,
    /// Houses, with a shop or a bar here and there.
    Homes,
    /// Shops and bars side by side. The goods of the traders make the road narrow.
    Trade,
    /// An old quarter: small houses against each other, with a kitchen or a shop between them.
    OldHomes,
    /// A new quarter: villas, houses that nobody finished yet, and many empty lots.
    NewHomes,
    /// Around a bus station: people who wait, minibuses, and those who feed them.
    Station,
    /// A housing estate: villas side by side.
    Estate,
    /// The university: lecture halls far from each other, between lawns and large trees.
    Campus,
    /// Beside the university: rooms for students, and what they eat and copy.
    Students,
    /// Around the ministries: long offices of the state behind railings, trees and lawns. The town
    /// keeps it clean. A ministry that stands alone in another street is as dirty as that street.
    Ministries,
    /// Low wet ground: houses on posts, among banana plants.
    Lowland,
    /// Stores for goods, with a kitchen for those who work there. The factories between them have
    /// their own places, because their chimneys must not touch the high voltage.
    Works,
    /// The port: containers side by side, trucks that wait, and bars for the dockers.
    Port,
    /// Almost nobody.
    Quiet,
    /// A track of trucks past rock and machines. Hardly anybody lives there.
    Quarry,
    /// A road between two neighbourhoods.
    OpenRoad,
    /// Some houses of one family around a swept yard, in the middle of the forest.
    Hamlet,
    /// Nobody: trees and high grass up to the path.
    Forest,
}

impl Life {
    /// Whether gardeners and sweepers of the town look after it.
    #[must_use]
    pub fn is_tended(self) -> bool {
        self == Self::Ministries
    }

    /// Share of the lots that have a building.
    pub(super) fn density(self) -> f32 {
        match self {
            Self::Axis | Self::Trade => 0.97,
            Self::Ministries | Self::Port => 0.95,
            Self::Station | Self::Estate | Self::OldHomes | Self::Homes | Self::Students => 0.94,
            Self::Avenue => 0.88,
            Self::Works => 0.8,
            Self::Lowland => 0.8,
            Self::Campus => 0.7,
            Self::NewHomes => 0.78,
            Self::Quiet => 0.2,
            Self::OpenRoad => 0.12,
            Self::Quarry => 0.05,
            Self::Hamlet => 0.9,
            Self::Forest => 0.0,
        }
    }

    /// Share of the buildings that stand against the next one, without a way between them.
    pub(super) fn closeness(self) -> f32 {
        match self {
            Self::OldHomes => 0.65,
            Self::Axis | Self::Trade | Self::Estate => 0.55,
            Self::Station | Self::Homes => 0.5,
            Self::Avenue => 0.4,
            Self::NewHomes | Self::Students => 0.3,
            Self::Ministries
            | Self::Campus
            | Self::Lowland
            | Self::Works
            | Self::Port
            | Self::Quiet
            | Self::Quarry
            | Self::OpenRoad
            | Self::Hamlet
            | Self::Forest => 0.0,
        }
    }

    /// Free ground between two lots that do not stand against each other, at least and at most.
    pub(super) fn gap(self) -> (f32, f32) {
        match self {
            Self::Axis | Self::Trade | Self::OldHomes => (PASSAGE, 4.5),
            Self::Station | Self::Homes | Self::Estate | Self::Students => (PASSAGE, 5.0),
            Self::Avenue => (PASSAGE, 6.0),
            Self::Lowland => (PASSAGE, 7.0),
            Self::NewHomes => (PASSAGE, 8.0),
            Self::Campus => (14.0, 34.0),
            Self::Port => (PASSAGE, 3.5),
            Self::Ministries => (7.0, 12.0),
            Self::Works => (5.0, 12.0),
            Self::Quiet | Self::Quarry | Self::OpenRoad => (4.0, 10.0),
            Self::Hamlet | Self::Forest => (3.5, 8.0),
        }
    }

    /// What people build where a larger building has no room, the largest first.
    pub(super) fn smaller(self) -> &'static [BuildingKind] {
        use BuildingKind::{Callbox, CopyShop, House, Kitchen, Shop, StiltHouse};
        match self {
            Self::Axis | Self::Avenue | Self::Trade | Self::Station => &[Shop, Callbox],
            Self::Homes | Self::OldHomes => &[House, Shop, Kitchen],
            Self::NewHomes | Self::Estate => &[House],
            Self::Lowland => &[StiltHouse, Kitchen],
            Self::Students => &[CopyShop, Kitchen, Callbox],
            Self::Works => &[Kitchen, Callbox],
            Self::Campus
            | Self::Ministries
            | Self::Port
            | Self::Quarry
            | Self::Quiet
            | Self::OpenRoad
            | Self::Hamlet
            | Self::Forest => &[],
        }
    }

    /// How often people fill the free ground between two buildings, from 0 to 1. A place that must
    /// stay open, such as a lawn or a road between fields, has 0.
    pub(super) fn fills(self) -> f32 {
        match self {
            Self::Axis | Self::Trade | Self::Station => 0.75,
            Self::OldHomes | Self::Homes | Self::Avenue => 0.7,
            Self::NewHomes | Self::Estate | Self::Students => 0.6,
            Self::Lowland | Self::Works => 0.35,
            // The tall grass of a street without neighbours takes the rest.
            Self::Quiet => 0.18,
            Self::Campus
            | Self::Ministries
            | Self::Port
            | Self::Quarry
            | Self::OpenRoad
            | Self::Hamlet
            | Self::Forest => 0.0,
        }
    }

    /// The small buildings between two others. Where none has room, a wall closes the
    /// yard.
    pub(super) fn fillers(self) -> &'static [BuildingKind] {
        use BuildingKind::{Callbox, CopyShop, House, Kitchen, Shop, Stall, StiltHouse};
        match self {
            Self::Axis | Self::Avenue | Self::Trade | Self::Station => {
                &[Stall, Callbox, Kitchen, Shop]
            }
            Self::Homes | Self::OldHomes => &[Stall, Callbox, Kitchen, Shop, House],
            Self::NewHomes => &[House, House, Kitchen, Stall],
            Self::Students => &[CopyShop, Stall, Kitchen, Callbox],
            Self::Quiet => &[Kitchen, Stall],
            Self::Lowland => &[StiltHouse, Kitchen],
            Self::Works => &[Kitchen, Stall, Callbox],
            Self::Estate
            | Self::Campus
            | Self::Ministries
            | Self::Port
            | Self::Quarry
            | Self::OpenRoad
            | Self::Hamlet
            | Self::Forest => &[],
        }
    }

    /// Share of the tries that plant something.
    pub(super) fn greenery(self) -> f32 {
        match self {
            Self::Axis | Self::Avenue | Self::Trade | Self::Station => 0.25,
            Self::Estate => 0.4,
            Self::Ministries => 0.5,
            Self::Lowland => 0.7,
            Self::Campus => 0.8,
            Self::Students => 0.35,
            Self::NewHomes | Self::Works => 0.18,
            Self::Port => 0.1,
            Self::OldHomes | Self::Quarry => 0.3,
            Self::Homes | Self::OpenRoad => 0.55,
            Self::Quiet => 0.9,
            Self::Hamlet => 0.8,
            Self::Forest => 1.0,
        }
    }

    pub(super) fn build(self, rng: &mut Rng) -> BuildingKind {
        use BuildingKind::{
            Bank, Bar, Callbox, ContainerLifter, Containers, CopyShop, Depot, DockerBar,
            EarthHouse, GlassOffice, House, Kitchen, LectureHall, Logs, MinistryOffice,
            MinistrySlab, MushroomRoofs, OpenContainer, PortGoods, PortTruck, Rooms, Scrapyard,
            Shop, Stall, StiltHouse, StudentRooms, TallBuilding, TradingHouse, TwoStorey,
            Unfinished, Villa, Warehouse,
        };
        // Out of 20 lots, how many have each kind.
        let shares: &[(BuildingKind, u8)] = match self {
            Self::Axis => &[
                (Shop, 5),
                (Callbox, 1),
                (Bar, 2),
                (Bank, 3),
                (TallBuilding, 4),
                (GlassOffice, 1),
                (TradingHouse, 1),
                (TwoStorey, 1),
                (Unfinished, 1),
                (House, 1),
            ],
            Self::Avenue => &[
                (Shop, 6),
                (TwoStorey, 5),
                (House, 3),
                (Bar, 2),
                (Callbox, 1),
                (Bank, 1),
                (TradingHouse, 1),
                (Unfinished, 1),
            ],
            Self::Homes => &[
                (House, 6),
                (Rooms, 2),
                (TradingHouse, 1),
                (Callbox, 1),
                (TwoStorey, 3),
                (Villa, 2),
                (Kitchen, 1),
                (Shop, 2),
                (Bar, 1),
                (Unfinished, 1),
            ],
            Self::Trade => {
                &[(Shop, 9), (Bar, 4), (Stall, 4), (Callbox, 1), (Kitchen, 1), (TwoStorey, 1)]
            }
            Self::OldHomes => {
                &[(House, 9), (Rooms, 3), (Kitchen, 3), (Shop, 3), (Bar, 1), (TwoStorey, 1)]
            }
            Self::NewHomes => &[
                (Villa, 6),
                (House, 3),
                (Rooms, 1),
                (TwoStorey, 4),
                (Unfinished, 4),
                (Shop, 1),
                (Bar, 1),
            ],
            Self::Station => &[
                (Shop, 4),
                (Kitchen, 4),
                (Bar, 3),
                (Callbox, 2),
                (Rooms, 2),
                (TwoStorey, 2),
                (House, 1),
                (Bank, 1),
                (TradingHouse, 1),
            ],
            Self::Estate => &[(Villa, 11), (TwoStorey, 5), (House, 1), (Shop, 1), (Unfinished, 2)],
            Self::Campus => &[(LectureHall, 11), (MushroomRoofs, 5), (CopyShop, 4)],
            Self::Students => &[
                (StudentRooms, 5),
                (CopyShop, 4),
                (Kitchen, 3),
                (Shop, 3),
                (Bar, 2),
                (Callbox, 1),
                (Rooms, 2),
            ],
            Self::Ministries => &[
                (MinistrySlab, 7),
                (MinistryOffice, 8),
                (GlassOffice, 2),
                (Bank, 1),
                (TallBuilding, 2),
            ],
            Self::Lowland => {
                &[(StiltHouse, 11), (House, 4), (Kitchen, 2), (Shop, 1), (Bar, 1), (Rooms, 1)]
            }
            Self::Works => &[
                (Warehouse, 6),
                (Depot, 6),
                (Kitchen, 3),
                (Shop, 2),
                (Bar, 1),
                (Callbox, 1),
                (Scrapyard, 1),
            ],
            // No shop: people grow and hunt what they eat, and sell it at the market of a town.
            Self::Hamlet | Self::Forest => &[(EarthHouse, 20)],
            Self::Port => &[
                (Containers, 7),
                (PortTruck, 3),
                (DockerBar, 3),
                (PortGoods, 2),
                (OpenContainer, 1),
                (Logs, 1),
                (ContainerLifter, 1),
                (Kitchen, 2),
            ],
            Self::Quiet | Self::Quarry | Self::OpenRoad => &[
                (House, 10),
                (Kitchen, 3),
                (Shop, 2),
                (Bar, 1),
                (Unfinished, 1),
                (Villa, 1),
                (Scrapyard, 2),
            ],
        };
        let mut roll = rng.u8(0..shares.iter().map(|it| it.1).sum());
        for &(kind, share) in shares {
            if roll < share {
                return kind;
            }
            roll -= share;
        }
        House
    }

    /// The share of the drivers who find a place here beside those who always do, from 0 to 1.
    pub(super) fn fills_its_kerbs(self) -> f32 {
        match self {
            Self::Station | Self::Trade => 1.0,
            Self::Axis => 0.8,
            Self::Avenue | Self::Homes | Self::NewHomes | Self::Estate => 0.5,
            // Narrow lanes.
            Self::OldHomes | Self::Students => 0.3,
            // The guards let nobody park in front of a ministry or a lecture hall.
            Self::Ministries
            | Self::Campus
            | Self::Lowland
            // The trucks take all the room there.
            | Self::Works
            | Self::Port
            | Self::Quiet
            | Self::Quarry
            | Self::OpenRoad
            | Self::Hamlet
            | Self::Forest => 0.0,
        }
    }

    /// What stands beside the road, if anything.
    pub(super) fn parked(self, rng: &mut Rng) -> Option<VehicleKind> {
        use VehicleKind::{
            Bus, Car, DumpTruck, Hatchback, Minibus, Pickup, StationWagon, Suv, Tanker, Taxi,
            Tricycle, Truck,
        };
        let (share, kinds): (f32, &[VehicleKind]) = match self {
            Self::Axis => (0.85, &[Taxi, Hatchback, Taxi, StationWagon, Car, Taxi, Suv, Minibus]),
            Self::Homes | Self::Avenue => {
                (0.55, &[Taxi, Car, Hatchback, Suv, Pickup, Tricycle, Minibus])
            }
            Self::OldHomes => (0.3, &[Taxi, Car, Hatchback, Tricycle]),
            Self::NewHomes => (0.5, &[Car, Hatchback, Suv, Pickup, Taxi]),
            Self::Trade => (0.8, &[Minibus, Tricycle, Truck, Taxi, Pickup]),
            Self::Station => (0.95, &[Minibus, Bus, Minibus, StationWagon, Taxi, Minibus]),
            Self::Estate => (0.5, &[Suv, Car, Suv, Pickup]),
            Self::Campus => (0.35, &[Car, Hatchback, Taxi, Suv, Bus]),
            Self::Students => (0.5, &[Taxi, Hatchback, Taxi, Minibus]),
            // The guards let nobody park in front of a ministry.
            Self::Ministries => (0.0, &[Suv]),
            Self::Lowland => (0.12, &[Tricycle, Car]),
            Self::Works => (0.9, &[Truck, Tanker, Truck, DumpTruck, Pickup, Truck, Tricycle]),
            // Its trucks stand among the containers, and take far fewer triangles than two of these.
            Self::Port => (0.85, &[Tricycle, Pickup, Tricycle, Taxi, Tricycle]),
            Self::Quiet => (0.2, &[Car, Truck, Pickup, DumpTruck]),
            Self::Quarry => (0.6, &[DumpTruck]),
            Self::Hamlet | Self::Forest => (0.0, &[Tricycle]),
            Self::OpenRoad => (0.3, &[StationWagon, Truck, Minibus, Tanker, Taxi, DumpTruck]),
        };
        let kind = rng.choice(kinds).copied();
        kind.filter(|_| rng.f32() < share)
    }

    pub(super) fn plant(self, rng: &mut Rng) -> ObjectKind {
        use ObjectKind::{BananaPlant, Bush, LargeTree, Palm, SmallTree};
        let kinds: &[ObjectKind] = match self {
            Self::Port => &[Bush, Palm],
            Self::Axis | Self::Avenue | Self::Trade | Self::Station | Self::Works => {
                &[SmallTree, Bush, Palm]
            }
            Self::Campus => &[LargeTree, SmallTree, LargeTree, Palm, Bush],
            Self::Students => &[SmallTree, Bush, Palm, BananaPlant],
            Self::Ministries => &[Palm, LargeTree, Bush, Palm],
            Self::Lowland => &[BananaPlant, Palm, Bush, BananaPlant, LargeTree],
            Self::NewHomes | Self::Estate => &[SmallTree, Bush, Palm, SmallTree],
            Self::Homes | Self::OldHomes => &[BananaPlant, SmallTree, LargeTree, Bush, Palm],
            Self::Hamlet => &[BananaPlant, Palm, BananaPlant, SmallTree, Bush],
            Self::Forest => &[Bush, BananaPlant, Bush, Palm],
            Self::Quiet | Self::Quarry | Self::OpenRoad => {
                &[LargeTree, Bush, Palm, BananaPlant, SmallTree, Bush, LargeTree]
            }
        };
        rng.choice(kinds).copied().unwrap_or(Bush)
    }
}
