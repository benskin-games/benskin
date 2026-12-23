//! An ETC2 encoder. For colour, it writes the two kinds of block that ETC2 shares with ETC1:
//! each half of a block has one colour, and every texel adds one of four amounts of light to
//! it. For a texture with transparency, a block of [`eac`](crate::eac) goes before each of them.
//!
//! A full encoder also uses the three kinds of block that ETC2 adds, which give smoother
//! slopes and sharper edges between two colours.

use crate::{eac, pixels::Pixels};

/// Bytes in one block of colour, for 4 by 4 texels.
pub const BLOCK_BYTES: usize = 8;

/// Bytes in one block with opacity: 8 for the opacity, then [`BLOCK_BYTES`] for the colour.
pub const OPACITY_BLOCK_BYTES: usize = eac::BLOCK_BYTES + BLOCK_BYTES;

/// The amounts of light a texel can add or take, for each of the eight tables.
const TABLES: [[i32; 2]; 8] =
    [[2, 8], [5, 17], [9, 29], [13, 42], [18, 60], [24, 80], [33, 106], [47, 183]];

/// Returns the blocks of `pixels`, row by row. Opacity is dropped. A side that is not a
/// multiple of 4 is filled with the texels of its edge.
#[must_use]
pub fn encode(pixels: &Pixels) -> Vec<u8> {
    blocks_of(pixels).flat_map(|texels| colour_block(&texels)).collect()
}

/// Returns the blocks of `pixels` with their opacity, row by row. The colour of each block is
/// the one [`encode`] gives.
#[must_use]
pub fn encode_with_opacity(pixels: &Pixels) -> Vec<u8> {
    blocks_of(pixels)
        .flat_map(|texels| {
            let mut block = [0; OPACITY_BLOCK_BYTES];
            let (opacity, colour) = block.split_at_mut(eac::BLOCK_BYTES);
            opacity.copy_from_slice(&eac::encode_block(&texels.map(|texel| texel[3])));
            colour.copy_from_slice(&colour_block(&texels));
            block
        })
        .collect()
}

/// The sixteen texels of each block, row by row.
fn blocks_of(pixels: &Pixels) -> impl Iterator<Item = [[u8; 4]; 16]> {
    let (across, down) = (pixels.width.div_ceil(4), pixels.height.div_ceil(4));
    (0..down).flat_map(move |top| {
        (0..across).map(move |left| {
            core::array::from_fn(|index| {
                pixels.texel(left * 4 + index as u32 % 4, top * 4 + index as u32 / 4)
            })
        })
    })
}

/// Stores the colour of sixteen texels, in the better of the two ways to cut a block in half.
fn colour_block(texels: &[[u8; 4]; 16]) -> [u8; BLOCK_BYTES] {
    let texels = texels.map(|[red, green, blue, _]| [red, green, blue].map(i32::from));
    let upright = split(&texels, false);
    let flipped = split(&texels, true);
    if flipped.error < upright.error { flipped.bytes } else { upright.bytes }
}

struct Split {
    bytes: [u8; BLOCK_BYTES],
    error: i32,
}

/// Which half a texel is in: left or right, or top or bottom when the block is flipped.
fn half_of(x: usize, y: usize, flipped: bool) -> usize {
    usize::from(if flipped { y >= 2 } else { x >= 2 })
}

