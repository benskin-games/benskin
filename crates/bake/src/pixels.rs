//! Texels with 8 bits for each of red, green, blue and opacity, in sRGB.

use std::sync::LazyLock;

/// The amount of light of each sRGB number, from 0 to 65535.
static LIGHT: LazyLock<[u16; 256]> = LazyLock::new(|| {
    core::array::from_fn(|number| {
        let share = number as f64 / 255.0;
        let light =
            if share <= 0.04045 { share / 12.92 } else { ((share + 0.055) / 1.055).powf(2.4) };
        (light * 65535.0).round() as u16
    })
});

/// The sRGB number whose amount of light is nearest to `light`.
fn from_light(light: u16) -> u8 {
    let above = LIGHT.partition_point(|&known| known < light).min(255);
    let below = above.saturating_sub(1);
    if light.abs_diff(LIGHT[below]) <= light.abs_diff(LIGHT[above]) {
        below as u8
    } else {
        above as u8
    }
}

/// One image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pixels {
    /// Texels across.
    pub width: u32,
    /// Texels down.
    pub height: u32,
    /// Four bytes for each texel, row by row from the top.
    pub data: Vec<u8>,
}

impl Pixels {
    /// The texel at `x` and `y`. A position outside the image gives the nearest texel inside.
    #[must_use]
    pub fn texel(&self, x: u32, y: u32) -> [u8; 4] {
        let x = x.min(self.width.saturating_sub(1)) as usize;
        let y = y.min(self.height.saturating_sub(1)) as usize;
        let at = (y * self.width as usize + x) * 4;
        [self.data[at], self.data[at + 1], self.data[at + 2], self.data[at + 3]]
    }

    /// Whether any texel lets something behind it show.
    #[must_use]
    pub fn is_transparent(&self) -> bool {
        self.data.chunks_exact(4).any(|texel| texel[3] < 255)
    }

    /// The image at half the width and half the height. Each texel is the mean of four, taken
    /// on the amount of light and not on the sRGB number, so a pattern keeps its brightness.
    #[must_use]
    pub fn halve(&self) -> Self {
        let (width, height) = ((self.width / 2).max(1), (self.height / 2).max(1));
        let mut data = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            for x in 0..width {
                let four = [(0, 0), (1, 0), (0, 1), (1, 1)]
                    .map(|(right, down)| self.texel(x * 2 + right, y * 2 + down));
                for channel in 0..3 {
                    let light: u32 = four
                        .iter()
                        .map(|texel| u32::from(LIGHT[usize::from(texel[channel])]))
                        .sum();
                    data.push(from_light(((light + 2) / 4) as u16));
                }
                let opacity: u32 = four.iter().map(|texel| u32::from(texel[3])).sum();
                data.push(((opacity + 2) / 4) as u8);
            }
        }
        Self { width, height, data }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(edge: u32, texel: [u8; 4]) -> Pixels {
        Pixels { width: edge, height: edge, data: texel.repeat((edge * edge) as usize) }
    }

    fn checker(edge: u32, first: [u8; 4], second: [u8; 4]) -> Pixels {
        let data =
            (0..edge * edge)
                .flat_map(|index| {
                    if (index % edge + index / edge).is_multiple_of(2) { first } else { second }
                })
                .collect();
        Pixels { width: edge, height: edge, data }
    }

    #[test]
    fn light_table_is_the_same_on_this_computer_as_on_every_other() {
        let sum: u32 = LIGHT.iter().map(|&light| u32::from(light)).sum();
        assert_eq!((LIGHT[1], LIGHT[128], LIGHT[255], sum), (20, 14146, 65535, 5217863));
    }

    #[test]
    fn one_clear_texel_makes_an_image_transparent() {
        let mut image = flat(8, [1, 2, 3, 255]);
        image.data[39] = 254;
        assert!(image.is_transparent());
    }

    #[test]
    fn solid_image_is_not_transparent() {
        assert!(!flat(8, [1, 2, 3, 255]).is_transparent());
    }

    #[test]
    fn halving_halves_the_width() {
        assert_eq!(flat(8, [10, 20, 30, 255]).halve().width, 4);
    }

    #[test]
    fn halving_keeps_a_flat_colour() {
        assert_eq!(flat(8, [10, 200, 30, 255]).halve(), flat(4, [10, 200, 30, 255]));
    }

    #[test]
    fn halving_black_and_white_squares_gives_half_the_light() {
        let grey = checker(4, [0, 0, 0, 255], [255, 255, 255, 255]).halve();
        assert_eq!(grey.texel(0, 0), [188, 188, 188, 255]);
    }

    #[test]
    fn halving_takes_the_plain_mean_of_opacity() {
        let half = checker(2, [50, 50, 50, 0], [50, 50, 50, 255]).halve();
        assert_eq!(half.texel(0, 0)[3], 128);
    }

    #[test]
    fn halving_one_pixel_keeps_one_pixel() {
        assert_eq!(flat(1, [1, 2, 3, 4]).halve(), flat(1, [1, 2, 3, 4]));
    }

    #[test]
    fn texel_outside_gives_the_nearest_inside() {
        let image = checker(2, [1, 1, 1, 255], [9, 9, 9, 255]);
        assert_eq!(image.texel(5, 0), image.texel(1, 0));
    }

    #[test]
    fn texel_reads_row_by_row() {
        let image = checker(2, [1, 1, 1, 255], [9, 9, 9, 255]);
        assert_eq!(image.texel(0, 1), [9, 9, 9, 255]);
    }
}
