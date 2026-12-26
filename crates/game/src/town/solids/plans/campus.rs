//! The university. A rider gets behind the pillars of the faculty, along the galleries of the lecture
//! halls and of the student rooms, and below the stairs.

use benskin_sim::map::BuildingKind;

use super::{NONE, Plan, UP};

/// The plan of this building, or `None` when it is solid as a whole.
pub(super) fn of(kind: BuildingKind, variant: u8) -> Option<&'static Plan> {
    match kind {
        BuildingKind::Faculty => Some(&FACULTY),
        BuildingKind::LectureHall => LECTURE_HALLS.get(usize::from(variant) % LECTURE_HALLS.len()),
        BuildingKind::StudentRooms => Some(&STUDENT_ROOMS),
        BuildingKind::CopyShop => Some(&COPY_SHOP),
        _ => None,
    }
}

/// The left wing, the tower, the wing behind the gallery, and the pillars, two and two.
const FACULTY: Plan = Plan {
    blocks: &[
        [-15.25, -7.0, -5.75, 4.6, UP],
        [-7.0, -3.0, -5.75, 5.15, UP],
        [-3.0, 15.25, -5.75, 2.8, UP],
        [-3.0, -2.25, 4.05, 4.8, UP],
        [1.35, 2.15, 4.05, 4.8, UP],
        [5.7, 6.5, 4.05, 4.8, UP],
        [10.05, 10.85, 4.05, 4.8, UP],
        [14.4, 15.2, 4.05, 4.8, UP],
    ],
    ..NONE
};

const LECTURE_HALLS: [Plan; 2] = [
    // The hall, and the three supports on its high side.
    Plan {
        blocks: &[
            [-12.25, 11.1, -7.3, 6.5, UP],
            [11.1, 13.3, -6.7, -6.2, UP],
            [11.1, 13.3, -0.55, -0.1, UP],
            [11.1, 13.3, 5.55, 6.0, UP],
        ],
        ..NONE
    },
    // The fan, cut in slices, and the two pillars of the porch.
    Plan {
        blocks: &[
            [-3.0, 3.0, -6.65, 4.3, UP],
            [-5.7, -3.0, -6.05, 4.3, UP],
            [3.0, 5.7, -6.05, 4.3, UP],
            [-6.4, -5.7, -5.15, 3.55, UP],
            [5.7, 6.4, -5.15, 3.55, UP],
            [-7.1, -6.4, -4.75, 2.70, UP],
            [6.4, 7.1, -4.75, 2.70, UP],
            [-7.8, -7.1, -4.35, 1.80, UP],
            [7.1, 7.8, -4.35, 1.80, UP],
            [-8.5, -7.8, -3.80, 0.75, UP],
            [7.8, 8.5, -3.80, 0.75, UP],
            [-9.2, -8.5, -3.25, -0.10, UP],
            [8.5, 9.2, -3.25, -0.10, UP],
            [-9.9, -9.2, -2.50, -1.05, UP],
            [9.2, 9.9, -2.50, -1.05, UP],
        ],
        posts: (&[(-3.5, 6.6), (3.5, 6.6)], 0.28),
        ..NONE
    },
];

/// The rooms, the stairs with their landing, the pillars of the gallery, the pots and the feet of the
/// water tower.
const STUDENT_ROOMS: Plan = Plan {
    blocks: &[
        [-10.4, 7.5, -4.3, 2.4, UP],
        [7.5, 8.95, -2.2, 1.85, UP],
        [8.95, 10.4, -2.2, -1.0, UP],
        [-8.8, -8.3, 3.2, 3.7, 1.2],
        [0.15, 0.65, 3.2, 3.7, 1.2],
    ],
    posts: (
        &[
            (-10.1, 3.75),
            (-7.2, 3.75),
            (-4.3, 3.75),
            (-1.4, 3.75),
            (1.5, 3.75),
            (4.4, 3.75),
            (7.35, 3.75),
            (10.25, 3.75),
            (8.25, -3.95),
            (9.75, -3.95),
            (8.25, -2.45),
            (9.75, -2.45),
        ],
        0.15,
    ),
    ..NONE
};

/// The hut with its counter, the chair, and the two posts under its roof.
const COPY_SHOP: Plan = Plan {
    blocks: &[[-2.05, 2.02, -1.9, 1.05, UP], [-0.1, 0.8, 1.25, 2.15, 1.1]],
    posts: (&[(-1.94, 1.6), (1.95, 1.6)], 0.06),
    ..NONE
};
