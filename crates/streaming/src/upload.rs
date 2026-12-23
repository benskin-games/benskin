//! How a texture is sent to the graphics chip in pieces, a few in each frame.

use core::ops::Range;

use crate::levels::Blocks;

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

/// Walks through a square texture, from its smallest level to its largest.
#[derive(Clone, Debug)]
pub struct Cursor {
    blocks: Blocks,
    edge: u32,
    level: u32,
    row: u32,
}

impl Cursor {
    /// Starts on a texture of `edge` texels with every level down to 1 px.
    #[must_use]
    pub fn new(blocks: Blocks, edge: u32) -> Self {
        Self { blocks, edge, level: 0, row: 0 }
    }

    /// Returns the next piece, of at most `budget` bytes, or `None` when the texture is sent.
    ///
    /// A piece has at least one row of blocks, so one row may pass a budget smaller than a row.
    pub fn next_piece(&mut self, budget: usize) -> Option<Piece> {
        let _ = (budget, self.blocks, self.edge, self.level, self.row);
        None
    }

    /// Whether every piece was returned.
    #[must_use]
    pub fn is_done(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels::level_count;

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

    #[test]
    fn whole_texture_fits_in_one_piece_per_level_with_a_large_budget() {
        assert_eq!(pieces(64, usize::MAX).len(), 7);
    }
}
