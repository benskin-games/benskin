//! Round parts of a plant, such as the cap of a mushroom.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{Paint, Plant, bends};

impl Plant {
    /// Something as round as on a potter's wheel: `outline` goes from below to its top, each place with
    /// how far it is from the middle and how high, in lengths of `size`.
    pub(in super::super) fn round(
        &mut self,
        middle: Vec3,
        size: f32,
        outline: &[(f32, f32)],
        sides: u8,
        paint: Paint,
    ) {
        let last = outline.len() - 1;
        let mut before: Option<Vec<u32>> = None;
        for (step, &(wide, high)) in outline.iter().enumerate() {
            let (low, next) = (outline[step.saturating_sub(1)], outline[(step + 1).min(last)]);
            let slope = Vec2::new(next.1 - low.1, low.0 - next.0).normalize_or(Vec2::Y);
            // What looks down gets no light from the sky.
            let shade = if slope.y < 0.0 { 0.6 } else { 0.85 + 0.25 * slope.y };
            let along = step as f32 / last as f32;
            let row: Vec<u32> = (0..=sides)
                .map(|side| {
                    let around = f32::from(side) / f32::from(sides);
                    let turn = Vec2::from_angle(around * TAU);
                    let at = middle + Vec3::new(turn.x * wide, high, turn.y * wide) * size;
                    let normal = Vec3::new(turn.x * slope.x, slope.y, turn.y * slope.x);
                    let place = paint.cell.place((around * 2.0 - 1.0).abs(), 0.1 + 0.9 * along);
                    self.corner(at, normal, paint.color * shade, place, [bends(at.y), 0.0])
                })
                .collect();
            if let Some(before) = before {
                for (low, high) in before.windows(2).zip(row.windows(2)) {
                    self.order.extend([low[0], high[0], low[1]]);
                    // At the top, the other one has no area.
                    if step < last {
                        self.order.extend([low[1], high[0], high[1]]);
                    }
                }
            }
            before = Some(row);
        }
    }
}
