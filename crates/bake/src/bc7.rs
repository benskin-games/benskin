//! A BC7 encoder that writes one kind of block: mode 6, with two colours of 7 bits a channel,
//! one shared low bit each, and sixteen steps between them for every texel.
//!
//! Mode 6 is the best single mode for smooth and for opaque textures. A full encoder tries all
//! eight modes and gives sharper edges between two very different colours.

use crate::pixels::Pixels;

/// Bytes in one block of 4 by 4 texels.
pub const BLOCK_BYTES: usize = 16;

/// Returns the blocks of `pixels`, row by row. A side that is not a multiple of 4 is filled
/// with the texels of its edge.
#[must_use]
pub fn encode(pixels: &Pixels) -> Vec<u8> {
    let (across, down) = (pixels.width.div_ceil(4), pixels.height.div_ceil(4));
    let mut blocks = Vec::with_capacity((across * down) as usize * BLOCK_BYTES);
    for top in 0..down {
        for left in 0..across {
            let texels: [[u8; 4]; 16] = core::array::from_fn(|index| {
                pixels.texel(left * 4 + index as u32 % 4, top * 4 + index as u32 / 4)
            });
            blocks.extend_from_slice(&encode_block(&texels));
        }
    }
    blocks
}

type Colour = [f32; 4];

/// Two colours as the block stores them, the step of each texel between them, and how far the
/// result is from the texels.
struct Fit {
    ends: [[u32; 4]; 2],
    steps: [usize; 16],
    error: u32,
}

fn encode_block(texels: &[[u8; 4]; 16]) -> [u8; BLOCK_BYTES] {
    let opaque = texels.iter().all(|texel| texel[3] == 255);
    let points = texels.map(|texel| texel.map(f32::from));
    let (low, high) = line_ends(&points);
    let mut best = fit(texels, [low, high], opaque);
    if let Some(ends) = refit(&points, &best.steps) {
        let again = fit(texels, ends, opaque);
        if again.error < best.error {
            best = again;
        }
    }
    pack(best)
}

/// The two ends of the line through the colours of a block: the direction in which they vary
/// most, cut where the first and the last colour fall on it.
fn line_ends(points: &[Colour; 16]) -> (Colour, Colour) {
    let mut mean = [0.0; 4];
    let (mut least, mut most) = ([255.0_f32; 4], [0.0_f32; 4]);
    for point in points {
        for channel in 0..4 {
            mean[channel] += point[channel] / 16.0;
            least[channel] = least[channel].min(point[channel]);
            most[channel] = most[channel].max(point[channel]);
        }
    }
    let mut spread = [[0.0_f32; 4]; 4];
    for point in points {
        for row in 0..4 {
            for column in 0..4 {
                spread[row][column] += (point[row] - mean[row]) * (point[column] - mean[column]);
            }
        }
    }
    let mut direction: Colour = core::array::from_fn(|channel| most[channel] - least[channel]);
    for _ in 0..4 {
        let turned: Colour = core::array::from_fn(|row| {
            (0..4).map(|column| spread[row][column] * direction[column]).sum()
        });
        let largest = turned.iter().fold(0.0_f32, |largest, part| largest.max(part.abs()));
        if largest <= 0.0 {
            break;
        }
        direction = turned.map(|part| part / largest);
    }
    let length: f32 = direction.iter().map(|part| part * part).sum();
    if length <= 0.0 {
        return (mean, mean);
    }
    let (mut first, mut last) = (f32::MAX, f32::MIN);
    for point in points {
        let along: f32 =
            (0..4).map(|channel| (point[channel] - mean[channel]) * direction[channel]).sum();
        first = first.min(along / length);
        last = last.max(along / length);
    }
    let end = |along: f32| -> Colour {
        core::array::from_fn(|channel| {
            (mean[channel] + direction[channel] * along).clamp(0.0, 255.0)
        })
    };
    (end(first), end(last))
}

