//! Test textures made from a number, and ways to compare two images.
//!
//! The textures look like painted wood: planks of one colour each, grain, and a few stains.
//! They stand in for real models until those have originals of 2048 px.

use crate::pixels::Pixels;

/// Returns the test texture number `index`, a square of `edge` texels. The same number always
/// gives the same texture, and two numbers give two different ones.
#[must_use]
pub fn texture(index: u32, edge: u32) -> Pixels {
    let planks = 4 + index % 5;
    let plank_width = (edge / planks).max(1);
    let gap = (edge / 128).max(1);
    let stains: Vec<[u32; 3]> = (0..6)
        .map(|stain| {
            let at = mix(index, 1000 + stain, 0);
            [at % edge, (at >> 12) % edge, edge / 24 + (at >> 24) % (edge / 12).max(1)]
        })
        .collect();
    let mut data = Vec::with_capacity((edge * edge * 4) as usize);
    for y in 0..edge {
        for x in 0..edge {
            let plank = (x / plank_width).min(planks - 1);
            let colour = mix(index, plank, 7);
            let base = [90 + colour % 120, 60 + (colour >> 8) % 100, 30 + (colour >> 16) % 80];
            let streak = mix(index, plank, 100 + x * 64 / edge) % 17;
            let knot = mix(index, x * 16 / edge, 300 + y * 16 / edge) % 13;
            let grain = mix(index, x, y) % 21;
            let stained = stains.iter().any(|&[left, top, radius]| {
                let (across, down) = (x.abs_diff(left), y.abs_diff(top));
                across * across + down * down < radius * radius
            });
            let in_gap = x % plank_width < gap;
            let light = streak + knot + grain;
            for channel in base {
                let value = channel + light;
                let value = if stained { value * 3 / 4 } else { value };
                data.push(if in_gap { (value / 4) as u8 } else { value.min(255) as u8 });
            }
            data.push(255);
        }
    }
    Pixels { width: edge, height: edge, data }
}

/// Returns the test texture number `index` with round holes that have soft edges, like a sign
/// with shapes cut out of it.
#[must_use]
pub fn cut_out(index: u32, edge: u32) -> Pixels {
    let mut image = texture(index, edge);
    let cell = (edge / 4).max(1);
    for y in 0..edge {
        for x in 0..edge {
            let (across, down) = ((x % cell).abs_diff(cell / 2), (y % cell).abs_diff(cell / 2));
            let (from_centre, radius) = (across * across + down * down, cell * cell / 9);
            // Clear inside the hole, solid outside it, and a slope between the two.
            let opacity = from_centre.saturating_sub(radius) * 1024 / radius.max(1);
            image.data[((y * edge + x) * 4 + 3) as usize] = opacity.min(255) as u8;
        }
    }
    image
}

/// A number that looks random, from three numbers. The same three always give the same one.
fn mix(first: u32, second: u32, third: u32) -> u32 {
    let mut state = u64::from(first) << 40 ^ u64::from(second) << 20 ^ u64::from(third);
    state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    state = (state ^ state >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    state = (state ^ state >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((state ^ state >> 31) >> 16) as u32
}

/// Returns a square of `edge` texels that goes smoothly from one colour to another.
#[must_use]
pub fn slope(edge: u32) -> Pixels {
    let last = edge.saturating_sub(1).max(1);
    let data = (0..edge * edge)
        .flat_map(|index| {
            [(index % edge * 255 / last) as u8, (index / edge * 255 / last) as u8, 128, 255]
        })
        .collect();
    Pixels { width: edge, height: edge, data }
}

/// Returns how close two images of the same size are, in decibels. Higher is closer, and two
/// equal images give infinity.
#[must_use]
pub fn psnr(left: &Pixels, right: &Pixels) -> f64 {
    let squares: u64 = left
        .data
        .iter()
        .zip(&right.data)
        .map(|(&left, &right)| u64::from(left.abs_diff(right)).pow(2))
        .sum();
    let mean = squares as f64 / left.data.len().max(1) as f64;
    10.0 * (255.0 * 255.0 / mean).log10()
}

/// Returns the largest difference between two images of the same size, in any channel.
#[must_use]
pub fn worst_difference(left: &Pixels, right: &Pixels) -> u8 {
    left.data.iter().zip(&right.data).map(|(&left, &right)| left.abs_diff(right)).max().unwrap_or(0)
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
    fn cut_out_has_clear_solid_and_half_clear_texels() {
        let image = cut_out(7, 256);
        let has = |wanted: fn(u8) -> bool| image.data.chunks_exact(4).any(|t| wanted(t[3]));
        assert!(has(|o| o == 0) && has(|o| o == 255) && has(|o| (1..255).contains(&o)));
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
