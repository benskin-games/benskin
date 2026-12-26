//! The trees, each as people know it. Their trunks stand where the bike hits them.

use std::f32::consts::TAU;

use bevy::prelude::*;
use fastrand::Rng;

use super::{
    Detail,
    crown::{Cloud, Crown, OUTLINE},
    plant::{Paint, Plant},
    sheet::Cell,
};

const fn paint(cell: Cell, color: [f32; 3]) -> Paint {
    Paint { cell, color: Vec3::from_array(color) }
}

/// A trunk through these places: height, how far it leans along `x` and `z`, and its radius.
fn trunk<const STEPS: usize>(steps: [[f32; 4]; STEPS]) -> [(Vec3, f32); STEPS] {
    steps.map(|[up, x, z, radius]| (Vec3::new(x, up, z), radius))
}

/// Clouds in a ring: their number, how far out and how high they are, half their size, and how much
/// they differ from each other.
fn ring(count: u8, out: f32, up: f32, half: Vec3, differ: f32, rng: &mut Rng) -> Vec<Cloud> {
    let first = rng.f32();
    let mut unlike = |by: f32| 1.0 + by * (rng.f32() * 2.0 - 1.0);
    (0..count)
        .map(|number| {
            let turn = (f32::from(number) / f32::from(count) + first) * TAU;
            let out = Vec2::from_angle(turn) * out * unlike(differ);
            let middle = Vec3::new(out.x, up * unlike(differ * 0.35), out.y);
            (middle, half * unlike(differ))
        })
        .collect()
}

/// A wide dark dome with fruit.
pub(super) fn mango(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = trunk([
        [-0.1, 0.0, 0.0, 0.36],
        [0.35, 0.0, 0.0, 0.24],
        [1.2, 0.04, 0.03, 0.21],
        [1.9, 0.02, -0.03, 0.2],
        [2.7, -0.05, 0.02, 0.15],
    ]);
    let mut clouds = ring(6, 1.65, 3.0, Vec3::new(1.25, 1.0, 1.25), 0.16, rng);
    clouds.extend(ring(3, 0.85, 4.15, Vec3::new(1.25, 1.0, 1.25), 0.14, rng));
    let crown = Crown {
        trunk: &trunk,
        bark: paint(Cell::Bark, [0.95, 0.9, 0.85]),
        branches_from: 2,
        clouds: &clouds,
        leaves: paint(Cell::Long, [0.86, 0.95, 0.86]),
        flowers: None,
        twig: 0.8,
        thick: 2.4,
        hangs: 0.3,
    };
    crown.grow(plant, detail, rng);
    if matches!(detail, Detail::Best | Detail::Good) {
        let ripe = [[1.0, 0.86, 0.36], [1.0, 0.62, 0.32], [0.75, 0.9, 0.4]];
        let sides = if detail == Detail::Best { 10 } else { 7 };
        for number in 0..26usize {
            let (cloud, half) = clouds[number % 6];
            let turn = Vec2::from_angle(rng.f32() * TAU);
            let at =
                cloud + Vec3::new(0.62 * turn.x, -0.7 - 0.25 * rng.f32(), 0.62 * turn.y) * half;
            let skin = Paint { cell: Cell::PaleBark, color: Vec3::from(ripe[number % 3]) * 1.15 };
            plant.ball(at, Vec3::new(0.06, 0.085, 0.06), sides, skin, [0.7, 1.0]);
        }
    }
}

/// The crown of a kapok tree. Up to 9 m, its trunk stands inside the one of the model.
pub(super) fn kapok(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = trunk([
        [-0.1, 0.0, 0.1, 0.55],
        [8.7, 0.0, 0.1, 0.72],
        [12.5, 0.1, 0.0, 0.62],
        [15.5, 0.0, 0.1, 0.5],
        [18.5, 0.0, 0.0, 0.3],
    ]);
    let flat = |wide: f32| Vec3::new(wide, 1.5, wide);
    let mut clouds = ring(8, 5.6, 16.6, flat(3.0), 0.16, rng);
    clouds.extend(ring(5, 2.9, 19.4, flat(3.0), 0.14, rng));
    let crown = Crown {
        trunk: &trunk,
        bark: paint(Cell::PaleBark, [0.92, 0.88, 0.8]),
        branches_from: 2,
        clouds: &clouds,
        leaves: paint(Cell::Small, [0.95, 1.05, 0.85]),
        flowers: None,
        twig: 2.3,
        thick: 0.4,
        hangs: 0.1,
    };
    crown.grow(plant, detail, rng);
}

