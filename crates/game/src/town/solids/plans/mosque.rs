//! The quarter of the mosque. A bike rides through the gate, under the roof of the washing place, and
//! between the two homes of a passage house.

use benskin_sim::map::BuildingKind;

use super::{NONE, Plan, UP};

/// The plan of this building, or `None` when it is of another quarter.
pub(super) fn of(kind: BuildingKind) -> Option<&'static Plan> {
    match kind {
        BuildingKind::Mosque => Some(&MOSQUE),
        BuildingKind::MosqueGate => Some(&MOSQUE_GATE),
        BuildingKind::MosqueWash => Some(&MOSQUE_WASH),
        BuildingKind::OldMosque => Some(&OLD_MOSQUE),
        BuildingKind::SoyaGrill => Some(&SOYA_GRILL),
        BuildingKind::Butcher => Some(&BUTCHER),
        BuildingKind::Tailor => Some(&TAILOR),
        BuildingKind::Embroiderer => Some(&EMBROIDERER),
        BuildingKind::LaneHouse => Some(&LANE_HOUSE),
        BuildingKind::PassageHouse => Some(&PASSAGE_HOUSE),
        BuildingKind::BalconyHouse => Some(&BALCONY_HOUSE),
        _ => None,
    }
}

/// The hall, the porch, the two minarets, and the pillars of the gallery around the hall.
const MOSQUE: Plan = Plan {
    floors: &[[-13.6, 14.2, -10.9, 8.9, 0.45]],
    blocks: &[
        [-10.45, 10.95, -10.25, 5.55, UP],
        [-12.9, -10.45, -10.25, -9.7, UP],
        [10.95, 13.35, -10.25, -9.7, UP],
        [-11.8, 12.3, 5.35, 5.55, UP],
        [-13.15, -12.75, 4.8, 5.0, UP],
        [13.3, 13.7, 4.8, 5.0, UP],
        [-10.45, -10.25, 5.55, 6.4, UP],
        [10.75, 10.95, 5.55, 6.4, UP],
        [-17.15, -13.55, 5.0, 8.65, UP],
        [14.15, 17.15, -9.5, -6.45, UP],
        [-2.5, -1.35, 7.35, 9.65, UP],
        [-1.35, -0.8, 7.35, 8.0, UP],
        [1.35, 3.05, 7.35, 9.65, UP],
        [-2.45, -1.85, 9.65, 10.15, UP],
        [2.35, 3.0, 9.65, 10.15, UP],
        // The low walls and the flower pots beside the steps.
        [-4.75, -3.15, 8.05, 8.5, 1.45],
        [3.65, 5.25, 8.05, 8.5, 1.45],
        [-3.75, -2.95, 9.05, 9.75, 1.75],
        [3.45, 4.25, 9.05, 9.75, 1.75],
        // The benches.
        [-9.25, -7.4, 5.55, 6.1, 0.9],
        [7.95, 9.8, 5.55, 6.1, 0.9],
    ],
    posts: (
        &[
            (-12.55, -7.05),
            (-12.55, -4.2),
            (-12.55, -1.4),
            (-12.55, 1.4),
            (-12.55, 4.25),
            (-12.55, 7.35),
            (-9.65, 7.6),
            (-6.8, 7.6),
            (-4.0, 7.55),
            (4.5, 7.55),
            (7.35, 7.6),
            (10.15, 7.6),
            (13.05, 7.35),
            (13.05, 4.25),
            (13.05, 1.4),
            (13.05, -1.4),
            (13.05, -4.2),
            (13.05, -7.05),
        ],
        0.33,
    ),
    ..NONE
};