/// Stores two colours as the block can, and gives each texel its nearest step between them.
fn fit(texels: &[[u8; 4]; 16], ends: [Colour; 2], opaque: bool) -> Fit {
    let ends = ends.map(|end| stored(end, opaque));
    let palette: [[u32; 4]; 16] = core::array::from_fn(|step| {
        core::array::from_fn(|channel| {
            ((64 - WEIGHTS[step]) * ends[0][channel] + WEIGHTS[step] * ends[1][channel] + 32) >> 6
        })
    });
    let mut steps = [0; 16];
    let mut error = 0;
    for (texel, step) in texels.iter().zip(&mut steps) {
        let mut nearest = u32::MAX;
        for (candidate, colour) in palette.iter().enumerate() {
            let distance: u32 = (0..4)
                .map(|channel| colour[channel].abs_diff(u32::from(texel[channel])).pow(2))
                .sum();
            if distance < nearest {
                nearest = distance;
                *step = candidate;
            }
        }
        error += nearest;
    }
    Fit { ends, steps, error }
}

/// The nearest colour that 7 bits a channel and one low bit for all four channels can store.
/// An opaque block sets the low bit, so that its opacity stays at 255.
fn stored(colour: Colour, opaque: bool) -> [u32; 4] {
    let with_low_bit = |low_bit: f32| -> ([u32; 4], f32) {
        let mut error = 0.0;
        let stored = colour.map(|part| {
            let high_bits = ((part - low_bit) / 2.0).round().clamp(0.0, 127.0);
            let value = high_bits * 2.0 + low_bit;
            error += (value - part) * (value - part);
            value as u32
        });
        (stored, error)
    };
    let (set, set_error) = with_low_bit(1.0);
    let (clear, clear_error) = with_low_bit(0.0);
    if opaque || set_error < clear_error { set } else { clear }
}

/// The two colours that fit the texels best once each texel has its step.
fn refit(points: &[Colour; 16], steps: &[usize; 16]) -> Option<[Colour; 2]> {
    let (mut near, mut both, mut far) = (0.0_f32, 0.0_f32, 0.0_f32);
    let (mut near_sum, mut far_sum) = ([0.0_f32; 4], [0.0_f32; 4]);
    for (point, &step) in points.iter().zip(steps) {
        let far_share = WEIGHTS[step] as f32 / 64.0;
        let near_share = 1.0 - far_share;
        near += near_share * near_share;
        both += near_share * far_share;
        far += far_share * far_share;
        for channel in 0..4 {
            near_sum[channel] += near_share * point[channel];
            far_sum[channel] += far_share * point[channel];
        }
    }
    let scale = near * far - both * both;
    if scale.abs() < 1e-3 {
        return None;
    }
    let solve = |first: f32, second: f32, sums: (&Colour, &Colour)| -> Colour {
        core::array::from_fn(|channel| {
            ((first * sums.0[channel] - second * sums.1[channel]) / scale).clamp(0.0, 255.0)
        })
    };
    Some([solve(far, both, (&near_sum, &far_sum)), solve(near, both, (&far_sum, &near_sum))])
}

fn pack(mut fit: Fit) -> [u8; BLOCK_BYTES] {
    // The first texel has 3 bits, so its step must be in the lower half.
    if fit.steps[0] >= 8 {
        fit.ends.swap(0, 1);
        fit.steps = fit.steps.map(|step| 15 - step);
    }
    let mut bits: u128 = 1 << 6;
    for channel in 0..4 {
        for end in 0..2 {
            bits |= u128::from(fit.ends[end][channel] >> 1) << (7 + 14 * channel + 7 * end);
        }
    }
    for end in 0..2 {
        bits |= u128::from(fit.ends[end][0] & 1) << (63 + end);
    }
    let mut at = 65;
    for (index, &step) in fit.steps.iter().enumerate() {
        bits |= (step as u128) << at;
        at += if index == 0 { 3 } else { 4 };
    }
    bits.to_le_bytes()
}

/// How far each step is between the two colours, out of 64.
const WEIGHTS: [u32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];

