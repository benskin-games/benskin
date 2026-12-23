//! How a texture is made of levels, and how many bytes each one takes.
//!
//! A texture of 512 px has ten levels: 512, 256, and so on down to 1 px. Compressed formats
//! store texels in blocks, so a level never takes less than one block.

/// How a format packs texels into blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blocks {
    /// Texels across one block.
    pub width: u32,
    /// Texels down one block.
    pub height: u32,
    /// Bytes in one block.
    pub bytes: u32,
}

impl Blocks {
    /// BC7: blocks of 4 by 4 texels in 16 bytes.
    pub const BC7: Self = Self { width: 4, height: 4, bytes: 16 };
    /// ETC2 without transparency: blocks of 4 by 4 texels in 8 bytes.
    pub const ETC2_RGB8: Self = Self { width: 4, height: 4, bytes: 8 };
    /// ETC2 with transparency: blocks of 4 by 4 texels in 16 bytes.
    pub const ETC2_RGBA8: Self = Self { width: 4, height: 4, bytes: 16 };
    /// No compression: 4 bytes for each texel.
    pub const RGBA8: Self = Self { width: 1, height: 1, bytes: 4 };

    /// Bytes in one row of blocks of a square level of `edge` texels.
    #[must_use]
    pub fn row_bytes(self, edge: u32) -> usize {
        edge.max(1).div_ceil(self.width) as usize * self.bytes as usize
    }

    /// Rows of blocks in a square level of `edge` texels.
    #[must_use]
    pub fn rows(self, edge: u32) -> u32 {
        edge.max(1).div_ceil(self.height)
    }

    /// Bytes of one square level of `edge` texels.
    #[must_use]
    pub fn level_bytes(self, edge: u32) -> usize {
        self.rows(edge) as usize * self.row_bytes(edge)
    }

    /// Bytes of a square texture of `edge` texels with every level down to 1 px.
    #[must_use]
    pub fn chain_bytes(self, edge: u32) -> usize {
        (0..level_count(edge)).map(|level| self.level_bytes(edge >> level)).sum()
    }
}

/// How many levels a square texture of `edge` texels has, down to 1 px.
#[must_use]
pub fn level_count(edge: u32) -> u32 {
    edge.max(1).ilog2() + 1
}

/// The sizes from `smallest` to `largest`, each twice the one before.
pub fn sizes(smallest: u32, largest: u32) -> impl Iterator<Item = u32> {
    core::iter::successors(Some(smallest.max(1)), |size| size.checked_mul(2))
        .take_while(move |&size| size <= largest)
}

/// Why a set of levels cannot make a texture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ChainError {
    /// The largest level is not a power of two.
    #[error("{edge} px is not a power of two")]
    NotAPowerOfTwo {
        /// The size that was given.
        edge: u32,
    },
    /// The number of levels is not what the size needs.
    #[error("expected {expected} levels, found {found}")]
    LevelCount {
        /// Levels needed.
        expected: u32,
        /// Levels given.
        found: usize,
    },
    /// The number of parts is not what the size needs.
    #[error("expected {expected} parts, found {found}")]
    PartCount {
        /// Parts needed.
        expected: usize,
        /// Parts given.
        found: usize,
    },
    /// A level does not have the bytes its size needs.
    #[error("the {edge} px level needs {expected} bytes, found {found}")]
    LevelBytes {
        /// The size of the level.
        edge: u32,
        /// Bytes needed.
        expected: usize,
        /// Bytes given.
        found: usize,
    },
}

/// Checks that `lengths`, the bytes of each level from the largest to 1 px, make a texture of
/// `edge` texels.
///
/// # Errors
///
/// Returns the first reason why they do not. A wrong length sent to the graphics chip stops the
/// game, so nothing is sent before this check passes.
pub fn check_chain(blocks: Blocks, edge: u32, lengths: &[usize]) -> Result<(), ChainError> {
    if !edge.is_power_of_two() {
        return Err(ChainError::NotAPowerOfTwo { edge });
    }
    let expected = level_count(edge);
    if lengths.len() != expected as usize {
        return Err(ChainError::LevelCount { expected, found: lengths.len() });
    }
    for (level, &found) in (0..expected).zip(lengths) {
        let edge = edge >> level;
        let expected = blocks.level_bytes(edge);
        if found != expected {
            return Err(ChainError::LevelBytes { edge, expected, found });
        }
    }
    Ok(())
}

/// Where one level is: in which part, and at which bytes of it.
pub type Place = (usize, core::ops::Range<usize>);