/// On each side of the way: a pillar, a leaf of the open gate, the barred arch for people on foot, a
/// room with its bench, and the thin wall beside it.
const MOSQUE_GATE: Plan = Plan {
    blocks: &[
        [-3.7, -2.1, -0.75, 0.95, UP],
        [-2.4, -2.1, -2.3, -0.75, 2.6],
        [-6.2, -3.7, -0.05, 0.3, 2.6],
        [-6.75, -6.15, -0.75, 0.95, UP],
        [-10.95, -6.75, -1.65, 1.25, 3.4],
        [-10.45, -8.5, 1.25, 1.75, 0.6],
        [-13.7, -10.95, -0.05, 0.35, 2.4],
        [2.1, 3.7, -0.75, 0.95, UP],
        [2.15, 2.45, -2.3, -0.75, 2.6],
        [3.7, 6.2, -0.05, 0.3, 2.6],
        [6.15, 6.75, -0.75, 0.95, UP],
        [6.75, 10.95, -1.65, 1.25, 3.4],
        [8.5, 10.45, 1.25, 1.75, 0.6],
        [10.95, 13.7, -0.05, 0.35, 2.4],
    ],
    ..NONE
};

/// The basin, the four corners and the pillars between them, and the seats.
const MOSQUE_WASH: Plan = Plan {
    floors: &[[-3.2, 3.2, -3.2, 3.2, 0.22]],
    blocks: &[
        [-1.2, 1.25, -1.2, 1.15, 1.4],
        [2.25, 2.9, -2.9, -2.0, UP],
        [2.0, 2.9, 2.3, 2.9, UP],
        [-2.9, -2.0, -2.9, -2.3, UP],
        [-2.9, -2.3, 2.0, 2.9, UP],
        [-0.05, 0.4, -2.9, -2.35, UP],
        [-2.85, -2.35, -0.45, 0.05, UP],
        [2.35, 2.85, -0.1, 0.4, UP],
        [-0.4, 0.05, 2.3, 2.85, UP],
        [-1.8, -1.45, -0.85, -0.5, 0.5],
        [-1.75, -1.45, 0.45, 0.85, 0.5],
        [0.45, 0.85, 1.45, 1.75, 0.5],
        [0.45, 0.85, -1.75, -1.45, 0.5],
    ],
    ..NONE
};

/// The hall, the tower at its corner, and the porch with its pillars, its shelf for shoes and a jar.
const OLD_MOSQUE: Plan = Plan {
    floors: &[[-4.05, 4.7, -6.45, 6.3, 0.36]],
    blocks: &[
        [-3.75, 4.4, -6.2, 3.75, UP],
        [2.05, 4.45, 3.75, 6.0, UP],
        [-3.2, -2.1, 3.75, 4.3, 1.35],
        [-4.7, -4.2, 2.75, 3.35, 0.9],
        [-2.0, -1.45, 5.4, 6.0, UP],
        [-0.15, 0.35, 5.4, 6.0, UP],
        [-3.75, -3.2, 5.4, 5.95, UP],
        [1.6, 2.05, 5.4, 6.0, UP],
    ],
    ..NONE
};

/// The hearth, the drum with coals, the tables with their benches, and the wall of planks behind.
const SOYA_GRILL: Plan = Plan {
    floors: &[[-3.35, 3.3, -2.2, 1.9, 0.14]],
    blocks: &[
        [-2.75, 0.35, 0.7, 1.6, 1.2],
        [1.1, 3.1, 0.65, 1.65, 1.2],
        [-2.7, -1.25, -1.6, -0.2, 0.95],
        [-0.6, 0.8, -1.6, -0.2, 0.95],
        [-3.15, 3.15, -2.1, -1.9, UP],
        [2.45, 3.05, -1.05, -0.55, 1.1],
        [1.4, 2.3, -1.75, -1.45, 1.6],
    ],
    posts: (&[(-3.05, 1.7), (-1.0, 1.75), (1.05, 1.7), (3.05, 1.7)], 0.07),
    ..NONE
};

