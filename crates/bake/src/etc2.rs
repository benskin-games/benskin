//! An ETC2 encoder for textures without transparency. It writes the two kinds of block that
//! ETC2 shares with ETC1: each half of a block has one colour, and every texel adds one of
//! four amounts of light to it.
//!
//! A full encoder also uses the three kinds of block that ETC2 adds, which give smoother
//! slopes and sharper edges between two colours.

use crate::pixels::Pixels;

/// Bytes in one block of 4 by 4 texels.
pub const BLOCK_BYTES: usize = 8;

/// The amounts of light a texel can add or take, for each of the eight tables.
const TABLES: [[i32; 2]; 8] =
    [[2, 8], [5, 17], [9, 29], [13, 42], [18, 60], [24, 80], [33, 106], [47, 183]];

/// Returns the blocks of `pixels`, row by row. Opacity is dropped. A side that is not a
/// multiple of 4 is filled with the texels of its edge.
#[must_use]
pub fn encode(pixels: &Pixels) -> Vec<u8> {
    let _ = pixels;
    Vec::new()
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
    fn flat_colour_comes_back_within_the_steps_of_five_bits() {
        let original = flat(4, [201, 96, 31, 255]);
        let error = sample::worst_difference(&original, &decode(&encode(&original), 4));
        assert!(error <= 4, "off by {error}");
    }

    #[test]
    fn smooth_slope_comes_back_close() {
        let original = sample::slope(64);
        let quality = sample::psnr(&original, &decode(&encode(&original), 64));
        assert!(quality > 34.0, "{quality} dB");
    }

    #[test]
    fn painted_texture_comes_back_close() {
        let original = sample::texture(2, 256);
        let quality = sample::psnr(&original, &decode(&encode(&original), 256));
        assert!(quality > 30.0, "{quality} dB");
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
    fn same_texture_gives_the_same_blocks() {
        let original = sample::texture(5, 64);
        assert_eq!(encode(&original), encode(&original));
    }
}
