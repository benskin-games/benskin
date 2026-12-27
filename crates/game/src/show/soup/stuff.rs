//! What a triangle is made of, by its colour and by the shape of the part that it belongs to.

use bevy::prelude::*;

use crate::finish::Stuff;

/// A brown part narrower than this is a board or a post, in metres.
const BOARD: f32 = 0.6;
/// A grey part narrower than this is the frame of a window or a pole, not a sheet, in metres.
const SHEET: f32 = 0.2;
/// A grey thing smaller than this is a pot or a lamp, in metres.
const POT: f32 = 0.6;
/// A painted part at least this wide is a wall, in metres.
const WALL_WIDTH: f32 = 0.9;
/// The shortest and the middle side of a wall of blocks or of bricks, and its longest one, in metres:
/// a step, a post and the edge of a window show none.
const WALL: [f32; 3] = [0.12, 0.7, 1.3];
/// Of the pale colours, wood has more hue than this, and the plaster of a post has less.
const PALE: f32 = 0.2;
/// A face that looks up or down more than this is no wall: 1 is straight up.
const UPRIGHT: f32 = 0.35;

/// The part that a triangle belongs to.
#[derive(Debug, Clone, Copy)]
pub(super) struct Of {
    /// Its width and the size of its box, in metres.
    pub(super) across: f32,
    pub(super) size: Vec3,
    /// Whether it is a box, as a sign or a folded cloth is, and no leaf.
    pub(super) is_a_box: bool,
    /// Whether some of its large faces slope.
    pub(super) is_a_roof: bool,
}

/// Whether this is the blue grey of every pane in the files. A blue wall has much more blue.
fn is_pane(Srgba { red, green, blue, .. }: Srgba) -> bool {
    (0.45..0.8).contains(&blue)
        && (1.3..1.6).contains(&(blue / red))
        && (1.15..1.35).contains(&(green / red))
}

/// Whether this linear colour is a lighter or a darker shade of the paint: the files hold the shade in
/// the corners of a model as shades of its paints. Black is no shade of a colour.
pub(super) fn is_paint(color: [f32; 4], paint: LinearRgba) -> bool {
    const NEAR: f32 = 0.12;
    const BLACK: f32 = 0.04;
    let color = Vec3::from_slice(&color[..3]);
    let paint = paint.to_vec3();
    let hue = |it: Vec3| it / it.max_element().max(1e-6);
    (color.max_element() > BLACK) == (paint.max_element() > BLACK)
        && (hue(color) - hue(paint)).abs().max_element() < NEAR
}

/// What a triangle of this colour, which looks this way, is made of.
pub(super) fn stuff_of(color: [f32; 4], normal: Vec3, of: Of) -> Stuff {
    let color = Srgba::from(LinearRgba::from_f32_array(color));
    let Srgba { red, green, blue, .. } = color;
    let most = red.max(green).max(blue);
    let grey = 1.0 - red.min(green).min(blue) / most.max(1e-3);
    let is_wide = of.across > WALL_WIDTH;
    let is_upright = normal.y.abs() < UPRIGHT;
    let mut sides = of.size.to_array();
    sides.sort_by(f32::total_cmp);
    let is_a_wall = is_upright && sides.iter().zip(WALL).all(|(side, least)| *side > least);
    // Red earth, burnt or not. Dark wood has the same hue and less light.
    let is_earth = red > 0.5 && red > 1.55 * green && green > 1.2 * blue && green > 0.4 * red;
    if is_pane(color) {
        Stuff::Glass
    } else if grey < 0.16 && blue >= red && (0.45..0.95).contains(&most) {
        // The upright edge of a roof is a board or a gutter.
        let is_a_sheet = of.across > SHEET && sides[2] > POT && !(of.is_a_roof && is_upright);
        if is_a_sheet { Stuff::Sheet } else { Stuff::Plain }
    } else if grey < 0.28 && most < 0.78 && most > 0.3 {
        if is_a_wall && of.size.y > WALL[1] { Stuff::Blocks } else { Stuff::Concrete }
    } else if green > 1.15 * red && green > 1.15 * blue && !(is_wide || of.is_a_box) {
        Stuff::Leaves
    } else if is_earth && is_a_wall && !of.is_a_roof {
        Stuff::Bricks
    } else if is_earth && is_wide && (UPRIGHT..0.98).contains(&normal.y) {
        Stuff::Tiles
    } else if of.across < BOARD
        && red > green
        && green > 0.4 * red
        && green > blue
        && grey > PALE
        && red < 0.95
    {
        Stuff::Wood
    } else if is_wide || (grey < PALE && most > 0.6 && of.across > SHEET / 2.0) {
        Stuff::Wall
    } else {
        Stuff::Plain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stuff(rgb: [u8; 3], normal: Vec3, across: f32) -> Stuff {
        let [red, green, blue] = rgb;
        let color = Color::srgb_u8(red, green, blue).to_linear().to_f32_array();
        stuff_of(
            color,
            normal,
            Of {
                across,
                size: Vec3::new(across, 3.0, across),
                is_a_box: false,
                is_a_roof: normal.y > 0.4,
            },
        )
    }

    #[test]
    fn colour_and_width_tell_what_a_part_is_made_of() {
        let upright = |rgb, across| stuff(rgb, Vec3::Z, across);
        assert_eq!(upright([0xa9, 0xb4, 0xb8], 1.0), Stuff::Sheet);
        assert_eq!(upright([0x74, 0x93, 0xa5], 9.0), Stuff::Glass);
        assert_eq!(upright([0x68, 0x8d, 0xbc], 1.2), Stuff::Wall);
        assert_eq!(upright([0x8a, 0x62, 0x3c], 0.2), Stuff::Wood);
        assert_eq!(upright([0xe0, 0xb0, 0x30], 4.0), Stuff::Wall);
        assert_eq!(upright([0xc8, 0x36, 0x2b], 0.3), Stuff::Plain);
        assert_eq!(upright([0x8c, 0x86, 0x7a], 4.0), Stuff::Blocks);
        assert_eq!(upright([0x8c, 0x86, 0x7a], 0.3), Stuff::Concrete);
    }

    #[test]
    fn a_green_wall_has_no_leaves() {
        let green = |across| stuff([0x4a, 0x86, 0x32], Vec3::Z, across);
        assert_eq!(green(0.4), Stuff::Leaves);
        assert_eq!(green(4.0), Stuff::Wall);
    }

    #[test]
    fn red_earth_is_a_wall_of_bricks_or_a_roof_of_tiles() {
        let earth = |normal: Vec3| stuff([0xad, 0x56, 0x2d], normal.normalize(), 5.0);
        assert_eq!(earth(Vec3::X), Stuff::Bricks);
        assert_eq!(earth(Vec3::new(0.0, 1.0, 0.7)), Stuff::Tiles);
        assert_eq!(earth(Vec3::Y), Stuff::Wall);
    }
}
