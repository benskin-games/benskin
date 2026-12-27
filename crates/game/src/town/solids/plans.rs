//! The measures of what is solid, read from the models. A test of the town view, `solids.rs`, compares both.

use benskin_sim::map::BuildingKind;

use self::homes::{FLATS, HOUSES, ROOMS, TWO_STOREYS, UNFINISHED, VILLAS};
pub(super) use self::landmarks::ROUND_CHURCH;
use super::{Block, Plan, UP};

mod campus;
mod cattle;
mod fishers;
mod hill;
mod homes;
mod hospital;
mod landmarks;
mod ministries;
mod mosque;
mod port;
mod quarry;
mod scrapyards;

pub(super) use hospital::RAMPS;
mod village;
mod works;

/// How high the thin posts of a veranda reach, in metres.
pub(super) const POST: f32 = 2.6;

/// The plan of this building, or `None` when it is solid as a whole.
pub(super) fn of(kind: BuildingKind, variant: u8) -> Option<&'static Plan> {
    let one_of = |plans: &'static [Plan]| plans.get(usize::from(variant) % plans.len());
    match kind {
        BuildingKind::House => one_of(&HOUSES),
        BuildingKind::Villa => one_of(&VILLAS),
        BuildingKind::Kitchen => Some(&KITCHEN),
        BuildingKind::Shop => one_of(&SHOPS),
        BuildingKind::Bar => Some(&BAR),
        BuildingKind::Bank => Some(&BANK),
        BuildingKind::TwoStorey => one_of(&TWO_STOREYS),
        BuildingKind::TallBuilding => Some(&FLATS),
        BuildingKind::Unfinished => one_of(&UNFINISHED),
        BuildingKind::Rooms => one_of(&ROOMS),
        BuildingKind::TradingHouse => one_of(&TRADING_HOUSES),
        BuildingKind::GlassOffice => Some(&GLASS_OFFICE),
        BuildingKind::PoliceHut => Some(&POLICE_HUT),
        BuildingKind::StiltHouse => Some(&STILT_HOUSE),
        BuildingKind::StationGate => Some(&STATION_GATE),
        BuildingKind::ChiefHall => Some(&CHIEF_HALL),
        BuildingKind::MarketShed => Some(&MARKET_SHED),
        BuildingKind::StadiumStand => Some(&STADIUM_STAND),
        BuildingKind::RepairShop => Some(&WORKSHOP),
        _ => landmarks::of(kind)
            .or_else(|| cattle::of(kind))
            .or_else(|| campus::of(kind, variant))
            .or_else(|| hospital::of(kind))
            .or_else(|| ministries::of(kind, variant))
            .or_else(|| mosque::of(kind))
            .or_else(|| hill::of(kind, variant))
            .or_else(|| port::of(kind))
            .or_else(|| quarry::of(kind))
            .or_else(|| scrapyards::of(kind))
            .or_else(|| village::of(kind, variant))
            .or_else(|| works::of(kind))
            .or_else(|| fishers::of(kind)),
    }
}

/// A plan with nothing in it.
const NONE: Plan = Plan { floors: &[], blocks: &[], posts: (&[], 0.0), over: &[] };

/// The fence, the beam over the open gate, the hut, the heap, the drum and the tyres.
pub(super) const SCRAPYARD: Plan = Plan {
    blocks: &[
        [-4.55, 4.55, -3.6, -3.42, 2.0],
        [-4.57, -4.42, -3.5, 3.58, 2.0],
        [4.44, 4.58, -3.5, 3.58, 2.0],
        [-4.55, -2.55, 3.42, 3.58, 2.0],
        [2.55, 4.55, 3.42, 3.58, 2.0],
        [-4.0, -1.6, -3.15, -1.3, UP],
        [-2.8, -1.6, -1.3, -0.95, 1.1],
        [-3.1, -1.95, 0.9, 1.9, 0.7],
        [3.42, 3.98, -3.27, -2.73, 0.86],
        [3.27, 3.89, 1.99, 2.63, 0.58],
    ],
    over: &[[-2.7, 2.7, 3.42, 3.58, 2.6]],
    ..NONE
};
/// From one wheel to the other of each old bike in the scrapyard: `x` and `z`.
pub(super) const OLD_BIKES: [((f32, f32), (f32, f32)); 4] = [
    ((-1.08, -2.38), (0.6, -2.4)),
    ((0.37, -0.2), (2.05, -0.5)),
    ((1.14, -1.25), (2.85, -1.45)),
    ((1.78, -1.95), (3.45, -2.35)),
];

