//! Adapters that keep everything in memory. They stand in for the files and the graphics chip
//! in tests, and never reach a game.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use crate::{
    domain::{
        levels::{Blocks, place_levels},
        streams::TextureId,
    },
    ports::{Chip, ChipError, ChipResult, FileBytes, FileError, FileResult, Files},
};

/// Files held in a map. A load ends at the next call of [`Files::poll`].
#[derive(Debug, Default)]
pub struct MemoryFiles {
    /// The files that exist.
    pub stored: BTreeMap<(TextureId, u32), Vec<u8>>,
    asked: BTreeSet<(TextureId, u32)>,
    loaded: BTreeMap<(TextureId, u32), FileBytes>,
}

impl Files for MemoryFiles {
    fn request(&mut self, texture: TextureId, size: u32) {
        if !self.loaded.contains_key(&(texture, size)) {
            self.asked.insert((texture, size));
        }
    }

    fn forget(&mut self, texture: TextureId, size: u32) {
        self.asked.remove(&(texture, size));
        self.loaded.remove(&(texture, size));
    }

    fn poll(&mut self) -> Vec<FileResult> {
        core::mem::take(&mut self.asked)
            .into_iter()
            .map(|(texture, size)| {
                let result = match self.stored.get(&(texture, size)) {
                    Some(bytes) => {
                        self.loaded.insert((texture, size), Arc::new(bytes.clone()));
                        Ok(())
                    }
                    None => Err(FileError::Unreadable("no such file in memory".into())),
                };
                FileResult { texture, size, result }
            })
            .collect()
    }

    fn bytes(&self, texture: TextureId, size: u32) -> Option<FileBytes> {
        self.loaded.get(&(texture, size)).cloned()
    }
}

/// A graphics chip that only counts. An upload ends at the next call of [`Chip::poll`].
#[derive(Debug)]
pub struct MemoryChip {
    blocks: Blocks,
    smallest: u32,
    textures: BTreeMap<TextureId, Held>,
}

/// What the chip holds of one texture.
#[derive(Debug, Default)]
struct Held {
    /// Whether the smallest size is whole on the chip.
    small: bool,
    shown: Option<u32>,
    /// The size on its way, and whether it is whole.
    coming: Option<(u32, bool)>,
}

impl MemoryChip {
    /// A chip that packs texels as `blocks`, with `smallest` as the size that is never freed.
    #[must_use]
    pub fn new(blocks: Blocks, smallest: u32) -> Self {
        Self { blocks, smallest, textures: BTreeMap::new() }
    }

    /// The size a texture is drawn with, in pixels, if any.
    #[must_use]
    pub fn shown(&self, texture: TextureId) -> Option<u32> {
        self.textures.get(&texture).and_then(|held| held.shown)
    }
}

impl Chip for MemoryChip {
    fn begin(
        &mut self,
        texture: TextureId,
        size: u32,
        parts: Vec<FileBytes>,
    ) -> Result<(), ChipError> {
        let lengths: Vec<usize> = parts.iter().map(|part| part.len()).collect();
        place_levels(self.blocks, size, self.smallest, &lengths)?;
        self.textures.entry(texture).or_default().coming = Some((size, false));
        Ok(())
    }

    fn poll(&mut self) -> Vec<ChipResult> {
        let mut ended = Vec::new();
        for (&texture, held) in &mut self.textures {
            if let Some((size, whole @ false)) = &mut held.coming {
                *whole = true;
                ended.push(ChipResult { texture, size: *size, result: Ok(()) });
            }
        }
        ended
    }

    fn show(&mut self, texture: TextureId, size: u32) -> Result<(), ChipError> {
        let held = self.textures.get_mut(&texture).ok_or(ChipError::NotReady { size })?;
        if held.coming == Some((size, true)) {
            held.coming = None;
            held.small |= size == self.smallest;
        } else if !(held.small && size == self.smallest) {
            return Err(ChipError::NotReady { size });
        }
        held.shown = Some(size);
        Ok(())
    }

    fn remove(&mut self, texture: TextureId) {
        self.textures.remove(&texture);
    }

    fn memory(&self) -> usize {
        let over = |size: u32| if size > self.smallest { self.blocks.chain_bytes(size) } else { 0 };
        self.textures
            .values()
            .map(|held| {
                let coming = held.coming.map_or(0, |(size, _)| size);
                let small = held.small || coming == self.smallest;
                usize::from(small) * self.blocks.chain_bytes(self.smallest)
                    + over(held.shown.unwrap_or(0))
                    + over(coming)
            })
            .sum()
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
