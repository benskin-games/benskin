//! Paints the parts of the picture that are one whole leaf, and those that stand on the ground.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::{math::Rect, prelude::*};
use fastrand::Rng;

use super::{
    leaves::{DRY, FRESH, GREEN, Leaf, blade, green, paddle, spoon},
    sheet::Canvas,
};

/// Narrow leaves on both sides of a stem as long as the cell.
pub(super) fn palm(on: &mut Canvas, rng: &mut Rng) {
    const PAIRS: u8 = 58;
    for pair in 0..PAIRS {
        let along = f32::from(pair) / f32::from(PAIRS);
        let foot = Vec2::new(0.5, 0.12 + 1.78 * along);
        for side in [-1.0, 1.0] {
            let open = 1.12 - 0.62 * along + 0.12 * (rng.f32() - 0.5);
            let long =
                (0.47 * (0.55 + 0.45 * (PI * (along * 0.9 + 0.12)).sin())) / open.sin().max(0.4);
            let behind = 0.35 * rng.f32();
            let color = green(rng, behind) * 1.05;
            let leaf = Leaf {
                long: long.min((1.98 - foot.y) / open.cos().max(0.1)),
                half: 0.017,
                shape: blade,
                bend: -0.1 * side,
                color,
                veins: 0.0,
            };
            on.leaf(foot, FRAC_PI_2 + side * open, leaf);
        }
    }
    on.stem(Vec2::new(0.5, 0.0), Vec2::new(0.5, 1.94), 0.017, FRESH * 1.05);
}

/// A leaf that the wind tore between its veins.
pub(super) fn banana(on: &mut Canvas, rng: &mut Rng) {
    let long = 3.7;
    let (scale, tears) = (on.wide as f32, [(); 48].map(|()| rng.f32()));
    on.paint(Rect::new(0.0, 0.0, 1.0, 4.0), |at| {
        let along = (at.y - 0.2) / long;
        if !(0.0..1.0).contains(&along) {
            return None;
        }
        let aside = at.x - 0.5;
        let half = 0.46 * paddle(along).powf(0.8);
        // Its veins run outwards and a little up, and so do the tears.
        let vein = (at.y - aside.abs() * 0.55) * 12.0;
        let number = vein.rem_euclid(24.0) as usize % 24 + if aside > 0.0 { 24 } else { 0 };
        let depth = (tears[number] - 0.52).max(0.0) * 1.9;
        let gap = 0.16 * depth * (aside.abs() / half.max(0.01));
        let near = vein.rem_euclid(1.0).min(1.0 - vein.rem_euclid(1.0));
        let is_torn = aside.abs() > half * (1.0 - depth) && near < gap;
        let full = if is_torn { 0.0 } else { ((half - aside.abs()) * scale + 0.5).clamp(0.0, 1.0) };
        let fine = (vein * 4.0).rem_euclid(1.0);
        let light = 0.96 + 0.09 * (fine - 0.5) + 0.1 * aside.signum() + 0.12 * along;
        let edge = ((aside.abs() / half.max(0.01) - 0.88) * 6.0).clamp(0.0, 0.5)
            * tears[(number * 7) % 48];
        let color = GREEN.lerp(FRESH, 0.42).lerp(DRY, edge) * light;
        (full > 0.0).then(|| color.extend(full).to_array())
    });
    on.stem(Vec2::new(0.5, 0.0), Vec2::new(0.5, 3.85), 0.042, FRESH * 1.25);
}

