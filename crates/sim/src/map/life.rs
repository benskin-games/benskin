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
    /// Around the ministries: long offices of the state behind railings, trees and lawns. The town
    /// keeps it clean. A ministry that stands alone in another street is as dirty as that street.
    Ministries,
    /// Low wet ground: houses on posts, among banana plants.
    Lowland,
    /// The port: containers side by side, trucks that wait, and bars for the dockers.
    Port,
    /// Almost nobody.
    Quiet,
    /// A track of trucks past rock and machines. Hardly anybody lives there.
    Quarry,
    /// A road between two neighbourhoods.
    OpenRoad,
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
            Self::Axis | Self::Trade | Self::Ministries | Self::Port => 0.95,
            Self::Station | Self::Estate => 0.85,
            Self::Lowland => 0.6,
            Self::OldHomes | Self::Homes => 0.8,
            Self::Avenue => 0.7,
            Self::NewHomes => 0.6,
            Self::Quiet => 0.2,
            Self::OpenRoad => 0.12,
            Self::Quarry => 0.05,
        }
    }

    /// Free ground between two lots, at least and at most.
    pub(super) fn gap(self) -> (f32, f32) {
        match self {
            Self::Axis | Self::Trade => (PASSAGE, 4.5),
            Self::Port => (PASSAGE, 3.5),
            Self::Station | Self::Estate => (3.0, 7.0),
            Self::Ministries => (7.0, 12.0),
            Self::Lowland => (4.0, 11.0),
            Self::OldHomes => (PASSAGE, 7.0),
            Self::Homes | Self::Avenue => (3.0, 8.0),
            Self::NewHomes => (5.0, 12.0),
            Self::Quiet | Self::Quarry | Self::OpenRoad => (4.0, 10.0),
        }
    }

    /// Share of the tries that plant something.
    pub(super) fn greenery(self) -> f32 {
        match self {
            Self::Axis | Self::Avenue | Self::Trade | Self::Station => 0.25,
            Self::Estate => 0.4,
            Self::Ministries => 0.5,
            Self::Lowland => 0.7,
            Self::NewHomes => 0.18,
            Self::Port => 0.1,
            Self::OldHomes | Self::Quarry => 0.3,
            Self::Homes | Self::OpenRoad => 0.55,
            Self::Quiet => 0.9,
        }
    }

    pub(super) fn build(self, rng: &mut Rng) -> BuildingKind {
        use BuildingKind::{
            Bank, Bar, Callbox, ContainerLifter, Containers, DockerBar, GlassOffice, House,
            Kitchen, Logs, MinistryOffice, MinistrySlab, OpenContainer, PortGoods, PortTruck,
            Rooms, Scrapyard, Shop, Stall, StiltHouse, TallBuilding, TradingHouse, TwoStorey,
            Unfinished, Villa,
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
            // The guards let nobody park in front of a ministry.
            Self::Ministries => (0.0, &[Suv]),
            Self::Lowland => (0.12, &[Tricycle, Car]),
            // Its trucks stand among the containers, and take far fewer triangles than two of these.
            Self::Port => (0.85, &[Tricycle, Pickup, Tricycle, Taxi, Tricycle]),
            Self::Quiet => (0.2, &[Car, Truck, Pickup, DumpTruck]),
            Self::Quarry => (0.6, &[DumpTruck]),
            Self::OpenRoad => (0.3, &[StationWagon, Truck, Minibus, Tanker, Taxi, DumpTruck]),
        };
        let kind = rng.choice(kinds).copied();
        kind.filter(|_| rng.f32() < share)
    }

    pub(super) fn plant(self, rng: &mut Rng) -> ObjectKind {
        use ObjectKind::{BananaPlant, Bush, LargeTree, Palm, SmallTree};
        let kinds: &[ObjectKind] = match self {
            Self::Port => &[Bush, Palm],
            Self::Axis | Self::Avenue | Self::Trade | Self::Station => &[SmallTree, Bush, Palm],
            Self::Ministries => &[Palm, LargeTree, Bush, Palm],
            Self::Lowland => &[BananaPlant, Palm, Bush, BananaPlant, LargeTree],
            Self::NewHomes | Self::Estate => &[SmallTree, Bush, Palm, SmallTree],
            Self::Homes | Self::OldHomes => &[BananaPlant, SmallTree, LargeTree, Bush, Palm],
            Self::Quiet | Self::Quarry | Self::OpenRoad => {
                &[LargeTree, Bush, Palm, BananaPlant, SmallTree, Bush, LargeTree]
            }
        };
        rng.choice(kinds).copied().unwrap_or(Bush)
    }
}