/// Leaves in flat floors, one above the other.
pub(super) fn almond(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = trunk([
        [-0.1, 0.0, 0.0, 0.28],
        [0.4, 0.0, 0.0, 0.19],
        [2.3, 0.03, 0.02, 0.16],
        [3.7, -0.02, 0.03, 0.12],
        [5.0, 0.02, 0.0, 0.08],
        [6.1, 0.0, 0.0, 0.04],
    ]);
    let flat = |wide: f32| Vec3::new(wide, 0.34, wide);
    let mut clouds = ring(6, 1.75, 2.6, flat(0.95), 0.12, rng);
    clouds.extend(ring(5, 1.3, 4.0, flat(0.85), 0.12, rng));
    clouds.extend(ring(4, 0.75, 5.25, flat(0.65), 0.12, rng));
    clouds.push((Vec3::new(0.0, 6.25, 0.0), flat(0.5)));
    let crown = Crown {
        trunk: &trunk,
        bark: paint(Cell::Bark, [1.05, 1.0, 0.98]),
        branches_from: 2,
        clouds: &clouds,
        leaves: paint(Cell::Round, [1.08, 1.12, 0.95]),
        flowers: None,
        twig: 0.72,
        thick: 2.5,
        hangs: 0.0,
    };
    crown.grow(plant, detail, rng);
}

/// A wide flat crown, red with flowers.
pub(super) fn flamboyant(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = trunk([
        [-0.1, 0.0, 0.0, 0.33],
        [0.4, 0.02, 0.0, 0.21],
        [1.3, 0.1, 0.05, 0.18],
        [2.1, 0.04, 0.12, 0.17],
        [2.7, 0.0, 0.1, 0.12],
    ]);
    let mut clouds = ring(9, 1.95, 3.6, Vec3::new(1.35, 0.4, 1.35), 0.2, rng);
    clouds.extend(ring(5, 1.0, 4.0, Vec3::new(1.5, 0.45, 1.5), 0.18, rng));
    let crown = Crown {
        trunk: &trunk,
        bark: paint(Cell::PaleBark, [0.82, 0.78, 0.76]),
        branches_from: 2,
        clouds: &clouds,
        leaves: paint(Cell::Feather, [1.1, 1.12, 0.9]),
        flowers: Some((paint(Cell::Blossom, [1.42, 1.0, 0.9]), 0.92)),
        twig: 0.68,
        thick: 2.2,
        hangs: 0.08,
    };
    crown.grow(plant, detail, rng);
}

/// A narrow column whose leaves all hang.
pub(super) fn ashoka(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = trunk([[-0.1, 0.0, 0.0, 0.14], [0.8, 0.0, 0.0, 0.1], [6.3, 0.0, 0.0, 0.03]]);
    let clouds: Vec<Cloud> = (0..8u8)
        .map(|step| {
            let along = f32::from(step) / 7.0;
            let wide = 0.72 * (1.0 - along * along * 0.75);
            (Vec3::new(0.0, 1.25 + 5.0 * along, 0.0), Vec3::new(wide, 0.6, wide))
        })
        .collect();
    let crown = Crown {
        trunk: &trunk,
        bark: paint(Cell::Bark, [0.95, 0.92, 0.9]),
        branches_from: 1,
        clouds: &clouds,
        leaves: paint(Cell::Long, [0.95, 1.08, 0.9]),
        flowers: None,
        twig: 0.72,
        thick: 5.0,
        hangs: 0.85,
    };
    crown.grow(plant, detail, rng);
}

/// A high pale trunk with loose leaves.
pub(super) fn eucalyptus(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = trunk([
        [-0.1, 0.0, 0.0, 0.2],
        [0.5, 0.0, 0.0, 0.15],
        [2.4, 0.08, 0.02, 0.13],
        [4.3, 0.02, 0.1, 0.11],
        [6.2, 0.1, 0.06, 0.08],
        [7.8, 0.04, 0.0, 0.05],
        [9.0, 0.0, 0.02, 0.02],
    ]);
    let mut clouds = ring(4, 0.92, 5.3, Vec3::new(0.75, 0.75, 0.75), 0.18, rng);
    clouds.extend(ring(4, 0.9, 7.0, Vec3::new(0.8, 0.8, 0.8), 0.18, rng));
    clouds.extend(ring(3, 0.5, 8.5, Vec3::new(0.7, 0.8, 0.7), 0.12, rng));
    let crown = Crown {
        trunk: &trunk,
        bark: paint(Cell::PaleBark, [1.05, 1.03, 1.0]),
        branches_from: 3,
        clouds: &clouds,
        leaves: paint(Cell::Narrow, [1.02, 1.1, 1.18]),
        flowers: None,
        twig: 0.85,
        thick: 3.2,
        hangs: 0.62,
    };
    crown.grow(plant, detail, rng);
}

