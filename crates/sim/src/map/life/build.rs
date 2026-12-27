//! What stands on the lots of each kind of street.

use fastrand::Rng;

use super::Life;
use crate::map::BuildingKind;

impl Life {
    pub(in crate::map) fn build(self, rng: &mut Rng) -> BuildingKind {
        use BuildingKind::{
            BalconyHouse, Bank, Bar, BlockHouse, BoardHouse, Butcher, Callbox, ContainerLifter,
            Containers, CopyShop, Depot, DockerBar, EarthHouse, Embroiderer, GlassOffice, House,
            Kitchen, LaneHouse, LectureHall, Logs, MinistryOffice, MinistrySlab, MushroomRoofs,
            OpenContainer, PassageHouse, PortGoods, PortTruck, Rooms, Scrapyard, Shop, Smokehouse,
            SoyaGrill, Stall, StiltHouse, StudentRooms, Tailor, TallBuilding, TradingHouse,
            TwoStorey, Unfinished, Villa, Warehouse,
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
            Self::Crafts => &[
                (LaneHouse, 6),
                (PassageHouse, 3),
                (BalconyHouse, 3),
                (Tailor, 3),
                (Embroiderer, 1),
                (SoyaGrill, 2),
                (Butcher, 2),
            ],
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
            Self::Stilts => &[
                (BoardHouse, 8),
                (StiltHouse, 6),
                (Kitchen, 1),
                (Smokehouse, 2),
                (Shop, 2),
                (Bar, 1),
            ],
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
            Self::Fishers => &[
                (BoardHouse, 9),
                (BlockHouse, 6),
                (Smokehouse, 2),
                (Kitchen, 1),
                (Shop, 1),
                (Bar, 1),
            ],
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
}
