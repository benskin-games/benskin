//! How a texture is sent to the graphics chip in pieces, a few in each frame.

use core::ops::Range;

use crate::domain::levels::{Blocks, level_count};

/// One piece of one level: some rows of blocks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    /// The level, where 0 is the largest.
    pub level: u32,
    /// The first row of blocks of the piece.
    pub first_row: u32,
    /// How many rows of blocks the piece has.
    pub rows: u32,
    /// Where the piece is in the bytes of its level.
    pub bytes: Range<usize>,
}

/// Where a piece goes in its level, in texels, as a graphics chip wants it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    /// The first row of texels.
    pub top: u32,
    /// Texels across: whole blocks, even for a level smaller than one block.
    pub width: u32,
    /// Texels down: whole blocks.
    pub height: u32,
    /// Bytes in one row of blocks.
    pub row_bytes: u32,
}

impl Piece {
    /// Where this piece goes, in a texture of `size` texels packed as `blocks`.
    #[must_use]
    pub fn region(&self, blocks: Blocks, size: u32) -> Region {
        let edge = (size >> self.level).max(1);
        Region {
            top: self.first_row * blocks.height,
            width: edge.div_ceil(blocks.width) * blocks.width,
            height: self.rows * blocks.height,
            row_bytes: u32::try_from(blocks.row_bytes(edge)).unwrap_or(u32::MAX),
        }
    }
}

/// Returns the pieces of one texture to send in this frame, and takes their bytes from
/// `left`, the bytes that the frame may still send. One row of blocks may pass `left`.
pub fn pieces_for_frame(cursor: &mut Cursor, left: &mut usize) -> Vec<Piece> {
    let mut pieces = Vec::new();
    while *left > 0 {
        let Some(piece) = cursor.next_piece(*left) else {
            break;
        };
        *left = left.saturating_sub(piece.bytes.len());
        pieces.push(piece);
    }
    pieces
}

/// Walks through a square texture, from its smallest level to its largest.
#[derive(Clone, Debug)]
pub struct Cursor {
    blocks: Blocks,
    edge: u32,
    levels_left: u32,
    row: u32,
}

impl Cursor {
    /// Starts on a texture of `edge` texels with every level down to 1 px.
    #[must_use]
    pub fn new(blocks: Blocks, edge: u32) -> Self {
        Self { blocks, edge, levels_left: level_count(edge), row: 0 }
    }

    /// Returns the next piece, of at most `budget` bytes, or `None` when the texture is sent.
    ///
    /// A piece has at least one row of blocks, so one row may pass a budget smaller than a row.
    pub fn next_piece(&mut self, budget: usize) -> Option<Piece> {
        let level = self.levels_left.checked_sub(1)?;
        let edge = self.edge >> level;
        let row_bytes = self.blocks.row_bytes(edge);
        let rows_left = self.blocks.rows(edge) - self.row;
        let rows = u32::try_from(budget / row_bytes).unwrap_or(u32::MAX).clamp(1, rows_left);
        let start = self.row as usize * row_bytes;
        let piece = Piece {
            level,
            first_row: self.row,
            rows,
            bytes: start..start + rows as usize * row_bytes,
        };
        self.row += rows;
        if rows == rows_left {
            self.levels_left = level;
            self.row = 0;
        }
        Some(piece)
    }