/// The tree that gives shade in most yards.
pub(super) fn shade_tree(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = trunk([
        [-0.1, 0.0, 0.0, 0.34],
        [0.4, 0.0, 0.0, 0.22],
        [1.6, 0.06, -0.04, 0.18],
        [2.7, 0.0, 0.04, 0.16],
        [3.7, -0.03, 0.0, 0.1],
    ]);
    let mut clouds = ring(5, 1.5, 3.9, Vec3::new(1.15, 0.95, 1.15), 0.18, rng);
    clouds.extend(ring(3, 0.75, 5.1, Vec3::new(1.15, 1.0, 1.15), 0.15, rng));
    let crown = Crown {
        trunk: &trunk,
        bark: paint(Cell::Bark, [1.0, 0.98, 0.95]),
        branches_from: 2,
        clouds: &clouds,
        leaves: paint(Cell::Small, [1.0, 1.05, 0.9]),
        flowers: None,
        twig: 0.95,
        thick: 2.0,
        hangs: 0.05,
    };
    crown.grow(plant, detail, rng);
}

/// The same, still young.
pub(super) fn young_tree(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = trunk([
        [-0.1, 0.0, 0.0, 0.13],
        [0.5, 0.0, 0.0, 0.09],
        [1.5, 0.04, 0.02, 0.075],
        [2.3, 0.0, -0.02, 0.05],
    ]);
    let mut clouds = ring(3, 0.6, 2.5, Vec3::new(0.7, 0.6, 0.7), 0.15, rng);
    clouds.push((Vec3::new(0.0, 3.15, 0.0), Vec3::new(0.65, 0.6, 0.65)));
    let crown = Crown {
        trunk: &trunk,
        bark: paint(Cell::Bark, [1.1, 1.05, 1.0]),
        branches_from: 2,
        clouds: &clouds,
        leaves: paint(Cell::Small, [1.12, 1.16, 0.92]),
        flowers: None,
        twig: 0.72,
        thick: 3.0,
        hangs: 0.05,
    };
    crown.grow(plant, detail, rng);
}

/// Low, with large leaves that hang. Its fruit grows out of the trunk.
pub(super) fn cocoa(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = trunk([
        [-0.1, 0.0, 0.0, 0.13],
        [0.4, 0.0, 0.0, 0.1],
        [1.0, 0.03, 0.02, 0.09],
        [1.5, 0.0, 0.0, 0.085],
        [2.3, -0.03, 0.02, 0.05],
    ]);
    let mut clouds = ring(5, 1.0, 2.15, Vec3::new(0.85, 0.6, 0.85), 0.14, rng);
    clouds.push((Vec3::new(0.0, 2.95, 0.0), Vec3::new(1.0, 0.55, 1.0)));
    let crown = Crown {
        trunk: &trunk,
        bark: paint(Cell::Bark, [0.8, 0.72, 0.66]),
        branches_from: 3,
        clouds: &clouds,
        leaves: paint(Cell::Long, [0.95, 1.0, 0.72]),
        flowers: None,
        twig: 0.95,
        thick: 2.4,
        hangs: 0.6,
    };
    crown.grow(plant, detail, rng);
    if matches!(detail, Detail::Best | Detail::Good) {
        // Green, then yellow, then dark red.
        let ripe = [[0.95, 0.7, 0.2], [0.72, 0.3, 0.16], [0.6, 0.72, 0.28]];
        let sides = if detail == Detail::Best { 12 } else { 8 };
        for number in 0..11u8 {
            let turn = Vec2::from_angle(f32::from(number) * 2.4);
            let up = 0.45 + 0.1 * f32::from(number);
            let at = Vec3::new(0.15 * turn.x, up, 0.15 * turn.y);
            let color = Vec3::from(ripe[usize::from(number % 3)]) * 1.15;
            let skin = Paint { cell: Cell::PaleBark, color };
            plant.ball(at, Vec3::new(0.055, 0.12, 0.055), sides, skin, [0.75, 1.0]);
        }
    }
}