/// The room behind the counter, and the block, the bench and the drum in front of it.
const BUTCHER: Plan = Plan {
    floors: &[[-2.45, 2.45, -2.5, 2.4, 0.23]],
    blocks: &[
        [-2.4, 2.4, -2.5, -0.75, UP],
        [-2.4, -2.05, -0.75, 0.1, UP],
        [2.0, 2.35, -0.75, 1.2, UP],
        [-2.4, 1.65, 0.3, 1.2, 1.6],
        [-2.15, -0.65, 1.75, 2.05, 0.65],
        [1.8, 2.25, 1.45, 2.0, 1.0],
        [-1.9, -0.45, -0.1, 0.1, 1.6],
        [1.3, 1.65, -0.1, 0.1, 1.6],
    ],
    posts: (&[(-2.25, 2.27), (2.22, 2.25)], 0.07),
    ..NONE
};

/// The room, the tables with their machines, and the clothes that hang in front.
const TAILOR: Plan = Plan {
    floors: &[[-2.85, 2.85, -2.75, 2.6, 0.25]],
    blocks: &[
        [-2.8, 2.8, -2.7, -0.75, UP],
        [-2.75, -2.45, -0.75, 1.2, UP],
        [2.4, 2.75, -0.75, 1.2, UP],
        [1.2, 2.4, -0.05, 0.75, 1.2],
        [-2.05, -1.05, 0.25, 0.85, 1.2],
        [-0.15, 0.9, 0.35, 0.85, 1.2],
        [-2.5, -0.85, 2.0, 2.3, UP],
        [1.25, 2.5, 1.9, 2.3, UP],
        [0.2, 0.55, -0.05, 0.15, 0.9],
        [-1.7, -1.4, -0.15, 0.0, 0.9],
    ],
    posts: (&[(-2.55, 2.42), (2.55, 2.42)], 0.07),
    ..NONE
};

/// The booth, its shutters, and the two tables.
const EMBROIDERER: Plan = Plan {
    floors: &[[-1.95, 1.95, -1.85, 2.1, 0.3]],
    blocks: &[
        [-1.95, 1.95, -1.95, -0.3, UP],
        [-1.95, -1.85, -0.3, 1.45, UP],
        [1.85, 2.0, -0.3, 1.45, UP],
        [-1.4, 0.35, 0.4, 1.05, 1.6],
        [0.35, 1.85, 0.9, 1.1, 1.6],
        [0.0, 1.5, 1.45, 1.8, 0.9],
        [-0.9, -0.65, -0.05, 0.2, 0.9],
        [2.3, 2.5, 1.45, 1.75, UP],
        [-2.5, -2.3, 1.45, 1.75, UP],
    ],
    posts: (&[(-1.85, 2.0), (1.85, 1.98)], 0.07),
    ..NONE
};

/// The house, its bench, and the jars beside the door.
const LANE_HOUSE: Plan = Plan {
    floors: &[[-2.9, 2.9, -3.15, 3.4, 0.2]],
    blocks: &[
        [-2.85, 2.85, -3.4, 2.8, UP],
        [-2.5, -0.7, 2.9, 3.3, 1.5],
        [2.2, 2.75, 2.9, 3.35, 1.0],
        [-0.55, -0.35, 2.95, 3.15, 0.8],
    ],
    ..NONE
};

/// Its two homes. The way between them is 2 metres wide.
const PASSAGE_HOUSE: Plan = Plan {
    blocks: &[
        [-4.35, -0.1, -3.05, 2.75, UP],
        [2.0, 4.4, -3.0, 2.7, UP],
        [-2.6, -2.4, 3.05, 3.2, 1.6],
    ],
    ..NONE
};

/// The house, its stairs, the bench under the balcony, and the pillars that carry it.
const BALCONY_HOUSE: Plan = Plan {
    floors: &[[-2.95, 3.0, -3.55, 3.45, 0.2]],
    blocks: &[
        [-2.9, 2.0, -3.55, 2.6, UP],
        [2.0, 3.0, -2.35, 0.85, UP],
        [-2.2, -0.75, 2.9, 3.3, 0.65],
    ],
    posts: (&[(-2.7, 3.37), (1.78, 3.37), (2.83, 3.37)], 0.12),
    ..NONE
};