/// Two walls of metal sheets, the counter, and an engine and a wheel on the floor.
pub(super) const WORKSHOP: Plan = Plan {
    floors: &[[-2.7, 2.7, -1.92, 1.88, 0.1]],
    blocks: &[
        [-2.62, 2.62, -1.85, -1.65, 2.5],
        [-2.35, -0.3, -1.65, -1.4, 2.0],
        [-2.62, -2.5, -1.85, 1.43, 2.5],
        [-2.6, -0.05, 0.78, 1.28, 1.02],
        [0.59, 1.76, -1.18, -0.76, 0.8],
        [1.23, 1.76, -0.76, 0.14, 0.77],
        [1.77, 2.38, 0.24, 0.85, 0.5],
    ],
    posts: (&[(-2.55, 1.38), (0.0, 1.38), (2.55, 1.38), (2.55, -1.8)], 0.06),
    ..NONE
};

const KITCHEN: Plan =
    Plan { blocks: &[[-1.8, 1.82, -1.45, 1.1, UP], [-1.24, 1.3, 1.33, 1.61, 0.5]], ..NONE };

const SHOPS: [Plan; 4] = [
    Plan {
        floors: &[[-2.69, 2.71, -2.58, 2.55, 0.25]],
        blocks: &[[-2.65, 2.65, -2.5, 1.46, UP], [1.51, 2.01, 1.97, 2.33, 0.7]],
        posts: (&[(-2.44, 2.45), (2.46, 2.45)], 0.05),
        ..NONE
    },
    Plan {
        blocks: &[
            [-2.19, 2.21, -1.25, 2.12, UP],
            [-1.88, 0.75, 2.12, 2.71, 1.1],
            [0.76, 1.96, 2.36, 2.64, 0.5],
        ],
        ..NONE
    },
    Plan {
        blocks: &[
            [-2.69, 2.71, -0.6, 0.85, UP],
            [-2.69, -2.3, 0.85, 1.85, UP],
            [2.3, 2.71, 0.85, 1.85, UP],
            // Its open doors.
            [-2.3, -1.3, 1.6, 2.1, UP],
            [1.4, 2.25, 1.6, 2.1, UP],
            [-1.5, 1.5, 2.05, 2.53, 1.7],
        ],
        posts: (&[(-2.5, 2.61), (2.51, 2.61)], 0.05),
        ..NONE
    },
    Plan {
        floors: &[[-2.9, 2.9, -2.19, 2.54, 0.22]],
        blocks: &[[-2.86, 2.86, -2.11, 1.64, UP], [0.7, 2.1, 1.77, 2.05, 0.7]],
        posts: (&[(-2.6, 2.44), (0.0, 2.44), (2.6, 2.44)], 0.05),
        ..NONE
    },
];

const BAR: Plan = Plan {
    floors: &[[-3.1, 3.1, -2.91, 2.87, 0.25]],
    blocks: &[
        [-3.06, 3.06, -2.83, 0.2, UP],
        [-3.06, 0.34, 0.2, 0.75, UP],
        [1.47, 3.06, 0.2, 1.25, UP],
        [-3.06, -2.35, 0.75, 1.66, 1.7],
        [1.74, 2.34, 1.25, 1.66, 1.7],
    ],
    posts: (&[(-2.9, 2.71), (-1.0, 2.71), (1.0, 2.71), (2.9, 2.71)], 0.06),
    ..NONE
};

/// Four thick pillars carry its porch.
const BANK: Plan = Plan {
    floors: &[[-4.7, 4.7, -4.5, 4.1, 0.3]],
    blocks: &[[-4.57, 4.57, -4.43, 2.68, UP], [2.6, 3.55, 2.68, 3.04, 2.4]],
    posts: (&[(-4.2, 3.53), (-2.0, 3.53), (2.0, 3.53), (4.2, 3.53)], 0.23),
    over: &[[-4.7, 4.7, 2.68, 4.1, 3.6]],
};

/// People walk under their arches. The first one has a room at each end of them.
const TRADING_FLOOR: &[Block] = &[[-7.3, 7.3, -4.8, 4.8, 0.45]];
const TRADING_HOUSES: [Plan; 2] = [
    Plan {
        floors: TRADING_FLOOR,
        blocks: &[
            [-7.08, 7.08, -4.5, 2.55, UP],
            [-7.08, -4.3, 2.55, 4.73, UP],
            [4.3, 7.08, 2.55, 4.73, UP],
        ],
        posts: (
            &[(-4.1, 4.28), (-2.49, 4.28), (-0.83, 4.28), (0.83, 4.28), (2.49, 4.28), (4.1, 4.28)],
            0.24,
        ),
        over: &[[-7.08, 7.08, 2.55, 4.6, 4.3]],
    },
    Plan {
        floors: TRADING_FLOOR,
        blocks: &[[-7.08, 7.08, -4.5, 2.55, UP]],
        posts: (
            &[(-6.75, 4.2), (-4.05, 4.28), (-1.35, 4.28), (1.35, 4.28), (4.05, 4.28), (6.75, 4.2)],
            0.25,
        ),
        over: &[[-7.08, 7.08, 2.55, 4.6, 4.3]],
    },
];