/// Blades from one narrow foot, those in front shorter. They arch out to both sides, so a picture of them
/// needs no squeezing at its foot. With ears, they are thinner and drier.
pub(super) fn grass(on: &mut Canvas, rng: &mut Rng, has_ears: bool) {
    let layers = [1.0, 0.7, 0.4, 0.15, 0.0];
    for behind in layers {
        for number in 0..24u8 {
            let across = (f32::from(number) + rng.f32()) / 24.0;
            let aside = 0.5 - across;
            let foot = Vec2::new(0.5 - 0.24 * aside, -0.01);
            let turn = aside * 1.05 + 0.5 * (rng.f32() - 0.5);
            // The outer ones are shorter, so that the tuft is round.
            let long =
                (0.62 + 0.36 * behind) * (0.55 + 0.45 * rng.f32()) * (1.0 - 0.7 * aside.abs());
            let dry = if has_ears { 0.45 } else { 0.4 * rng.f32().powi(3) };
            let color = green(rng, 0.7 * behind).lerp(DRY, dry);
            let leaf = Leaf {
                long,
                half: if has_ears { 0.008 } else { 0.0105 },
                shape: blade,
                bend: aside * (0.35 + 0.7 * rng.f32()) + 0.3 * (rng.f32() - 0.5),
                color: color * 1.05,
                veins: 0.0,
            };
            let angle = FRAC_PI_2 + turn;
            on.leaf(foot, angle, leaf);
            if has_ears && behind > 0.3 && number % 3 == 0 {
                let way = Vec2::from_angle(angle);
                let tip = foot + way * long * 0.9 + way.perp() * leaf.bend * long * 0.81;
                for step in 0..9u8 {
                    let at = tip + way * 0.016 * f32::from(step);
                    on.spot(at, 0.013 - 0.0009 * f32::from(step), DRY * (0.95 + 0.25 * rng.f32()));
                }
            }
        }
    }
}

/// A low, dense tuft. It shows wider than it is high, so its blades are narrow here.
pub(super) fn lawn(on: &mut Canvas, rng: &mut Rng) {
    for behind in [1.0, 0.75, 0.5, 0.25, 0.0] {
        for number in 0..34u8 {
            let aside = 0.5 - (f32::from(number) + rng.f32()) / 34.0;
            let long = (0.62 + 0.34 * behind) * (0.5 + 0.5 * rng.f32()) * (1.0 - 0.9 * aside.abs());
            let dry = 0.45 * rng.f32().powi(3);
            let leaf = Leaf {
                long,
                half: 0.0105,
                shape: blade,
                bend: 0.4 * aside + 0.7 * (rng.f32() - 0.5),
                color: green(rng, 0.6 * behind).lerp(DRY, dry) * 1.05,
                veins: 0.0,
            };
            // They start at different heights, so that no straight edge shows on the ground.
            let foot = Vec2::new(0.5 - 0.85 * aside, 0.16 * rng.f32());
            on.leaf(foot, FRAC_PI_2 + 0.55 * aside + 0.75 * (rng.f32() - 0.5), leaf);
        }
    }
}

/// Broad leaves close to the ground.
pub(super) fn weed(on: &mut Canvas, rng: &mut Rng, has_flowers: bool) {
    for behind in [1.0, 0.5, 0.0] {
        for number in 0..9u8 {
            let turn = (f32::from(number) / 8.0 - 0.5) * 2.5 + 0.2 * (rng.f32() - 0.5);
            let long = (0.40 + 0.14 * behind) * (0.75 + 0.35 * rng.f32());
            let color = green(rng, 0.8 * behind) * 1.08;
            let leaf =
                Leaf { long, half: 0.075, shape: spoon, bend: -0.12 * turn, color, veins: 6.0 };
            on.leaf(Vec2::new(0.5, 0.02), FRAC_PI_2 + turn, leaf);
        }
    }
    if has_flowers {
        for number in 0..8u8 {
            let at = Vec2::new(0.14 + 0.1 * f32::from(number), 0.52 + 0.36 * rng.f32());
            on.stem(Vec2::new(0.5, 0.05), at, 0.008, GREEN);
            let is_white = number % 2 == 0;
            let color =
                if is_white { Vec3::new(0.92, 0.90, 0.84) } else { Vec3::new(0.93, 0.74, 0.18) };
            for petal in 0..5u8 {
                let out = Vec2::from_angle(f32::from(petal) * PI * 0.4) * 0.03;
                on.spot(at + out, 0.024, color);
            }
            on.spot(at, 0.018, Vec3::new(0.85, 0.55, 0.12));
        }
    }
}
