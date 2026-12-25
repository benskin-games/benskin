//! Paints the bark. Its left edge fits its right one, and a trunk lays it upside down on every second
//! piece, so its upper and lower edges fit too.

use bevy::prelude::*;

use super::sheet::{Canvas, Cell, MARGIN};

/// A number from 0 to 1 that a place always gives. `across` repeats after `around` steps.
fn grain(across: f32, up: f32, around: i32) -> f32 {
    let value = |x: i32, y: i32| {
        let mixed = (x.rem_euclid(around).wrapping_mul(374_761_393))
            .wrapping_add(y.wrapping_mul(668_265_263))
            .cast_unsigned();
        let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(1_274_126_177);
        ((mixed ^ (mixed >> 16)) & 0xffff) as f32 / 65_535.0
    };
    let (x, y) = (across * around as f32, up);
    let (left, low) = (x.floor(), y.floor());
    let ease = |part: f32| part * part * (3.0 - 2.0 * part);
    let (right_share, up_share) = (ease(x - left), ease(y - low));
    let (left, low) = (left as i32, low as i32);
    let row = |y: i32| value(left, y) + (value(left + 1, y) - value(left, y)) * right_share;
    row(low) + (row(low + 1) - row(low)) * up_share
}

pub(super) fn painted(cell: Cell, square: usize) -> Canvas {
    let color: fn(Vec2) -> Vec3 = match cell {
        Cell::PaleBark => pale,
        Cell::PalmBark => palm,
        Cell::Stem => stem,
        _ => rough,
    };
    let mut canvas = Canvas::new(cell, square, Vec3::ZERO);
    // The bark goes on in the margin around the part that a trunk shows.
    let shown = |at: Vec2| (at - MARGIN) / (1.0 - 2.0 * MARGIN);
    canvas.paint(Rect::new(0.0, 0.0, 1.0, 1.0), |at| Some(color(shown(at)).extend(1.0).to_array()));
    canvas
}

/// Long plates with deep grooves between them.
fn rough(at: Vec2) -> Vec3 {
    let bent = at.x + 0.05 * (grain(at.x, at.y * 5.0, 5) - 0.5);
    let wide = grain(bent, at.y * 2.6, 9);
    let fine = grain(bent, at.y * 9.0, 34);
    let groove = 1.0 - ((wide - 0.5).abs() * 7.0).min(1.0);
    let light = 0.78 + 0.34 * fine + 0.22 * (wide - 0.5) - 0.42 * groove;
    let moss = (grain(at.x, at.y * 3.0 + 9.0, 4) - 0.6).max(0.0);
    Vec3::new(0.46, 0.37, 0.28).lerp(Vec3::new(0.42, 0.46, 0.32), moss) * light
}

/// Cream wood with strips that have not fallen yet.
fn pale(at: Vec2) -> Vec3 {
    let strip = grain(at.x, at.y * 1.8, 8) * 0.7 + grain(at.x, at.y * 7.0, 21) * 0.3;
    let old = ((strip - 0.56) * 9.0).clamp(0.0, 1.0);
    let light = 0.94 + 0.12 * grain(at.x, at.y * 16.0, 40);
    Vec3::new(0.80, 0.74, 0.64).lerp(Vec3::new(0.55, 0.42, 0.32), old) * light
}

/// Rings, each a little darker below.
fn palm(at: Vec2) -> Vec3 {
    let ring = (at.y * 6.0 + 0.35 * (grain(at.x, 1.0, 6) - 0.5)).rem_euclid(1.0);
    let light = 0.72 + 0.28 * ring + 0.24 * (grain(at.x, at.y * 14.0, 30) - 0.5)
        - 0.3 * f32::from(u8::from(ring < 0.12));
    Vec3::new(0.56, 0.48, 0.38) * light
}

/// Long fibres on a green stem, with a joint at one end.
fn stem(at: Vec2) -> Vec3 {
    let light = 0.9 + 0.2 * grain(at.x, at.y * 1.5, 26);
    let joint = (1.0 - at.y / 0.05).clamp(0.0, 1.0);
    Vec3::new(0.46, 0.57, 0.27).lerp(Vec3::new(0.62, 0.58, 0.38), joint) * light
}