/// Returns the sixteen texels of one mode 6 block, row by row.
///
/// Returns `None` for a block of another mode, which [`encode`] never writes.
#[must_use]
pub fn decode_block(block: &[u8; BLOCK_BYTES]) -> Option<[[u8; 4]; 16]> {
    let bits = u128::from_le_bytes(*block);
    if bits & 0x7f != 0x40 {
        return None;
    }
    let field = |at: u32, width: u32| ((bits >> at) & ((1 << width) - 1)) as u32;
    let ends: [[u32; 4]; 2] = core::array::from_fn(|end| {
        core::array::from_fn(|channel| {
            field(7 + 14 * channel as u32 + 7 * end as u32, 7) << 1 | field(63 + end as u32, 1)
        })
    });
    let mut texels = [[0; 4]; 16];
    let mut at = 65;
    for (index, texel) in texels.iter_mut().enumerate() {
        let width = if index == 0 { 3 } else { 4 };
        let weight = WEIGHTS[field(at, width) as usize];
        at += width;
        for channel in 0..4 {
            let mixed = ((64 - weight) * ends[0][channel] + weight * ends[1][channel] + 32) >> 6;
            texel[channel] = mixed as u8;
        }
    }
    Some(texels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;

    fn decode(blocks: &[u8], edge: u32) -> Pixels {
        let across = edge.div_ceil(4);
        let mut data = vec![0; (edge * edge * 4) as usize];
        for (index, block) in blocks.chunks_exact(BLOCK_BYTES).enumerate() {
            let texels = decode_block(block.try_into().unwrap()).expect("a mode 6 block");
            let (left, top) = (index as u32 % across * 4, index as u32 / across * 4);
            for (texel, value) in texels.iter().enumerate() {
                let (x, y) = (left + texel as u32 % 4, top + texel as u32 / 4);
                if x < edge && y < edge {
                    let at = ((y * edge + x) * 4) as usize;
                    data[at..at + 4].copy_from_slice(value);
                }
            }
        }
        Pixels { width: edge, height: edge, data }
    }

    fn flat(edge: u32, texel: [u8; 4]) -> Pixels {
        Pixels { width: edge, height: edge, data: texel.repeat((edge * edge) as usize) }
    }

    #[test]
    fn image_of_64_px_takes_16_bytes_a_block() {
        assert_eq!(encode(&flat(64, [9, 9, 9, 255])).len(), 16 * 16 * 16);
    }

    #[test]
    fn image_of_2_px_takes_one_block() {
        assert_eq!(encode(&flat(2, [9, 9, 9, 255])).len(), 16);
    }

    #[test]
    fn flat_colour_comes_back_within_one_step() {
        let original = flat(4, [201, 96, 31, 255]);
        let error = sample::worst_difference(&original, &decode(&encode(&original), 4));
        assert!(error <= 1, "off by {error}");
    }

    /// The first texel of a block has one bit less than the others. A block is right
    /// whichever of its two colours that texel has.
    #[test]
    fn two_colours_come_back_whichever_the_first_texel_has() {
        for (first, rest) in
            [([250, 250, 250, 255], [10, 10, 10, 255]), ([10, 10, 10, 255], [250, 250, 250, 255])]
        {
            let mut original = flat(4, rest);
            original.data[..4].copy_from_slice(&first);
            let error = sample::worst_difference(&original, &decode(&encode(&original), 4));
            assert!(error <= 2, "first texel {first:?}: off by {error}");
        }
    }

    #[test]
    fn opaque_texture_stays_fully_opaque() {
        let original = sample::texture(1, 64);
        let back = decode(&encode(&original), 64);
        assert!(back.data.chunks_exact(4).all(|texel| texel[3] == 255));
    }

    #[test]
    fn smooth_slope_comes_back_close() {
        let original = sample::slope(64);
        let quality = sample::psnr(&original, &decode(&encode(&original), 64));
        // Measured at 40.97 dB. The floor is just under it, so that a worse encoder fails.
        assert!(quality > 40.9, "{quality} dB");
    }

    #[test]
    fn painted_texture_comes_back_close() {
        let original = sample::texture(2, 256);
        let quality = sample::psnr(&original, &decode(&encode(&original), 256));
        // Measured at 50.13 dB, and at 49.46 dB without the second fit of the two colours.
        assert!(quality > 50.0, "{quality} dB");
    }

    #[test]
    fn transparent_edge_keeps_its_opacity_close() {
        let mut original = sample::texture(4, 64);
        for (index, texel) in original.data.chunks_exact_mut(4).enumerate() {
            texel[3] = if index % 64 < 32 { 255 } else { 40 };
        }
        let quality = sample::psnr(&original, &decode(&encode(&original), 64));
        // Measured at 44.15 dB.
        assert!(quality > 44.0, "{quality} dB");
    }

    #[test]
    fn same_texture_gives_the_same_blocks() {
        let original = sample::texture(5, 64);
        assert_eq!(encode(&original), encode(&original));
    }

    #[test]
    fn every_block_is_mode_6() {
        let blocks = encode(&sample::texture(6, 64));
        assert!(blocks.chunks_exact(BLOCK_BYTES).all(|block| block[0] & 0x7f == 0x40));
    }
}
