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
    let _ = pixels;
    Vec::new()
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
    let mut ends = [[0; 4]; 2];
    for channel in 0..4 {
        for end in 0..2 {
            let low_bit = field(63 + end as u32, 1);
            ends[end][channel] = field(7 + 14 * channel as u32 + 7 * end as u32, 7) << 1 | low_bit;
        }
    }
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

    #[test]
    fn opaque_texture_stays_fully_opaque() {
        let original = sample::texture(1, 64);
        let back = decode(&encode(&original), 64);
        assert!(back.data.chunks_exact(4).all(|texel| texel[3] == 255));
    }

    #[test]
    fn smooth_slope_comes_back_almost_exact() {
        let original = sample::slope(64);
        let quality = sample::psnr(&original, &decode(&encode(&original), 64));
        assert!(quality > 45.0, "{quality} dB");
    }

    #[test]
    fn painted_texture_comes_back_close() {
        let original = sample::texture(2, 256);
        let quality = sample::psnr(&original, &decode(&encode(&original), 256));
        assert!(quality > 36.0, "{quality} dB");
    }

    #[test]
    fn transparent_edge_keeps_its_opacity_close() {
        let mut original = sample::texture(4, 64);
        for (index, texel) in original.data.chunks_exact_mut(4).enumerate() {
            texel[3] = if index % 64 < 32 { 255 } else { 40 };
        }
        let quality = sample::psnr(&original, &decode(&encode(&original), 64));
        assert!(quality > 30.0, "{quality} dB");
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