/// Stores a block as two halves, each with its mean colour and its best table.
fn split(texels: &[[i32; 3]; 16], flipped: bool) -> Split {
    let mut sums = [[0; 3]; 2];
    for (index, texel) in texels.iter().enumerate() {
        let half = half_of(index % 4, index / 4, flipped);
        for channel in 0..3 {
            sums[half][channel] += texel[channel];
        }
    }
    let means = sums.map(|sum| sum.map(|channel| (channel + 4) / 8));
    let five = means.map(|mean| mean.map(|channel| (channel * 31 + 127) / 255));
    let differential =
        (0..3).all(|channel| (-4..=3).contains(&(five[1][channel] - five[0][channel])));

    let mut bytes = [0; BLOCK_BYTES];
    let mut bases = [[0; 3]; 2];
    for channel in 0..3 {
        if differential {
            let step = five[1][channel] - five[0][channel];
            bytes[channel] = (five[0][channel] << 3 | step & 7) as u8;
            bases[0][channel] = five[0][channel] << 3 | five[0][channel] >> 2;
            bases[1][channel] = five[1][channel] << 3 | five[1][channel] >> 2;
        } else {
            let four = [means[0][channel], means[1][channel]].map(|mean| (mean * 15 + 127) / 255);
            bytes[channel] = (four[0] << 4 | four[1]) as u8;
            bases[0][channel] = four[0] * 17;
            bases[1][channel] = four[1] * 17;
        }
    }

    let mut tables = [0; 2];
    let mut choices = [0_u32; 16];
    let mut error = 0;
    for half in 0..2 {
        let mut least = i32::MAX;
        for (table, amounts) in TABLES.iter().enumerate() {
            let mut table_error = 0;
            let mut table_choices = [0; 16];
            for (index, texel) in texels.iter().enumerate() {
                if half_of(index % 4, index / 4, flipped) != half {
                    continue;
                }
                let mut nearest = i32::MAX;
                for choice in 0..4 {
                    let amount = amounts[choice & 1];
                    let signed = if choice & 2 != 0 { -amount } else { amount };
                    let distance: i32 = (0..3)
                        .map(|channel| {
                            ((bases[half][channel] + signed).clamp(0, 255) - texel[channel]).pow(2)
                        })
                        .sum();
                    if distance < nearest {
                        nearest = distance;
                        table_choices[index] = choice as u32;
                    }
                }
                table_error += nearest;
            }
            if table_error < least {
                least = table_error;
                tables[half] = table;
                for (index, &choice) in table_choices.iter().enumerate() {
                    if half_of(index % 4, index / 4, flipped) == half {
                        choices[index] = choice;
                    }
                }
            }
        }
        error += least;
    }

    bytes[3] =
        (tables[0] << 5 | tables[1] << 2) as u8 | u8::from(differential) << 1 | u8::from(flipped);
    let (mut high, mut low) = (0_u32, 0_u32);
    for (index, &choice) in choices.iter().enumerate() {
        let bit = index % 4 * 4 + index / 4;
        high |= (choice >> 1) << bit;
        low |= (choice & 1) << bit;
    }
    bytes[4..6].copy_from_slice(&(high as u16).to_be_bytes());
    bytes[6..8].copy_from_slice(&(low as u16).to_be_bytes());
    Split { bytes, error }
}

