//! The measures of what is solid, read from the models. A test of the town view, `solids.rs`, compares both.

use benskin_sim::map::BuildingKind;

use super::{Block, Plan, UP};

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
        _ => None,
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

const PLANK_FLOOR: &[Block] = &[[-3.67, 3.55, -3.23, 3.23, 0.34]];
const HOUSES: [Plan; 5] = [
    Plan {
        floors: &[[-3.65, 3.65, -3.34, 3.66, 0.25]],
        blocks: &[[-3.57, 3.57, -3.26, 2.85, UP]],
        ..NONE
    },
    Plan {
        floors: PLANK_FLOOR,
        blocks: &[
            [-3.62, 3.5, -3.13, 2.0, UP],
            [-3.3, -1.45, 2.0, 2.85, 1.2],
            [3.78, 4.05, 0.44, 1.26, 0.47],
        ],
        ..NONE
    },
    Plan {
        floors: PLANK_FLOOR,
        blocks: &[
            [-3.62, 3.5, -3.12, 2.0, UP],
            [-2.05, -1.3, 2.0, 2.8, 1.2],
            [0.9, 1.75, 2.0, 2.9, 1.2],
            [3.78, 4.05, 0.44, 1.26, 0.47],
        ],
        posts: (&[(-3.45, 3.09), (3.33, 3.09)], 0.08),
        ..NONE
    },
    Plan {
        floors: &[[-3.65, 3.65, -2.79, 2.46, 0.22]],
        blocks: &[[-3.27, 3.27, -2.47, 2.05, UP], [2.11, 2.93, 2.67, 2.91, 0.71]],
        ..NONE
    },
    Plan {
        floors: &[[-3.7, 2.86, -2.83, 2.83, 0.22]],
        blocks: &[[-3.3, 2.43, -2.51, 2.42, UP], [2.67, 3.49, 2.64, 2.88, 0.71]],
        ..NONE
    },
];

/// The wall in front of the yard, with its closed gate.
const GATE_WALL: Block = [-6.35, 6.35, 5.7, 6.1, 2.7];
const VILLA_FLOOR: &[Block] = &[[-5.65, 5.65, -5.75, 3.95, 0.35]];
const VILLA: Block = [-5.6, 5.6, -5.65, 2.45, UP];
const VILLA_PILLARS: (&[(f32, f32)], f32) =
    (&[(-2.2, 3.65), (-0.75, 3.65), (0.75, 3.65), (2.2, 3.65)], 0.18);
/// Its porch lies between low walls.
const HIPPED_HOUSE: Plan = Plan {
    floors: &[[-4.5, 4.5, -5.3, 2.9, 0.5]],
    blocks: &[
        [-4.45, 4.45, -5.27, 0.45, UP],
        [-4.45, -3.75, 0.45, 2.8, UP],
        [3.75, 4.45, 0.45, 2.8, UP],
        [-3.75, -1.05, 2.1, 2.8, UP],
        [1.05, 3.75, 2.1, 2.8, UP],
        GATE_WALL,
    ],
    ..NONE
};
const VILLAS: [Plan; 4] = [
    Plan { floors: VILLA_FLOOR, blocks: &[VILLA, GATE_WALL], posts: VILLA_PILLARS, ..NONE },
    HIPPED_HOUSE,
    HIPPED_HOUSE,
    // With the booth of the guard.
    Plan {
        floors: VILLA_FLOOR,
        blocks: &[VILLA, GATE_WALL, [2.42, 4.02, 4.33, 5.95, 2.4]],
        posts: VILLA_PILLARS,
        ..NONE
    },
];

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

