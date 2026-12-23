//! Texels with 8 bits for each of red, green, blue and opacity, in sRGB.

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
        let _ = (x, y);
        [0; 4]
    }

    /// The image at half the width and half the height. Each texel is the mean of four, taken
    /// on the amount of light and not on the sRGB number, so a pattern keeps its brightness.
    #[must_use]
    pub fn halve(&self) -> Self {
        Self { width: self.width, height: self.height, data: Vec::new() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(edge: u32, texel: [u8; 4]) -> Pixels {
        Pixels { width: edge, height: edge, data: texel.repeat((edge * edge) as usize) }
    }

    fn checker(edge: u32, first: [u8; 4], second: [u8; 4]) -> Pixels {
        let data = (0..edge * edge)
            .flat_map(|index| if (index % edge + index / edge) % 2 == 0 { first } else { second })
            .collect();
        Pixels { width: edge, height: edge, data }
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
