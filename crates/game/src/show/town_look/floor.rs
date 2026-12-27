//! The floors of each model that people walk on. A building whose floor is the ground, such as a
//! stall, has none.

use benskin_sim::{floors::Slab, map::BuildingKind};

use super::{Look, hill};
use crate::mosque_look;

/// A slab from its left to its right side and from its back to its front, this high.
pub(crate) const fn slab(sides: (f32, f32), ends: (f32, f32), up: f32) -> Slab {
    Slab { sides, ends, up }
}

/// Its front is round, so the floor is one slab behind the other, each as wide as fits.
const fn market_hall() -> [Slab; 9] {
    const EDGE: [(f32, f32); 9] = [
        (13.5, -3.3),
        (12.8, -1.6),
        (12.1, 0.0),
        (11.0, 1.5),
        (9.9, 2.95),
        (8.4, 4.1),
        (7.0, 5.15),
        (5.3, 5.85),
        (3.6, 6.55),
    ];
    let mut slabs = [slab((0.0, 0.0), (0.0, 0.0), 0.0); 9];
    let mut at = 0;
    while at < EDGE.len() {
        let (half, front) = EDGE[at];
        slabs[at] = slab((-half, half), (-6.93, front), 0.22);
        at += 1;
    }
    slabs
}

impl Look {
    /// Its verandas, steps and halls. When you change the floor of a model, change it here too. A test
    /// compares them.
    pub(crate) fn floor(self) -> &'static [Slab] {
        let Self::Building(kind, edition) = self else { return &[] };
        match (kind, edition) {
            (BuildingKind::House, 0) => &const { [slab((-3.7, 3.7), (-3.35, 3.7), 0.25)] },
            (BuildingKind::House, 1) => {
                &const {
                    [slab((-3.7, 3.6), (-3.25, 3.25), 0.34), slab((-1.1, 0.95), (3.15, 3.65), 0.17)]
                }
            }
            (BuildingKind::House, 2) => {
                &const {
                    [slab((-3.7, 3.6), (-3.25, 3.25), 0.34), slab((-0.8, 1.25), (3.15, 3.65), 0.17)]
                }
            }
            (BuildingKind::House, 3) => &const { [slab((-3.7, 3.7), (-2.8, 2.6), 0.22)] },
            (BuildingKind::House, _) => &const { [slab((-3.75, 2.85), (-2.85, 2.95), 0.22)] },
            (BuildingKind::Villa, 0 | 3) => &const { [slab((-5.7, 5.7), (-5.8, 4.0), 0.35)] },
            (BuildingKind::Villa, _) => {
                &const {
                    [
                        slab((-4.5, 4.5), (-5.3, 2.85), 0.5),
                        slab((-1.15, 1.15), (2.75, 3.15), 0.33),
                        slab((-1.15, 1.15), (2.75, 3.5), 0.17),
                    ]
                }
            }
            (BuildingKind::Shop, 0) => {
                &const { [slab((-2.7, 2.75), (-2.6, 2.6), 0.25), slab((-0.8, 0.85), (2.55, 2.9), 0.13)] }
            }
            (BuildingKind::Shop, 1) => &const { [slab((-2.2, 2.25), (-1.25, 2.25), 0.22)] },
            (BuildingKind::Shop, 3) => {
                &const { [slab((-2.9, 2.95), (-2.2, 2.55), 0.22), slab((-0.8, 0.85), (2.5, 2.85), 0.11)] }
            }
            (BuildingKind::Bar, _) => {
                &const { [slab((-3.15, 3.1), (-2.95, 2.9), 0.25), slab((-0.85, 0.8), (2.85, 3.2), 0.13)] }
            }
            (BuildingKind::Bank, _) => {
                &const {
                    [
                        slab((-4.75, 4.75), (-4.55, 4.15), 0.3),
                        slab((-1.85, 1.85), (4.05, 4.55), 0.15),
                    ]
                }
            }
            (BuildingKind::TwoStorey, 0) => &const { [slab((-4.2, 4.2), (-3.9, 4.05), 0.2)] },
            (BuildingKind::TwoStorey, 1) => &const { [slab((-3.75, 3.75), (-3.9, 4.05), 0.22)] },
            (BuildingKind::TwoStorey, _) => &const { [slab((-4.65, 4.7), (-4.1, 4.25), 0.22)] },
            (BuildingKind::TallBuilding, _) => &const { [slab((-6.2, 6.2), (-5.15, 4.7), 0.2)] },
            (BuildingKind::Rooms, 0) => &const { [slab((-8.35, 8.35), (-3.1, 2.55), 0.22)] },
            (BuildingKind::Rooms, _) => &const { [slab((-7.85, 8.8), (-3.1, 2.55), 0.22)] },
            (BuildingKind::TradingHouse, _) => {
                &const {
                    [
                        slab((-7.35, 7.35), (-4.85, 4.85), 0.45),
                        slab((-1.35, 1.35), (4.7, 5.15), 0.3),
                        slab((-1.35, 1.35), (4.7, 5.45), 0.15),
                    ]
                }
            }
            (BuildingKind::GlassOffice, _) => &const { [slab((-6.95, 6.95), (-5.95, 5.95), 0.25)] },
            (BuildingKind::HillHouse, _) => hill::floor(edition),
            // The hut at the back.
            (BuildingKind::Scrapyard, _) => &const { [slab((-4.0, -1.65), (-3.2, -1.35), 0.11)] },
            (BuildingKind::MarketHall, _) => &const { market_hall() },
            (BuildingKind::CoveredMarket, _) => {
                &const { [slab((-14.55, 14.6), (-6.18, 6.68), 0.16)] }
            }
            // Each ministry has a few steps, from its door down to the street.
            (BuildingKind::CouncilHall, _) => {
                &const {
                    [
                        slab((-1.1, 1.1), (6.56, 11.11), 0.4),
                        slab((-1.1, 1.1), (11.12, 11.29), 0.27),
                        slab((-1.1, 1.1), (11.3, 11.62), 0.14),
                    ]
                }
            }
            (BuildingKind::MinistryTower, _) => {
                &const {
                    [
                        slab((-1.35, 1.35), (7.38, 9.52), 0.46),
                        // Its round edge.
                        slab((-1.35, 1.35), (9.46, 9.61), 0.42),
                        slab((-1.35, 1.35), (9.62, 9.91), 0.31),
                        slab((-1.35, 1.35), (9.92, 10.28), 0.15),
                    ]
                }
            }
            (BuildingKind::MinistrySlab, 1..) => &const { [slab((-3.9, 3.9), (4.04, 10.49), 0.3)] },
            (BuildingKind::MinistryOffice, 0) => {
                &const {
                    [
                        slab((-1.5, 1.5), (1.22, 3.87), 0.44),
                        slab((-1.5, 1.5), (3.88, 4.23), 0.33),
                        slab((-1.5, 1.5), (4.24, 4.59), 0.22),
                        slab((-1.95, 1.95), (4.6, 10.44), 0.15),
                    ]
                }
            }
            (BuildingKind::MinistryOffice, _) => {
                &const {
                    [
                        slab((-1.5, 1.5), (0.9, 3.35), 0.67),
                        slab((-1.5, 1.5), (3.36, 3.73), 0.53),
                        slab((-1.5, 1.5), (3.74, 4.07), 0.4),
                        slab((-1.5, 1.5), (4.08, 4.45), 0.26),
                        slab((-1.95, 1.95), (4.46, 10.22), 0.18),
                    ]
                }
            }
            // The stairs in the middle, up to the door.
            (BuildingKind::TownHall, _) => {
                &const {
                    [
                        slab((-1.23, 1.25), (3.05, 3.34), 1.14),
                        slab((-1.23, 1.25), (3.35, 3.64), 0.95),
                        slab((-1.23, 1.25), (3.65, 3.94), 0.76),
                        slab((-1.23, 1.25), (3.95, 4.24), 0.57),
                        slab((-1.23, 1.25), (4.25, 4.54), 0.38),
                        slab((-1.23, 1.25), (4.55, 4.84), 0.19),
                    ]
                }
            }
            (BuildingKind::Cathedral, _) => {
                &const {
                    [
                        slab((-1.0, 6.2), (9.3, 13.3), 0.49),
                        slab((-1.0, 6.2), (13.36, 13.66), 0.33),
                        slab((-1.0, 6.2), (13.72, 14.02), 0.17),
                    ]
                }
            }
            (BuildingKind::RoundChurch, _) => {
                &const {
                    [
                        slab((0.4, 3.3), (7.4, 11.68), 0.6),
                        slab((0.4, 3.3), (11.72, 12.03), 0.45),
                        slab((0.4, 3.3), (12.06, 12.36), 0.3),
                        slab((0.4, 3.3), (12.4, 12.7), 0.075),
                    ]
                }
            }
            (BuildingKind::Faculty, _) => {
                &const {
                    [
                        slab((-15.2, 15.2), (-5.7, 5.55), 0.38),
                        slab((1.55, 8.5), (5.56, 5.83), 0.29),
                        slab((1.55, 8.5), (5.84, 6.15), 0.19),
                        slab((1.55, 8.5), (6.16, 6.45), 0.1),
                    ]
                }
            }
            (BuildingKind::LectureHall, 0) => {
                &const {
                    [
                        slab((-12.4, 12.0), (-7.25, 7.6), 0.3),
                        slab((-6.95, 2.0), (7.61, 7.88), 0.2),
                        slab((-6.95, 2.0), (7.89, 8.18), 0.1),
                    ]
                }
            }
            // It is round at the back, and nobody goes there.
            (BuildingKind::LectureHall, _) => {
                &const {
                    [
                        slab((-4.4, 4.4), (-4.0, 4.8), 0.315),
                        slab((-4.4, 4.4), (4.81, 7.44), 0.26),
                        slab((-2.2, 2.2), (7.45, 7.82), 0.13),
                    ]
                }
            }
            (BuildingKind::StudentRooms, _) => {
                &const { [slab((-10.5, 10.6), (-4.35, 4.35), 0.25)] }
            }
            (BuildingKind::CopyShop, _) => &const { [slab((-2.05, 2.05), (-1.95, 1.9), 0.16)] },
            (BuildingKind::ChiefHall, _) => &const { [slab((-5.8, 5.8), (-5.8, 5.8), 0.18)] },
            (BuildingKind::EarthHouse, 0) => &const { [slab((-3.2, 3.2), (-2.4, 2.5), 0.175)] },
            (BuildingKind::EarthHouse, _) => &const { [slab((-3.4, 3.4), (-2.3, 2.35), 0.2)] },
            // The steps in front of the doors of the fishermen.
            (BuildingKind::BoardHouse, _) => {
                &const { [slab((-3.2, -2.2), (2.04, 2.35), 0.1), slab((1.03, 2.03), (2.04, 2.35), 0.1)] }
            }
            (BuildingKind::BlockHouse, _) => {
                &const { [slab((-0.18, 0.8), (2.05, 2.36), 0.1), slab((1.92, 2.9), (2.05, 2.36), 0.1)] }
            }
            (BuildingKind::FishersBar, _) => &const { [slab((-1.0, 0.0), (1.06, 1.38), 0.1)] },
            (BuildingKind::Kitchen, _) => &const { [slab((-1.75, 1.8), (-1.45, 1.0), 0.08)] },
            (BuildingKind::Unfinished, 0) => &const { [slab((-5.05, 5.05), (-4.2, 3.9), 0.2)] },
            (BuildingKind::Unfinished, 1) => &const { [slab((-4.7, 3.9), (-3.8, 3.45), 0.3)] },
            (BuildingKind::Unfinished, _) => &const { [slab((-4.7, 3.9), (-3.85, 3.4), 0.3)] },
            // The factories stand on concrete, a little higher than the ground around them.
            (BuildingKind::PowerStation, _) => {
                &const { [slab((-15.0, 15.0), (-10.2, 10.2), 0.14)] }
            }
            (BuildingKind::TransformerYard, _) => &const { [slab((-8.4, 8.4), (-6.2, 6.2), 0.14)] },
            (BuildingKind::FuelTanks, _) => &const { [slab((-9.6, 9.6), (-6.2, 6.2), 0.14)] },
            (BuildingKind::Warehouse, _) => &const { [slab((-12.4, 12.4), (-7.25, 7.5), 0.14)] },
            (BuildingKind::Depot, _) => &const { [slab((-8.4, 8.4), (-10.4, 10.4), 0.14)] },
            (BuildingKind::BottlingWorks, _) => &const { [slab((-13.6, 13.6), (-8.1, 8.1), 0.14)] },
            (BuildingKind::Factory, _) => &const { [slab((-11.6, 11.6), (-7.6, 7.6), 0.14)] },
            // The steps up to the hall.
            (BuildingKind::Hospital, _) => {
                &const {
                    [
                        slab((-3.6, 3.6), (0.9, 4.4), 0.6),
                        slab((-3.6, 3.6), (4.35, 4.75), 0.46),
                        slab((-3.6, 3.6), (4.7, 5.12), 0.31),
                        slab((-3.6, 3.6), (5.1, 5.5), 0.16),
                    ]
                }
            }
            // The ramp for the stretchers goes down from the floor.
            (BuildingKind::Emergency, _) => {
                &const {
                    [
                        slab((-9.5, 9.5), (-8.25, 2.65), 0.26),
                        slab((-2.4, 2.4), (2.6, 2.9), 0.23),
                        slab((-2.4, 2.4), (2.9, 3.2), 0.19),
                        slab((-2.4, 2.4), (3.2, 3.5), 0.14),
                        slab((-2.4, 2.4), (3.5, 3.8), 0.1),
                        slab((-2.4, 2.4), (3.8, 4.1), 0.055),
                    ]
                }
            }
            (BuildingKind::Ward, _) => {
                &const {
                    [
                        slab((-11.4, 11.4), (-5.8, 5.48), 0.45),
                        slab((-1.6, 1.6), (5.4, 5.78), 0.3),
                        slab((-1.6, 1.6), (5.4, 6.08), 0.15),
                    ]
                }
            }
            (BuildingKind::Pharmacy, _) => {
                &const { [slab((-4.85, 4.85), (-4.9, 4.7), 0.3), slab((1.35, 4.0), (4.6, 4.98), 0.15)] }
            }
            (BuildingKind::Lycee, _) => &const { [slab((-20.0, 20.4), (-6.1, 5.75), 0.45)] },
            (BuildingKind::Classrooms, _) => {
                &const { [slab((-12.4, 12.4), (-4.4, 4.8), 0.3), slab((-3.9, -2.3), (4.8, 5.12), 0.15)] }
            }
            // Under its gallery, and the two steps up to it.
            (BuildingKind::CustomsHouse, _) => {
                &const {
                    [
                        slab((-9.43, 6.4), (-5.65, 5.37), 0.35),
                        slab((-3.12, 0.1), (5.38, 5.69), 0.23),
                        slab((-3.12, 0.1), (5.7, 6.0), 0.12),
                    ]
                }
            }
            (BuildingKind::DockerBar, _) => &const { [slab((-2.45, 3.55), (-2.7, -0.36), 0.17)] },
            (kind, _) => mosque_look::floor(kind),
        }
    }
}