/// Finds each level of a texture of `edge` texels in its parts, the largest level first.
///
/// The parts are those of the files: one for each level over `smallest`, the largest first,
/// then one with every level from `smallest` down to 1 px. `lengths` gives the bytes of each.
///
/// # Errors
///
/// Returns the first reason why the parts do not make the texture.
pub fn place_levels(
    blocks: Blocks,
    edge: u32,
    smallest: u32,
    lengths: &[usize],
) -> Result<Vec<Place>, ChainError> {
    if !edge.is_power_of_two() {
        return Err(ChainError::NotAPowerOfTwo { edge });
    }
    let smallest = smallest.min(edge);
    let alone: Vec<u32> = sizes(smallest, edge).filter(|&size| size > smallest).collect();
    if lengths.len() != alone.len() + 1 {
        return Err(ChainError::PartCount { expected: alone.len() + 1, found: lengths.len() });
    }
    let mut places = Vec::with_capacity(level_count(edge) as usize);
    for (part, (&size, &found)) in alone.iter().rev().zip(lengths).enumerate() {
        let expected = blocks.level_bytes(size);
        if found != expected {
            return Err(ChainError::LevelBytes { edge: size, expected, found });
        }
        places.push((part, 0..expected));
    }
    let (expected, found) = (blocks.chain_bytes(smallest), lengths[alone.len()]);
    if found != expected {
        return Err(ChainError::LevelBytes { edge: smallest, expected, found });
    }
    let mut start = 0;
    for level in 0..level_count(smallest) {
        let end = start + blocks.level_bytes(smallest >> level);
        places.push((alone.len(), start..end));
        start = end;
    }
    Ok(places)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_of_2048_px_in_bc7_takes_4_mb() {
        assert_eq!(Blocks::BC7.level_bytes(2048), 4 * 1024 * 1024);
    }

    #[test]
    fn level_under_one_block_still_takes_one_block() {
        assert_eq!(Blocks::BC7.level_bytes(1), 16);
    }

    #[test]
    fn etc2_takes_half_of_bc7() {
        assert_eq!(Blocks::ETC2_RGB8.level_bytes(512) * 2, Blocks::BC7.level_bytes(512));
    }

    #[test]
    fn uncompressed_level_takes_four_bytes_a_texel() {
        assert_eq!(Blocks::RGBA8.level_bytes(64), 64 * 64 * 4);
    }

    #[test]
    fn chain_is_the_sum_of_its_levels() {
        let levels: usize =
            [64, 32, 16, 8, 4, 2, 1].map(|edge| Blocks::BC7.level_bytes(edge)).iter().sum();
        assert_eq!(Blocks::BC7.chain_bytes(64), levels);
    }

    #[test]
    fn rows_times_row_bytes_is_the_level() {
        assert_eq!(
            Blocks::BC7.rows(512) as usize * Blocks::BC7.row_bytes(512),
            Blocks::BC7.level_bytes(512)
        );
    }

    #[test]
    fn texture_of_512_px_has_ten_levels() {
        assert_eq!(level_count(512), 10);
    }

    #[test]
    fn sizes_double_from_smallest_to_largest() {
        assert_eq!(sizes(64, 512).collect::<Vec<_>>(), [64, 128, 256, 512]);
    }

    #[test]
    fn sizes_are_empty_when_largest_is_under_smallest() {
        assert_eq!(sizes(64, 32).count(), 0);
    }

    mod parts {
        use super::*;

        const SMALL: usize = 5488;

        #[test]
        fn smallest_size_is_one_part_with_seven_levels() {
            let places = place_levels(Blocks::BC7, 64, 64, &[SMALL]).unwrap();
            assert_eq!(places.len(), 7);
        }

        #[test]
        fn levels_of_the_smallest_size_follow_each_other_in_its_part() {
            let places = place_levels(Blocks::BC7, 64, 64, &[SMALL]).unwrap();
            assert_eq!(&places[..3], [(0, 0..4096), (0, 4096..5120), (0, 5120..5376)]);
        }

        #[test]
        fn each_bigger_level_is_a_part_of_its_own() {
            let places = place_levels(Blocks::BC7, 256, 64, &[65536, 16384, SMALL]).unwrap();
            assert_eq!(&places[..3], [(0, 0..65536), (1, 0..16384), (2, 0..4096)]);
        }

        #[test]
        fn missing_part_is_refused() {
            assert_eq!(
                place_levels(Blocks::BC7, 256, 64, &[65536, SMALL]),
                Err(ChainError::PartCount { expected: 3, found: 2 })
            );
        }

        #[test]
        fn part_of_the_wrong_length_is_refused() {
            assert_eq!(
                place_levels(Blocks::BC7, 256, 64, &[65536, 10, SMALL]),
                Err(ChainError::LevelBytes { edge: 128, expected: 16384, found: 10 })
            );
        }

        #[test]
        fn smallest_part_of_the_wrong_length_is_refused() {
            assert_eq!(
                place_levels(Blocks::BC7, 128, 64, &[16384, 100]),
                Err(ChainError::LevelBytes { edge: 64, expected: SMALL, found: 100 })
            );
        }

        #[test]
        fn size_that_is_not_a_power_of_two_is_refused() {
            assert_eq!(
                place_levels(Blocks::BC7, 100, 64, &[SMALL]),
                Err(ChainError::NotAPowerOfTwo { edge: 100 })
            );
        }
    }

    fn lengths(edge: u32) -> Vec<usize> {
        (0..level_count(edge)).map(|level| Blocks::BC7.level_bytes(edge >> level)).collect()
    }

    #[test]
    fn full_chain_passes_the_check() {
        assert_eq!(check_chain(Blocks::BC7, 256, &lengths(256)), Ok(()));
    }

    #[test]
    fn chain_with_a_missing_level_fails_the_check() {
        let mut short = lengths(256);
        short.pop();
        assert_eq!(
            check_chain(Blocks::BC7, 256, &short),
            Err(ChainError::LevelCount { expected: 9, found: 8 })
        );
    }

    #[test]
    fn chain_with_a_short_level_fails_the_check() {
        let mut wrong = lengths(256);
        wrong[1] -= 16;
        assert_eq!(
            check_chain(Blocks::BC7, 256, &wrong),
            Err(ChainError::LevelBytes { edge: 128, expected: 16384, found: 16368 })
        );
    }

    #[test]
    fn size_that_is_not_a_power_of_two_fails_the_check() {
        assert_eq!(
            check_chain(Blocks::BC7, 300, &[]),
            Err(ChainError::NotAPowerOfTwo { edge: 300 })
        );
    }
}
