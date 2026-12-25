//! The two landmarks of the university as a few boxes, which stand in for them from far.

use bevy::prelude::*;

type Block = (Vec3, Vec3, Option<Color>);

const CREAM: Color = Color::srgb_u8(0xe6, 0xdd, 0xc4);
const RED: Color = Color::srgb_u8(0xa8, 0x36, 0x2c);
const SHEET: Color = Color::srgb_u8(0x9a, 0xa6, 0xac);

/// How far each box stays behind the faces of the model, in metres: faces on one plane flicker.
const BEHIND: f32 = 0.037;

/// A box between two corners. It goes down into the one below it.
fn block(low: [f32; 3], high: [f32; 3], color: Color) -> Block {
    let low = Vec3::from(low) + Vec3::new(BEHIND, -BEHIND, BEHIND);
    let high = Vec3::from(high) - Vec3::splat(BEHIND);
    ((low + high) / 2.0, high - low, Some(color))
}

/// The white floors on two depths, the sheets in three steps behind their red gable, and the red
/// tower. Both this and the model can show at once, so the boxes lie inside the parts of the model.
pub(super) fn faculty() -> Vec<Block> {
    let mut blocks = vec![
        block([-15.0, 0.0, -5.6], [-3.0, 11.0, 4.3], CREAM),
        block([-3.0, 0.0, -5.6], [15.0, 11.0, 2.6], CREAM),
        block([-7.0, 0.0, 0.8], [-3.0, 20.3, 5.0], RED),
    ];
    // The ends and the top of each step under the two slopes.
    for (left, right, low, high) in
        [(-15.4, 15.4, 11.0, 11.7), (-9.0, 11.5, 11.7, 12.9), (-2.3, 7.3, 12.9, 14.1)]
    {
        blocks.push(block([left, low, -6.0], [right, high, 4.5], SHEET));
        blocks.push(block([left, low, 4.5], [right, high, 4.9], RED));
    }
    blocks
}

/// The wall, the two posts under their beam, and the hut of the guard. The way through stays open.
pub(super) fn gate() -> Vec<Block> {
    vec![
        block([-12.2, 0.0, -0.2], [-5.8, 2.7, 0.1], CREAM),
        block([-6.1, 0.0, -0.7], [-4.1, 7.2, 0.6], CREAM),
        block([5.4, 0.0, -0.7], [7.4, 7.2, 0.6], CREAM),
        block([-6.7, 7.2, -0.9], [8.1, 9.3, 0.8], CREAM),
        block([-6.9, 9.3, -1.1], [8.2, 9.9, 1.0], RED),
        block([7.9, 0.0, -2.0], [12.0, 3.1, 1.9], CREAM),
        block([7.6, 3.1, -2.4], [12.4, 3.7, 2.4], RED),
    ]
}
