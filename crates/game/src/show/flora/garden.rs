//! Bamboo, and what people grow beside their houses.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;
use fastrand::Rng;

use super::{
    Detail,
    palms::{Arch, leaf, paint, trunk_steps},
    plant::{Paint, Plant, Strip},
    sheet::Cell,
};

/// High canes that bend outwards, with leaves on their upper half.
pub(super) fn bamboo(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    const CANES: u8 = 24;
    const TWIGS: u8 = 20;
    let (canes, twigs, larger) = match detail {
        Detail::Best => (24u8, 20u8, 1.0f32),
        Detail::Good => (24, 11, 1.2),
        Detail::Some => (14, 6, 1.75),
        Detail::Far => (5, 3, 3.0),
    };
    let steps = trunk_steps(detail).min(8);
    let seed = rng.u64(..);
    // Those that stay from further away are the same ones, all around.
    for number in (0..CANES).filter(|it| it * 7 % CANES < canes) {
        let rng = &mut Rng::with_seed(seed ^ u64::from(number) << 20);
        let turn = Vec2::from_angle(f32::from(number) * 2.4);
        let share = ((f32::from(number) + 0.5) / f32::from(CANES)).sqrt();
        let foot = Vec3::new(turn.x, 0.0, turn.y) * 0.5 * share;
        let high = 4.9 - 1.3 * share * rng.f32();
        let leans = Vec3::new(turn.x, 0.0, turn.y) * (0.35 + 1.35 * share * rng.f32());
        let at = |along: f32| {
            foot + Vec3::Y * high * (along - 0.12 * share * along.powi(3)) + leans * along.powi(2)
        };
        let path: Vec<_> = (0..=steps)
            .map(|step| {
                let along = f32::from(step) / f32::from(steps);
                (
                    at(along) - Vec3::Y * if step == 0 { 0.1 } else { 0.0 },
                    0.04 * (1.0 - 0.75 * along),
                )
            })
            .collect();
        let old = Vec3::new(1.25, 1.05, 0.8).lerp(Vec3::new(0.9, 1.05, 0.8), rng.f32());
        plant.stem(
            &path,
            if detail == Detail::Best { 7 } else { 3 },
            Paint { cell: Cell::Stem, color: old },
        );
        for twig in (0..TWIGS).filter(|it| it * 7 % TWIGS < twigs) {
            let rng = &mut Rng::with_seed(seed ^ (u64::from(number) << 20) ^ (u64::from(twig) + 1));
            // The ones that show from further away are large up close too.
            let larger = if twig * 7 % TWIGS < 6 { larger.max(1.6) } else { larger };
            let along = 0.3 + 0.7 * (f32::from(twig) + rng.f32()) / f32::from(TWIGS);
            let turn = Vec2::from_angle(rng.f32() * TAU);
            let out = Vec3::new(turn.x, 0.15 - 0.5 * rng.f32(), turn.y).normalize();
            let long = 0.68 * larger * (0.8 + 0.4 * rng.f32());
            let from = at(along.min(1.0));
            let shade = 0.55 + 0.4 * along;
            let color = Vec3::new(1.14, 1.16, 0.86) * (0.88 + 0.24 * rng.f32());
            let normal = out * 0.6 + Vec3::Y * 0.8;
            let aside = out.cross(Vec3::Y + Vec3::new(turn.y, 0.0, turn.x) * 0.9);
            let paint = Paint { cell: Cell::Cane, color };
            plant.twig(
                (from, from + out * long),
                aside,
                [normal; 2],
                paint,
                [shade, shade * 1.15],
                rng,
            );
        }
    }
}

/// A small field.
pub(super) fn maize(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    const BLADES: u8 = 8;
    // Those that show from further away are the same ones.
    let (rows, every) = match detail {
        Detail::Best | Detail::Good => (4u8, 1),
        Detail::Some => (4, 2),
        Detail::Far => (2, 3),
    };
    let seed = rng.u64(..);
    let apart = 1.9 / f32::from(rows);
    for number in 0..rows * rows {
        let place =
            |step: u8, own: f32| (f32::from(step) + 0.5 + 0.25 * (own - 0.5)) * apart - 0.95;
        let foot = Vec3::new(place(number % rows, rng.f32()), 0.0, place(number / rows, rng.f32()));
        let high = 1.7 + 0.4 * rng.f32();
        let stalk = paint(Cell::Stem, 0.95, 1.05, 0.8);
        plant.stem(&[(foot - Vec3::Y * 0.05, 0.02), (foot + Vec3::Y * high, 0.009)], 3, stalk);
        let first = rng.f32() * TAU;
        for blade in (0..BLADES).step_by(every) {
            let rng = &mut Rng::with_seed(seed ^ u64::from(number) << 20 ^ u64::from(blade) << 8);
            rng.u64(..);
            let up = (f32::from(blade) + 0.7) / f32::from(BLADES);
            let arch = Arch { long: 0.85 - 0.25 * up, steep: 1.0, falls: 1.9 };
            // They leave the stalk on two sides, two and two.
            let turn = first + f32::from(blade.div_ceil(2)) * PI + 0.7 * (rng.f32() - 0.5);
            let color = Vec3::new(1.08, 1.12, 0.85) * (0.68 + 0.36 * up);
            let strip =
                Strip { paint: Paint { cell: Cell::Blade, color }, wide: 0.1, fold: Some(0.4) };
            let coarse = if detail == Detail::Best { Detail::Good } else { Detail::Some };
            leaf(plant, foot + Vec3::Y * high * up * 0.92, turn, arch, strip, coarse, rng);
        }
        if detail != Detail::Far {
            // The flower at its top.
            let top = foot + Vec3::Y * high;
            let ears = paint(Cell::Ears, 1.35, 1.15, 0.8);
            let aside = Vec3::new(first.cos(), 0.0, first.sin());
            plant.twig(
                (top - Vec3::Y * 0.05, top + Vec3::Y * 0.4),
                aside,
                [Vec3::Y; 2],
                ears,
                [1.0; 2],
                rng,
            );
        }
    }
}