/// Returns the sixteen texels of one block, row by row, with red, green and blue.
///
/// Returns `None` for a block of a kind that only ETC2 has, which [`encode`] never writes.
#[must_use]
pub fn decode_block(block: &[u8; BLOCK_BYTES]) -> Option<[[u8; 3]; 16]> {
    let differential = block[3] & 2 != 0;
    let flipped = block[3] & 1 != 0;
    let mut bases = [[0; 3]; 2];
    for channel in 0..3 {
        let byte = i32::from(block[channel]);
        if differential {
            let first = byte >> 3;
            let step = (byte & 7) - if byte & 4 != 0 { 8 } else { 0 };
            let second = first + step;
            if !(0..32).contains(&second) {
                return None;
            }
            bases[0][channel] = first << 3 | first >> 2;
            bases[1][channel] = second << 3 | second >> 2;
        } else {
            bases[0][channel] = (byte >> 4) * 17;
            bases[1][channel] = (byte & 15) * 17;
        }
    }
    let tables = [usize::from(block[3] >> 5), usize::from(block[3] >> 2 & 7)];
    let high = u32::from(block[4]) << 8 | u32::from(block[5]);
    let low = u32::from(block[6]) << 8 | u32::from(block[7]);
    let mut texels = [[0; 3]; 16];
    for x in 0..4 {
        for y in 0..4 {
            let bit = x * 4 + y;
            let half = usize::from(if flipped { y >= 2 } else { x >= 2 });
            let amount = TABLES[tables[half]][(low >> bit & 1) as usize];
            let signed = if high >> bit & 1 == 1 { -amount } else { amount };
            for channel in 0..3 {
                texels[y * 4 + x][channel] = (bases[half][channel] + signed).clamp(0, 255) as u8;
            }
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
        let mut data = vec![255; (edge * edge * 4) as usize];
        for (index, block) in blocks.chunks_exact(BLOCK_BYTES).enumerate() {
            let texels = decode_block(block.try_into().unwrap()).expect("a block that ETC1 has");
            let (left, top) = (index as u32 % across * 4, index as u32 / across * 4);
            for (texel, value) in texels.iter().enumerate() {
                let (x, y) = (left + texel as u32 % 4, top + texel as u32 / 4);
                if x < edge && y < edge {
                    let at = ((y * edge + x) * 4) as usize;
                    data[at..at + 3].copy_from_slice(value);
                }
            }
        }
        Pixels { width: edge, height: edge, data }
    }

    fn flat(edge: u32, texel: [u8; 4]) -> Pixels {
        Pixels { width: edge, height: edge, data: texel.repeat((edge * edge) as usize) }
    }

    #[test]
    fn image_of_64_px_takes_8_bytes_a_block() {
        assert_eq!(encode(&flat(64, [9, 9, 9, 255])).len(), 16 * 16 * 8);
    }

    #[test]
    fn image_of_1_px_takes_one_block() {
        assert_eq!(encode(&flat(1, [9, 9, 9, 255])).len(), 8);
    }

    #[test]
    fn flat_colour_comes_back_within_five_bits_and_the_smallest_change_of_light() {
        let original = flat(4, [201, 96, 31, 255]);
        let error = sample::worst_difference(&original, &decode(&encode(&original), 4));
        assert!(error <= 6, "off by {error}");
    }

    #[test]
    fn smooth_slope_comes_back_close() {
        let original = sample::slope(64);
        let quality = sample::psnr(&original, &decode(&encode(&original), 64));
        // Measured at 39.00 dB or more. The floor is just under it, so that a worse encoder fails.
        assert!(quality > 38.5, "{quality} dB");
    }

    #[test]
    fn painted_texture_comes_back_close() {
        let original = sample::texture(2, 256);
        let quality = sample::psnr(&original, &decode(&encode(&original), 256));
        // Measured at 39.00 dB or more.
        assert!(quality > 38.5, "{quality} dB");
    }

    #[test]
    fn two_far_colours_in_one_block_both_come_back() {
        let data = (0..16)
            .flat_map(|index| if index % 4 < 2 { [250, 20, 20, 255] } else { [20, 20, 250, 255] })
            .collect();
        let original = Pixels { width: 4, height: 4, data };
        let error = sample::worst_difference(&original, &decode(&encode(&original), 4));
        assert!(error <= 12, "off by {error}");
    }

    fn halves(first: [u8; 4], second: [u8; 4], top_and_bottom: bool) -> Pixels {
        let data = (0..16)
            .flat_map(|index| {
                let in_first = if top_and_bottom { index / 4 < 2 } else { index % 4 < 2 };
                if in_first { first } else { second }
            })
            .collect();
        Pixels { width: 4, height: 4, data }
    }

    /// The two colours are five steps of five bits apart: one more than a block can store as
    /// a difference, so each colour is stored alone.
    #[test]
    fn two_colours_just_too_far_for_a_difference_both_come_back() {
        let original = halves([82, 82, 82, 255], [123, 123, 123, 255], false);
        let error = sample::worst_difference(&original, &decode(&encode(&original), 4));
        assert!(error <= 10, "off by {error}");
    }

    #[test]
    fn top_and_bottom_halves_both_come_back() {
        let original = halves([40, 90, 200, 255], [200, 90, 40, 255], true);
        let error = sample::worst_difference(&original, &decode(&encode(&original), 4));
        assert!(error <= 12, "off by {error}");
    }

    #[test]
    fn every_block_is_one_that_etc1_has() {
        let blocks = encode(&sample::texture(6, 128));
        assert!(
            blocks
                .chunks_exact(BLOCK_BYTES)
                .all(|block| decode_block(block.try_into().unwrap()).is_some())
        );
    }

    #[test]
    fn colour_is_the_same_with_opacity_and_without() {
        let original = sample::cut_out(3, 64);
        let with_opacity: Vec<u8> = encode_with_opacity(&original)
            .chunks_exact(OPACITY_BLOCK_BYTES)
            .flat_map(|block| block[eac::BLOCK_BYTES..].to_vec())
            .collect();
        assert_eq!(with_opacity, encode(&original));
    }

    #[test]
    fn opacity_is_in_the_first_half_of_each_block() {
        let blocks = encode_with_opacity(&flat(4, [9, 9, 9, 77]));
        assert_eq!(eac::decode_block(blocks[..8].try_into().unwrap()), [77; 16]);
    }

    #[test]
    fn same_texture_gives_the_same_blocks_with_opacity() {
        let original = sample::cut_out(5, 64);
        assert_eq!(encode_with_opacity(&original), encode_with_opacity(&original));
    }

    #[test]
    fn same_texture_gives_the_same_blocks() {
        let original = sample::texture(5, 64);
        assert_eq!(encode(&original), encode(&original));
    }
}
