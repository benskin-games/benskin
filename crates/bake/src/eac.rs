//! The opacity half of ETC2, called EAC. A block has one opacity, and every texel adds one of
//! eight amounts to it. The block picks the amounts from sixteen tables, and a factor.

/// Bytes in one block of 4 by 4 texels.
pub const BLOCK_BYTES: usize = 8;

/// The amounts a texel can add, for each of the sixteen tables of the format.
const TABLES: [[i32; 8]; 16] = [
    [-3, -6, -9, -15, 2, 5, 8, 14],
    [-3, -7, -10, -13, 2, 6, 9, 12],
    [-2, -5, -8, -13, 1, 4, 7, 12],
    [-2, -4, -6, -13, 1, 3, 5, 12],
    [-3, -6, -8, -12, 2, 5, 7, 11],
    [-3, -7, -9, -11, 2, 6, 8, 10],
    [-4, -7, -8, -11, 3, 6, 7, 10],
    [-3, -5, -8, -11, 2, 4, 7, 10],
    [-2, -6, -8, -10, 1, 5, 7, 9],
    [-2, -5, -8, -10, 1, 4, 7, 9],
    [-2, -4, -8, -10, 1, 3, 7, 9],
    [-2, -5, -7, -10, 1, 4, 6, 9],
    [-3, -4, -7, -10, 2, 3, 6, 9],
    [-1, -2, -3, -10, 0, 1, 2, 9],
    [-4, -6, -8, -9, 3, 5, 7, 8],
    [-3, -5, -7, -9, 2, 4, 6, 8],
];

/// The table that has an amount of 0, and the place of that amount: they store any one opacity
/// exactly.
const NO_CHANGE: (usize, u8) = (13, 4);

/// Stores the opacity of sixteen texels, row by row. A block that is all of one opacity, or that
/// has only fully clear and fully solid texels, comes back exactly.
#[must_use]
pub fn encode_block(texels: &[u8; 16]) -> [u8; BLOCK_BYTES] {
    let (least, most) =
        texels.iter().fold((255, 0), |(least, most), &texel| (texel.min(least), texel.max(most)));
    if least == most {
        return pack(least, 1, NO_CHANGE.0, &[NO_CHANGE.1; 16]);
    }
    let texels = texels.map(i32::from);
    let (least, most) = (i32::from(least), i32::from(most));

    let mut best = (i32::MAX, [0; BLOCK_BYTES]);
    for (table, amounts) in TABLES.iter().enumerate() {
        // The lowest amount is the fourth, and the highest is the last.
        let (lowest, highest) = (amounts[3], amounts[7]);
        // The factor that just covers the range, and those beside it: a smaller one can be
        // closer to the texels in the middle, and a larger one reaches both ends.
        let exact = (most - least) / (highest - lowest);
        for factor in (exact - 1).max(1)..=(exact + 2).min(15) {
            let middle = (least + most - factor * (lowest + highest)) / 2;
            for base in [middle - factor, middle, middle + factor] {
                let base = base.clamp(0, 255);
                let (error, choices) = choose(&texels, base, factor, amounts);
                if error < best.0 {
                    best = (error, pack(base as u8, factor as u8, table, &choices));
                }
            }
        }
        if best.0 == 0 {
            break;
        }
    }
    best.1
}

/// The nearest amount for each texel, and the sum of the squares of what is left.
fn choose(texels: &[i32; 16], base: i32, factor: i32, amounts: &[i32; 8]) -> (i32, [u8; 16]) {
    let values = amounts.map(|amount| (base + amount * factor).clamp(0, 255));
    let mut choices = [0; 16];
    let mut error = 0;
    for (texel, choice) in texels.iter().zip(&mut choices) {
        let mut nearest = i32::MAX;
        for (index, value) in values.iter().enumerate() {
            let distance = (value - texel).pow(2);
            if distance < nearest {
                nearest = distance;
                *choice = index as u8;
            }
        }
        error += nearest;
    }
    (error, choices)
}

/// Writes a block. The format lists its texels column by column, the first in the highest bits.
fn pack(base: u8, factor: u8, table: usize, choices: &[u8; 16]) -> [u8; BLOCK_BYTES] {
    let mut bits = u64::from(base) << 56 | u64::from(factor) << 52 | (table as u64) << 48;
    for (index, &choice) in choices.iter().enumerate() {
        bits |= u64::from(choice) << shift(index);
    }
    bits.to_be_bytes()
}

/// Where the three bits of a texel start, from its place row by row.
fn shift(index: usize) -> usize {
    45 - 3 * (index % 4 * 4 + index / 4)
}

/// Returns the opacity of the sixteen texels of one block, row by row.
#[must_use]
pub fn decode_block(block: &[u8; BLOCK_BYTES]) -> [u8; 16] {
    let bits = u64::from_be_bytes(*block);
    let base = i32::from(block[0]);
    let factor = i32::from(block[1] >> 4);
    let amounts = &TABLES[usize::from(block[1] & 15)];
    core::array::from_fn(|index| {
        let choice = (bits >> shift(index) & 7) as usize;
        (base + amounts[choice] * factor).clamp(0, 255) as u8
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worst(texels: &[u8; 16]) -> u8 {
        let back = decode_block(&encode_block(texels));
        texels.iter().zip(back).map(|(&texel, back)| texel.abs_diff(back)).max().unwrap()
    }

    #[test]
    fn every_single_opacity_comes_back_exactly() {
        assert!((0..=255).all(|opacity| worst(&[opacity; 16]) == 0));
    }

    #[test]
    fn every_shape_cut_out_of_a_solid_block_comes_back_exactly() {
        for shape in 0..=u16::MAX {
            let texels =
                core::array::from_fn(|index| if shape >> index & 1 == 1 { 255 } else { 0 });
            assert_eq!(worst(&texels), 0, "shape {shape:016b}");
        }
    }

    #[test]
    fn slope_over_the_whole_range_comes_back_close() {
        let error = worst(&core::array::from_fn(|index| (index * 17) as u8));
        assert!(error <= 14, "off by {error}");
    }

    /// Two opacities come back within three steps, whatever they are.
    #[test]
    fn any_two_opacities_in_one_block_both_come_back() {
        for (first, second) in (0..=255).step_by(5).flat_map(|a| (0..=255).map(move |b| (a, b))) {
            let error =
                worst(&core::array::from_fn(|index| if index < 7 { first } else { second }));
            assert!(error <= 3, "{first} and {second} are off by {error}");
        }
    }

    #[test]
    fn texels_are_stored_column_by_column() {
        let mut texels = [0; 16];
        texels[1] = 255;
        let block = encode_block(&texels);
        let bits = u64::from_be_bytes(block) & 0xffff_ffff_ffff;
        let choices: Vec<u64> = (0..16).map(|place| bits >> (45 - 3 * place) & 7).collect();
        let odd: Vec<usize> = (0..16).filter(|&place| choices[place] != choices[0]).collect();
        assert_eq!(odd, [4]);
    }
}