const TWO_STOREYS: [Plan; 3] = [
    Plan {
        floors: &[[-4.15, 4.15, -3.85, 4.05, 0.2]],
        blocks: &[[-4.07, 4.07, -3.77, 3.34, UP]],
        posts: (&[(-3.55, 4.24), (1.35, 4.24)], 0.1),
        over: &[[-4.1, 4.1, 3.34, 4.33, 3.0]],
    },
    Plan {
        floors: &[[-3.71, 3.71, -3.88, 4.03, 0.22]],
        blocks: &[[-3.61, 3.61, -3.78, 2.42, UP]],
        posts: (&[(-3.45, 3.75), (-1.72, 3.75), (0.0, 3.75), (1.72, 3.75), (3.45, 3.75)], 0.07),
        over: &[[-3.7, 3.7, 2.42, 3.9, 3.1]],
    },
    // Its balcony goes around the corner.
    Plan {
        floors: &[[-4.65, 4.68, -4.08, 4.24, 0.22]],
        blocks: &[[-4.55, 3.08, -3.98, 2.63, UP]],
        posts: (
            &[
                (-4.39, 3.96),
                (-2.19, 3.96),
                (0.02, 3.96),
                (2.22, 3.96),
                (4.42, 3.96),
                (4.4, 0.23),
                (4.4, -3.78),
            ],
            0.07,
        ),
        over: &[[-4.6, 4.6, 2.63, 4.1, 3.1], [3.08, 4.6, -4.0, 2.63, 3.1]],
    },
];

const FLATS: Plan = Plan {
    floors: &[[-6.15, 6.15, -5.11, 4.69, 0.2]],
    blocks: &[[-6.02, 6.02, -5.03, 4.06, UP]],
    over: &[[-6.1, 6.1, 4.06, 5.0, 2.8]],
    ..NONE
};

/// Two homes in a house that nobody finished. The stairs are on the right.
const HALF_FINISHED: Plan = Plan {
    floors: &[[-4.7, 3.9, -3.76, 3.4, 0.3]],
    blocks: &[
        [-4.67, 3.84, -3.7, 2.5, UP],
        [3.84, 5.0, -2.72, 0.95, UP],
        [-4.67, -0.95, 2.5, 3.43, UP],
        [0.55, 3.84, 2.5, 3.43, UP],
    ],
    over: &[[-0.95, 0.55, 2.5, 3.4, 3.0]],
    ..NONE
};
const UNFINISHED: [Plan; 3] = [
    // Walls on three sides and half of the front, with room to ride in between the posts.
    Plan {
        floors: &[[-5.0, 5.0, -4.15, 3.85, 0.2]],
        blocks: &[
            [-4.97, 4.97, -4.12, -3.75, UP],
            [-4.97, -4.65, -3.75, 3.82, UP],
            [4.65, 4.97, -3.75, 3.82, UP],
            [-4.65, -1.75, 3.4, 3.6, UP],
            [1.75, 4.65, 3.4, 3.6, UP],
            [-1.77, -1.43, 3.48, 3.82, UP],
            [1.43, 1.77, 3.48, 3.82, UP],
            [-1.77, -1.43, -0.32, 0.02, UP],
            [1.43, 1.77, -0.32, 0.02, UP],
        ],
        over: &[[-5.0, 5.0, -4.15, 3.85, 3.2]],
        ..NONE
    },
    HALF_FINISHED,
    HALF_FINISHED,
];

/// A row of doors, and a tap. The first row has a line of washing, the other one a fence.
const ROOMS: [Plan; 2] = [
    Plan {
        floors: &[[-8.3, 8.3, -3.07, 2.53, 0.22]],
        blocks: &[
            [-8.13, 8.13, -2.99, 1.32, UP],
            [2.95, 6.25, 3.17, 3.28, 2.0],
            [7.33, 7.47, 2.73, 3.05, 1.0],
        ],
        ..NONE
    },
    Plan {
        floors: &[[-7.85, 8.75, -3.07, 2.53, 0.22]],
        blocks: &[
            [-7.68, 8.58, -2.99, 1.32, UP],
            [-8.92, -8.8, -1.92, 1.38, 2.0],
            [-7.32, -7.18, 2.73, 3.05, 1.0],
        ],
        ..NONE
    },
];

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