/// Large leaves like hearts, each on its own stalk.
pub(super) fn cocoyam(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    const LEAVES: u8 = 32;
    let count = match detail {
        Detail::Best => LEAVES,
        Detail::Good => 28,
        Detail::Some => 24,
        Detail::Far => 10,
    };
    let seed = rng.u64(..);
    // Those that stay from further away are the same ones.
    for number in (0..LEAVES).filter(|it| it * 7 % LEAVES < count) {
        let rng = &mut Rng::with_seed(seed ^ u64::from(number) << 20);
        let share = ((f32::from(number) + 0.5) / f32::from(LEAVES)).sqrt();
        let turn = Vec2::from_angle(f32::from(number) * 2.4);
        let out = Vec3::new(turn.x, 0.0, turn.y);
        let foot = out * 0.5 * share;
        let end =
            out * (0.3 + 0.62 * share) + Vec3::Y * (1.0 - 0.45 * share * rng.f32() - 0.2 * share);
        if detail != Detail::Far {
            let stalk = paint(Cell::Stem, 0.9, 0.95, 0.85);
            plant.stem(&[(foot, 0.02), (end, 0.011)], 3, stalk);
        }
        let steep = FRAC_PI_2 * (0.35 + 0.35 * rng.f32());
        let ahead = out * steep.cos() - Vec3::Y * steep.sin();
        let size = (0.5 + 0.16 * rng.f32()) * if detail == Detail::Far { 1.5 } else { 1.0 };
        let color = Vec3::new(0.98, 1.08, 0.9) * (0.85 + 0.25 * rng.f32());
        let heart = Paint { cell: Cell::Heart, color };
        let place = (end - ahead * size * 0.35, end + ahead * size * 0.65);
        let normal = Vec3::Y + out * 0.5;
        plant.twig(place, out.cross(Vec3::Y), [normal; 2], heart, [0.75, 1.0], rng);
    }
}

/// Two rows of tea, cut flat at the height of a hand. The next plant of the field goes on with them.
pub(super) fn tea(plant: &mut Plant, detail: Detail, rng: &mut Rng) {
    /// The first twigs show at every distance but the furthest one, and they are larger.
    const OUTLINE: u8 = 10;
    let (sides, twigs) = match detail {
        Detail::Best => (12u8, 150u8),
        Detail::Good => (10, 80),
        Detail::Some => (6, OUTLINE),
        Detail::Far => (0, 0),
    };
    let seed = rng.u64(..);
    for row in [-1.05_f32, 1.05] {
        let inside = Paint { cell: Cell::Mass, color: Vec3::new(0.95, 1.12, 0.6) };
        // It goes below the ground, because a field lies on a slope.
        let middle = Vec3::new(0.0, 0.2, row);
        if detail == Detail::Far {
            plant.hedge(Vec3::new(0.0, -0.3, row), Vec3::new(2.35, 1.14, 0.72), inside, [0.4, 1.0]);
        } else {
            plant.ball(middle, Vec3::new(2.35, 0.62, 0.72), sides, inside, [0.4, 1.0]);
        }
        // Another row does not depend on how many twigs this one has.
        let rng = &mut Rng::with_seed(seed ^ u64::from(row > 0.0));
        for number in 0..twigs {
            let larger = if number < OUTLINE { 1.7 } else { 0.9 };
            let (along, across) = (rng.f32() * 2.0 - 1.0, rng.f32() * 2.0 - 1.0);
            // Young leaves stand up on the flat top. Those of the sides look outwards.
            let high = 0.86 - 0.42 * across.abs().powi(4);
            let tip = Vec3::new(along * 2.1, high, row + across * 0.68);
            let out = Vec3::new(along * 0.2, 1.0 - 0.5 * across.abs(), across * 0.9).normalize();
            let turn = Vec2::from_angle(rng.f32() * TAU);
            let grows = (out + Vec3::new(turn.x, 0.0, turn.y) * 0.8).normalize();
            let foot = tip - grows * 0.34 * larger;
            let aside = grows.cross(Vec3::new(turn.y, 0.4, turn.x)).normalize_or(Vec3::X);
            let color = Vec3::new(1.05, 1.22, 0.62) * (0.86 + 0.28 * rng.f32());
            let paint = Paint { cell: Cell::Small, color };
            plant.twig((foot, tip), aside, [out + Vec3::Y * 0.6; 2], paint, [0.6, 1.08], rng);
        }
    }
}
