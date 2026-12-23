//! Test textures made from a number, and ways to compare two images.
//!
//! The textures look like painted wood: planks of one colour each, grain, and a few stains.
//! They stand in for real models until those have originals of 2048 px.

use crate::pixels::Pixels;

/// Returns the test texture number `index`, a square of `edge` texels. The same number always
/// gives the same texture, and two numbers give two different ones.
#[must_use]
pub fn texture(index: u32, edge: u32) -> Pixels {
    let _ = index;
    Pixels { width: edge, height: edge, data: vec![0; (edge * edge * 4) as usize] }
}

/// Returns a square of `edge` texels that goes smoothly from one colour to another.
#[must_use]
pub fn slope(edge: u32) -> Pixels {
    Pixels { width: edge, height: edge, data: vec![0; (edge * edge * 4) as usize] }
}

/// Returns how close two images of the same size are, in decibels. Higher is closer, and two
/// equal images give infinity.
#[must_use]
pub fn psnr(left: &Pixels, right: &Pixels) -> f64 {
    let _ = (left, right);
    0.0
}

/// Returns the largest difference between two images of the same size, in any channel.
#[must_use]
pub fn worst_difference(left: &Pixels, right: &Pixels) -> u8 {
    let _ = (left, right);
    255
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_number_gives_the_same_texture() {
        assert_eq!(texture(7, 64), texture(7, 64));
    }

    #[test]
    fn two_numbers_give_two_textures() {
        assert_ne!(texture(7, 64), texture(8, 64));
    }

    #[test]
    fn texture_is_opaque() {
        assert!(texture(7, 64).data.chunks_exact(4).all(|texel| texel[3] == 255));
    }

    #[test]
    fn texture_has_many_colours() {
        let image = texture(7, 256);
        let distinct: std::collections::HashSet<&[u8]> = image.data.chunks_exact(4).collect();
        assert!(distinct.len() > 500, "only {} colours", distinct.len());
    }

    #[test]
    fn texture_has_detail_that_half_the_size_loses() {
        let large = texture(7, 256);
        let small = large.halve();
        let lost = (0..128).any(|at| large.texel(at * 2, at * 2) != small.texel(at, at));
        assert!(lost);
    }

    #[test]
    fn slope_changes_from_left_to_right() {
        let image = slope(64);
        assert_ne!(image.texel(0, 0), image.texel(63, 0));
    }

    #[test]
    fn equal_images_are_endlessly_close() {
        assert!(psnr(&texture(1, 64), &texture(1, 64)).is_infinite());
    }

    #[test]
    fn images_one_step_apart_are_48_decibels_close() {
        let left = Pixels { width: 1, height: 1, data: vec![10, 10, 10, 10] };
        let right = Pixels { width: 1, height: 1, data: vec![11, 11, 11, 11] };
        assert!((psnr(&left, &right) - 48.13).abs() < 0.01);
    }

    #[test]
    fn worst_difference_is_the_largest_step() {
        let left = Pixels { width: 1, height: 1, data: vec![10, 10, 10, 10] };
        let right = Pixels { width: 1, height: 1, data: vec![11, 7, 10, 10] };
        assert_eq!(worst_difference(&left, &right), 3);
    }

    #[test]
    fn worst_difference_of_equal_images_is_zero() {
        assert_eq!(worst_difference(&slope(8), &slope(8)), 0);
    }
}