/// Several thin stems, whose branches bend under red fruit.
pub(super) fn coffee(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = trunk([[-0.1, 0.0, 0.0, 0.05], [0.4, 0.0, 0.0, 0.04], [1.1, 0.04, 0.02, 0.03]]);
    let half = Vec3::new(0.62, 0.42, 0.62);
    let mut clouds = ring(4, 0.52, 0.72, half, 0.1, rng);
    clouds.extend(ring(3, 0.34, 1.35, half * 0.92, 0.1, rng));
    clouds.push((Vec3::new(0.0, 1.82, 0.0), Vec3::new(0.4, 0.36, 0.4)));
    // Its leaves hide all of them. They are the same ones at every distance, and so is its outline.
    let shown = [
        (Vec3::new(0.0, 0.75, 0.0), Vec3::new(1.0, 0.5, 1.0)),
        (Vec3::new(0.0, 1.5, 0.0), Vec3::new(0.72, 0.55, 0.72)),
    ];
    let crown = Crown {
        trunk: &trunk,
        bark: paint(Cell::PaleBark, [0.8, 0.74, 0.66]),
        branches_from: 0,
        clouds: &shown,
        leaves: paint(Cell::Long, [0.72, 0.92, 0.66]),
        flowers: None,
        twig: 0.52,
        thick: 5.6,
        hangs: 0.4,
    };
    let (share, larger) = OUTLINE;
    match detail {
        Detail::Far => crown.grow(plant, detail, rng),
        _ => crown.grow_with((share * 0.7, larger), plant, detail, rng),
    }
    // The fruit of a branch, as far as its first and its last one.
    let fruit = |branch: usize, number: f32, aside: f32, up: f32| {
        let (cloud, half) = clouds[branch % 7];
        let turn = Vec2::from_angle(branch as f32 * 2.4 + aside);
        let out = 0.78 + 0.07 * number;
        cloud + Vec3::new(turn.x * out, 0.45 - 0.5 * out + up, turn.y * out) * half
    };
    if detail == Detail::Some {
        // One picture stands for all fruit of a branch.
        let ripe = paint(Cell::Blossom, [0.55, 0.3, 0.26]);
        for branch in 0..15 {
            let ends = [-0.5, 5.5].map(|number| fruit(branch, number, 0.25, 0.08));
            let aside = (ends[1] - ends[0]).cross(Vec3::Y);
            plant.twig(ends.into(), aside, [Vec3::Y; 2], ripe, [0.8, 1.0], rng);
        }
    }
    if matches!(detail, Detail::Best | Detail::Good) {
        let ripe = [[0.85, 0.13, 0.09], [0.7, 0.08, 0.08], [0.9, 0.42, 0.12], [0.5, 0.6, 0.2]];
        let sides = if detail == Detail::Best { 6 } else { 4 };
        for number in 0..90usize {
            // They sit close together along a branch.
            let (aside, up) = (rng.f32() * 0.5, 0.16 * rng.f32());
            let at = fruit(number / 6, (number % 6) as f32, aside, up);
            let color = Vec3::from(ripe[[0, 1, 0, 2, 1, 3][number % 6]]) * 1.2;
            let skin = Paint { cell: Cell::PaleBark, color };
            plant.ball(at, Vec3::splat(0.04), sides, skin, [0.75, 1.0]);
        }
    }
}

/// Pink flowers down to the ground, beside a wall.
pub(super) fn bougainvillea(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = trunk([[-0.1, 0.0, 0.0, 0.06], [0.35, 0.0, 0.0, 0.045], [0.8, 0.04, 0.0, 0.03]]);
    let clouds = [
        (Vec3::new(-0.5, 0.75, 0.0), Vec3::new(0.6, 0.62, 0.42)),
        (Vec3::new(0.48, 0.85, 0.04), Vec3::new(0.62, 0.66, 0.42)),
        (Vec3::new(0.02, 1.3, -0.02), Vec3::new(0.66, 0.5, 0.42)),
    ];
    let crown = Crown {
        trunk: &trunk,
        bark: paint(Cell::Bark, [1.0, 0.95, 0.9]),
        branches_from: 1,
        clouds: &clouds,
        leaves: paint(Cell::Small, [1.0, 1.05, 0.9]),
        flowers: Some((paint(Cell::Pink, [1.1, 1.05, 1.1]), 0.8)),
        twig: 0.6,
        thick: 5.0,
        hangs: 0.25,
    };
    // It never turns to the camera, so no picture of it takes over from far.
    crown.grow_with(OUTLINE, plant, detail, rng);
}

/// Leaves down to the ground.
pub(super) fn bush(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    let trunk = trunk([[-0.1, 0.0, 0.0, 0.05], [0.3, 0.0, 0.0, 0.035]]);
    let clouds = [
        (Vec3::new(-0.36, 0.42, 0.08), Vec3::new(0.52, 0.46, 0.46)),
        (Vec3::new(0.34, 0.38, -0.05), Vec3::new(0.52, 0.42, 0.46)),
        (Vec3::new(0.02, 0.62, 0.0), Vec3::new(0.46, 0.4, 0.42)),
        (Vec3::new(0.1, 0.3, 0.42), Vec3::new(0.42, 0.34, 0.38)),
        (Vec3::new(-0.12, 0.32, -0.4), Vec3::new(0.44, 0.36, 0.38)),
    ];
    let crown = Crown {
        trunk: &trunk,
        bark: paint(Cell::Bark, [1.0, 0.95, 0.9]),
        branches_from: 0,
        // From far, the first ones hide the others.
        clouds: if detail == Detail::Far { &clouds[..4] } else { &clouds },
        leaves: paint(Cell::Small, [1.05, 1.1, 0.9]),
        flowers: None,
        twig: 0.55,
        thick: 5.4,
        hangs: 0.0,
    };
    crown.grow(plant, detail, rng);
}
