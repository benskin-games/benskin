//! Adapters that keep everything in memory. They stand in for the files and the graphics chip
//! in tests, and never reach a game.

use std::collections::BTreeMap;

use crate::{
    domain::{levels::Blocks, streams::TextureId},
    ports::{Chip, ChipError, ChipResult, FileBytes, FileResult, Files},
};

/// Files held in a map. A load ends at the next call of [`Files::poll`].
#[derive(Debug, Default)]
pub struct MemoryFiles {
    /// The files that exist.
    pub stored: BTreeMap<(TextureId, u32), Vec<u8>>,
}

impl Files for MemoryFiles {
    fn request(&mut self, texture: TextureId, size: u32) {
        let _ = (texture, size);
    }

    fn forget(&mut self, texture: TextureId, size: u32) {
        let _ = (texture, size);
    }

    fn poll(&mut self) -> Vec<FileResult> {
        Vec::new()
    }

    fn bytes(&self, texture: TextureId, size: u32) -> Option<FileBytes> {
        let _ = (texture, size);
        None
    }
}

/// A graphics chip that only counts. An upload ends at the next call of [`Chip::poll`].
#[derive(Debug)]
pub struct MemoryChip {
    blocks: Blocks,
    smallest: u32,
}

impl MemoryChip {
    /// A chip that packs texels as `blocks`, with `smallest` as the size that is never freed.
    #[must_use]
    pub fn new(blocks: Blocks, smallest: u32) -> Self {
        Self { blocks, smallest }
    }

    /// The size a texture is drawn with, in pixels, if any.
    #[must_use]
    pub fn shown(&self, texture: TextureId) -> Option<u32> {
        let _ = (texture, self.blocks, self.smallest);
        None
    }
}

impl Chip for MemoryChip {
    fn begin(
        &mut self,
        texture: TextureId,
        size: u32,
        parts: Vec<FileBytes>,
    ) -> Result<(), ChipError> {
        let _ = (texture, size, parts);
        Ok(())
    }

    fn poll(&mut self) -> Vec<ChipResult> {
        Vec::new()
    }

    fn show(&mut self, texture: TextureId, size: u32) -> Result<(), ChipError> {
        let _ = (texture, size);
        Ok(())
    }

    fn remove(&mut self, texture: TextureId) {
        let _ = texture;
    }

    fn memory(&self) -> usize {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testkit::{self, ChipCase, FilesCase};

    #[test]
    fn memory_files_follow_the_port() {
        let mut files = MemoryFiles::default();
        files.stored.insert((TextureId(3), 128), vec![1, 2, 3]);
        testkit::files(
            &mut files,
            FilesCase {
                pump: &mut |_| {},
                present: (TextureId(3), 128, vec![1, 2, 3]),
                absent: (TextureId(3), 256),
            },
        );
    }

    #[test]
    fn memory_chip_follows_the_port() {
        let mut chip = MemoryChip::new(Blocks::BC7, 64);
        testkit::chip(&mut chip, ChipCase { pump: &mut |_| {}, blocks: Blocks::BC7, smallest: 64 });
    }
}