/// Its upper floors stand out over its door and the square in front of it.
const GLASS_OFFICE: Plan = Plan {
    floors: &[[-6.9, 6.9, -5.9, 5.9, 0.25]],
    blocks: &[
        [-6.2, 6.2, -5.68, 4.05, UP],
        [-6.65, -4.75, 2.65, 4.47, UP],
        [4.75, 6.65, 2.65, 4.47, UP],
        [-6.5, -5.9, -5.7, -5.1, UP],
        [5.9, 6.5, -5.7, -5.1, UP],
        [-2.5, -1.9, 4.05, 4.3, UP],
        [1.9, 2.5, 4.05, 4.3, UP],
    ],
    over: &[[-6.9, 6.9, -5.9, 5.9, 3.1]],
    ..NONE
};

const POLICE_HUT: Plan = Plan {
    floors: &[[-2.49, 1.42, -2.01, 1.94, 0.15]],
    blocks: &[
        [-2.41, 1.34, -1.88, 0.8, UP],
        [-0.56, 0.9, 0.8, 1.24, 1.1],
        [1.67, 1.76, 0.5, 0.58, UP],
    ],
    posts: (&[(-2.23, 1.79), (1.17, 1.79)], 0.06),
    ..NONE
};

/// The water is under it, so nobody goes between its posts. Its stairs are in front.
const STILT_HOUSE: Plan =
    Plan { blocks: &[[-3.1, 3.1, -3.08, 2.6, UP], [-0.45, 0.45, 2.6, 3.27, 1.45]], ..NONE };

/// Its two pillars, the booth and the mast. The way through stays free.
const STATION_GATE: Plan = Plan {
    blocks: &[
        [-7.8, -6.2, -0.55, 1.15, UP],
        [1.3, 3.0, -0.55, 1.15, UP],
        [3.47, 5.27, -0.9, 0.9, 3.0],
        [5.8, 6.92, -0.65, 0.45, 0.5],
        [6.05, 6.65, -0.4, 0.2, UP],
    ],
    ..NONE
};

/// Eight legs around a thick pipe, and the hut of the pump. Its tank is high above.
pub(super) const WATER_TOWER: Plan = Plan {
    blocks: &[
        [-3.28, -2.42, -0.23, 0.23, UP],
        [2.3, 3.36, -0.27, 0.28, UP],
        [-2.4, -1.68, 1.62, 2.34, UP],
        [-2.4, -1.68, -2.34, -1.62, UP],
        [1.56, 2.28, 1.62, 2.34, UP],
        [1.56, 2.28, -2.34, -1.62, UP],
        [-0.29, 0.16, -3.21, -2.36, UP],
        [-0.96, 0.84, 2.4, 3.78, UP],
        [-0.61, 0.49, -0.48, 0.48, UP],
    ],
    over: &[[-5.3, 5.3, -5.25, 5.25, 16.4]],
    ..NONE
};

/// Twelve thick posts carry the roof of straw around its walls.
const CHIEF_HALL: Plan = Plan {
    floors: &[[-5.75, 5.75, -5.75, 5.75, 0.18]],
    blocks: &[[-4.6, 4.6, -4.6, 4.6, UP], [-1.1, 1.1, 4.6, 4.83, UP]],
    posts: (
        &[
            (-2.7, 5.4),
            (0.0, 5.4),
            (2.7, 5.4),
            (-2.7, -5.4),
            (0.0, -5.4),
            (2.7, -5.4),
            (5.4, -2.7),
            (5.4, 0.0),
            (5.4, 2.7),
            (-5.4, -2.7),
            (-5.4, 0.0),
            (-5.4, 2.7),
        ],
        0.2,
    ),
    over: &[[-6.5, 6.5, -6.5, 6.5, 4.5]],
};

/// The floor, the tables that meet in the middle with the goods on them, and the pillars of the roof.
const MARKET_SHED: Plan = Plan {
    floors: &[[-7.15, 7.15, -3.35, 3.35, 0.16]],
    blocks: &[
        [-6.15, -0.45, -2.3, -1.05, 1.3],
        [0.45, 6.15, -2.3, -1.05, 1.3],
        [-6.15, -0.45, 1.05, 2.3, 1.3],
        [0.45, 6.15, 1.05, 2.3, 1.3],
        [-0.45, 0.45, -2.3, -1.5, 1.3],
        [-0.45, 0.45, 1.5, 2.3, 1.3],
    ],
    posts: (
        &[
            (-6.58, -3.0),
            (-3.28, -3.0),
            (0.0, -3.0),
            (3.28, -3.0),
            (6.58, -3.0),
            (-6.58, 3.0),
            (-3.28, 3.0),
            (0.0, 3.0),
            (3.28, 3.0),
            (6.58, 3.0),
        ],
        0.17,
    ),
    ..NONE
};

/// The seats up to the wall before them, and the steps at the back.
const STADIUM_STAND: Plan = Plan {
    blocks: &[
        [-22.16, 22.16, -5.4, 5.99, UP],
        [-1.7, -1.35, -5.96, -5.4, UP],
        [1.35, 1.7, -5.96, -5.4, UP],
    ],
    ..NONE
};