    /// Whether every piece was returned.
    #[must_use]
    pub fn is_done(&self) -> bool {
        self.levels_left == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::levels::level_count;

    fn pieces(edge: u32, budget: usize) -> Vec<Piece> {
        let mut cursor = Cursor::new(Blocks::BC7, edge);
        core::iter::from_fn(|| cursor.next_piece(budget)).collect()
    }

    #[test]
    fn pieces_cover_every_byte_of_every_level_once() {
        let mut covered = vec![0; level_count(256) as usize];
        for piece in pieces(256, 10_000) {
            assert_eq!(piece.bytes.start, covered[piece.level as usize], "level {}", piece.level);
            covered[piece.level as usize] = piece.bytes.end;
        }
        let expected: Vec<usize> =
            (0..level_count(256)).map(|level| Blocks::BC7.level_bytes(256 >> level)).collect();
        assert_eq!(covered, expected);
    }

    #[test]
    fn no_piece_passes_the_budget() {
        let largest = pieces(2048, 256 * 1024).iter().map(|piece| piece.bytes.len()).max();
        assert_eq!(largest, Some(256 * 1024));
    }

    #[test]
    fn budget_under_one_row_still_sends_one_row() {
        let first_large = pieces(2048, 100).into_iter().find(|piece| piece.level == 0);
        assert_eq!(first_large.map(|piece| piece.bytes.len()), Some(Blocks::BC7.row_bytes(2048)));
    }

    #[test]
    fn smallest_level_goes_first() {
        assert_eq!(pieces(256, 10_000).first().map(|piece| piece.level), Some(8));
    }

    #[test]
    fn largest_level_goes_last() {
        assert_eq!(pieces(256, 10_000).last().map(|piece| piece.level), Some(0));
    }

    #[test]
    fn rows_match_the_bytes() {
        for piece in pieces(512, 50_000) {
            let row_bytes = Blocks::BC7.row_bytes(512 >> piece.level);
            assert_eq!(piece.bytes.len(), piece.rows as usize * row_bytes);
            assert_eq!(piece.bytes.start, piece.first_row as usize * row_bytes);
        }
    }

    #[test]
    fn cursor_is_done_after_the_last_piece() {
        let mut cursor = Cursor::new(Blocks::BC7, 64);
        while cursor.next_piece(1000).is_some() {}
        assert!(cursor.is_done());
    }

    #[test]
    fn cursor_is_not_done_before_the_last_piece() {
        let mut cursor = Cursor::new(Blocks::BC7, 64);
        cursor.next_piece(1000);
        assert!(!cursor.is_done());
    }

    mod region {
        use super::*;

        fn piece(level: u32, first_row: u32, rows: u32) -> Piece {
            Piece { level, first_row, rows, bytes: 0..0 }
        }

        #[test]
        fn piece_starts_at_its_first_row_of_blocks_in_texels() {
            assert_eq!(piece(0, 10, 3).region(Blocks::BC7, 2048).top, 40);
        }

        #[test]
        fn piece_is_as_wide_as_its_level() {
            assert_eq!(piece(2, 0, 1).region(Blocks::BC7, 2048).width, 512);
        }

        #[test]
        fn piece_is_as_high_as_its_rows_of_blocks() {
            assert_eq!(piece(0, 10, 3).region(Blocks::BC7, 2048).height, 12);
        }

        #[test]
        fn level_smaller_than_a_block_is_one_whole_block() {
            let region = piece(7, 0, 1).region(Blocks::BC7, 256);
            assert_eq!((region.width, region.height), (4, 4));
        }

        #[test]
        fn row_of_blocks_has_the_bytes_of_its_level() {
            assert_eq!(piece(1, 0, 1).region(Blocks::BC7, 2048).row_bytes, 256 * 16);
        }

        #[test]
        fn uncompressed_piece_counts_in_texels() {
            let region = piece(1, 5, 2).region(Blocks::RGBA8, 64);
            assert_eq!(region, Region { top: 5, width: 32, height: 2, row_bytes: 128 });
        }
    }

    mod frame {
        use super::*;

        #[test]
        fn frame_sends_no_more_than_its_bytes_and_one_row() {
            let mut cursor = Cursor::new(Blocks::BC7, 2048);
            let row = Blocks::BC7.row_bytes(2048);
            for frame in 0..1000 {
                if cursor.is_done() {
                    return;
                }
                let mut left = 100_000;
                let sent: usize = pieces_for_frame(&mut cursor, &mut left)
                    .iter()
                    .map(|piece| piece.bytes.len())
                    .sum();
                assert!(sent > 0 && sent <= 100_000 + row, "{sent} bytes in frame {frame}");
            }
            panic!("the texture is not sent after 1000 frames");
        }

        #[test]
        fn frame_takes_its_bytes_from_what_is_left() {
            let mut cursor = Cursor::new(Blocks::BC7, 64);
            let mut left = 1_000_000;
            pieces_for_frame(&mut cursor, &mut left);
            assert_eq!(left, 1_000_000 - Blocks::BC7.chain_bytes(64));
        }

        #[test]
        fn frame_with_nothing_left_sends_nothing() {
            let mut cursor = Cursor::new(Blocks::BC7, 64);
            assert_eq!(pieces_for_frame(&mut cursor, &mut 0), []);
        }

        #[test]
        fn frames_together_send_every_byte_once() {
            let mut cursor = Cursor::new(Blocks::BC7, 512);
            let mut sent = 0;
            for _ in 0..1000 {
                let mut left = 30_000;
                sent += pieces_for_frame(&mut cursor, &mut left)
                    .iter()
                    .map(|piece| piece.bytes.len())
                    .sum::<usize>();
            }
            assert_eq!((sent, cursor.is_done()), (Blocks::BC7.chain_bytes(512), true));
        }

        #[test]
        fn second_texture_gets_what_the_first_left() {
            let mut first = Cursor::new(Blocks::BC7, 64);
            let mut second = Cursor::new(Blocks::BC7, 64);
            let mut left = Blocks::BC7.chain_bytes(64) + 16;
            pieces_for_frame(&mut first, &mut left);
            let sent: usize = pieces_for_frame(&mut second, &mut left)
                .iter()
                .map(|piece| piece.bytes.len())
                .sum();
            assert_eq!((first.is_done(), sent, left), (true, 16, 0));
        }
    }

    #[test]
    fn whole_texture_fits_in_one_piece_per_level_with_a_large_budget() {
        assert_eq!(pieces(64, usize::MAX).len(), 7);
    }
}
