//! What the rules need from outside: files, and a graphics chip.
//!
//! A port names no file system, no asset server and no graphics library. An adapter does the
//! work behind it, and every adapter passes the same tests, in [`testkit`].

use std::sync::Arc;

use crate::domain::{levels::ChainError, streams::TextureId};

/// The bytes of one file, shared without a copy.
pub type FileBytes = Arc<Vec<u8>>;

/// Why a file is not loaded.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FileError {
    /// The file is missing or cannot be read.
    #[error("the file cannot be read: {0}")]
    Unreadable(String),
    /// The file is read, and it is not the size or the format that was asked for.
    #[error("the file is not what was asked for: {0}")]
    Mismatch(String),
}

/// The end of one load.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileResult {
    /// The texture.
    pub texture: TextureId,
    /// The size of the file, in pixels.
    pub size: u32,
    /// Whether the bytes are there.
    pub result: Result<(), FileError>,
}

/// Loads the file of each size of each texture, in the background.
pub trait Files {
    /// Starts to load a file. Asking again for a file that is loading or loaded does nothing.
    fn request(&mut self, texture: TextureId, size: u32);

    /// Drops a file, loaded or loading. A file that was dropped ends no load.
    fn forget(&mut self, texture: TextureId, size: u32);

    /// Returns the loads that ended since the last call, each one once.
    fn poll(&mut self) -> Vec<FileResult>;

    /// The bytes of a loaded file: its levels, the largest first.
    fn bytes(&self, texture: TextureId, size: u32) -> Option<FileBytes>;
}

/// Why the graphics chip does not have a texture.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ChipError {
    /// The bytes do not make a texture of that size.
    #[error(transparent)]
    Bytes(#[from] ChainError),
    /// No texture of that size is whole on the chip.
    #[error("no texture of {size} px is ready")]
    NotReady {
        /// The size that was asked for, in pixels.
        size: u32,
    },
    /// The chip refused the texture.
    #[error("the graphics chip refused the texture: {0}")]
    Refused(String),
}

/// The end of one upload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChipResult {
    /// The texture.
    pub texture: TextureId,
    /// The size of the texture, in pixels.
    pub size: u32,
    /// Whether the texture is whole on the chip.
    pub result: Result<(), ChipError>,
}

/// Holds textures on the graphics chip, and draws with them.
pub trait Chip {
    /// Starts to send a texture of `size` px, a few pieces in each frame. `parts` holds its
    /// bytes: one part for each level over the smallest size, the largest first, then one part
    /// with every level of the smallest size.
    ///
    /// # Errors
    ///
    /// Fails at once when the parts do not make a texture of that size.
    fn begin(
        &mut self,
        texture: TextureId,
        size: u32,
        parts: Vec<FileBytes>,
    ) -> Result<(), ChipError>;

    /// Returns the uploads that ended since the last call, each one once.
    fn poll(&mut self) -> Vec<ChipResult>;

    /// Draws with the texture of `size` px, and frees the one drawn before, unless that one
    /// is the smallest size. The smallest size can be shown again at any time.
    ///
    /// # Errors
    ///
    /// Fails when no texture of that size is whole on the chip. What is drawn does not change.
    fn show(&mut self, texture: TextureId, size: u32) -> Result<(), ChipError>;

    /// Frees everything of a texture, with what is on its way.
    fn remove(&mut self, texture: TextureId);

    /// The bytes of every texture held, with those on their way.
    fn memory(&self) -> usize;
}

/// The tests that every adapter of a port passes.
#[cfg(any(test, feature = "testkit"))]
pub mod testkit {
    use super::*;
    use crate::domain::levels::{Blocks, level_count};

    const TRIES: usize = 600;

    /// What [`files`] needs to know about the adapter under test.
    pub struct FilesCase<'a, F> {
        /// Lets the background work of the adapter advance by one step.
        pub pump: &'a mut dyn FnMut(&mut F),
        /// A file that exists: its texture, its size and its bytes.
        pub present: (TextureId, u32, Vec<u8>),
        /// A file that does not exist.
        pub absent: (TextureId, u32),
    }

    fn wait<F: Files>(files: &mut F, pump: &mut dyn FnMut(&mut F)) -> Vec<FileResult> {
        for _ in 0..TRIES {
            pump(files);
            let ended = files.poll();
            if !ended.is_empty() {
                return ended;
            }
        }
        Vec::new()
    }

    /// Checks an adapter of [`Files`].
    ///
    /// # Panics
    ///
    /// Panics on the first rule of the port that the adapter breaks.
    pub fn files<F: Files>(files: &mut F, case: FilesCase<'_, F>) {
        let FilesCase { pump, present: (texture, size, bytes), absent } = case;
        let loaded = FileResult { texture, size, result: Ok(()) };

        assert_eq!(files.bytes(texture, size), None, "a file has bytes before it is asked for");

        files.request(texture, size);
        assert_eq!(wait(files, pump), core::slice::from_ref(&loaded), "a file that exists loads");
        assert_eq!(
            files.bytes(texture, size).as_deref(),
            Some(&bytes),
            "a loaded file has its bytes"
        );

        files.request(texture, size);
        assert_eq!(wait(files, pump), [], "asking again for a loaded file ends no second load");

        files.forget(texture, size);
        assert_eq!(files.bytes(texture, size), None, "a forgotten file has no bytes");

        files.request(texture, size);
        assert_eq!(wait(files, pump), [loaded], "a forgotten file loads again");
        assert_eq!(
            files.bytes(texture, size).as_deref(),
            Some(&bytes),
            "a file loaded again has its bytes"
        );
        files.forget(texture, size);
        assert_eq!(files.bytes(texture, size), None, "a file forgotten a second time has no bytes");
        files.request(texture, size);
        wait(files, pump);

        files.request(absent.0, absent.1);
        let ended = wait(files, pump);
        assert!(
            matches!(ended.as_slice(), [FileResult { texture, size, result: Err(FileError::Unreadable(_)) }] if (*texture, *size) == absent),
            "a file that does not exist fails as unreadable, got {ended:?}"
        );
        assert_eq!(files.bytes(absent.0, absent.1), None, "a failed file has no bytes");

        files.forget(texture, size);
        files.request(texture, size);
        files.forget(texture, size);
        assert_eq!(wait(files, pump), [], "a file forgotten while it loads ends no load");

        files.forget(absent.0, absent.1);
        files.forget(TextureId(u32::MAX), 64);
    }

    /// What [`chip`] needs to know about the adapter under test.
    pub struct ChipCase<'a, C> {
        /// Lets the background work of the adapter advance by one frame.
        pub pump: &'a mut dyn FnMut(&mut C),
        /// How the adapter packs texels.
        pub blocks: Blocks,
        /// The smallest size of the adapter, in pixels.
        pub smallest: u32,
    }

    /// The parts of a texture of `size` px, as [`Chip::begin`] wants them.
    #[must_use]
    pub fn parts(blocks: Blocks, smallest: u32, size: u32) -> Vec<FileBytes> {
        let mut parts: Vec<FileBytes> = (0..level_count(size))
            .map(|level| size >> level)
            .take_while(|&edge| edge > smallest)
            .map(|edge| Arc::new(vec![(edge % 251) as u8; blocks.level_bytes(edge)]))
            .collect();
        parts.push(Arc::new(vec![7; blocks.chain_bytes(smallest.min(size))]));
        parts
    }

    fn wait_chip<C: Chip>(chip: &mut C, pump: &mut dyn FnMut(&mut C)) -> Vec<ChipResult> {
        for _ in 0..TRIES {
            pump(chip);
            let ended = chip.poll();
            if !ended.is_empty() {
                return ended;
            }
        }
        Vec::new()
    }

    /// Checks an adapter of [`Chip`].
    ///
    /// # Panics
    ///
    /// Panics on the first rule of the port that the adapter breaks.
    pub fn chip<C: Chip>(chip: &mut C, case: ChipCase<'_, C>) {
        let ChipCase { pump, blocks, smallest } = case;
        let texture = TextureId(1);
        let big = smallest * 4;
        let whole = |size: u32| ChipResult { texture, size, result: Ok(()) };
        let small_bytes = blocks.chain_bytes(smallest);

        assert_eq!(chip.memory(), 0, "an empty chip holds no bytes");
        assert_eq!(
            chip.show(texture, smallest),
            Err(ChipError::NotReady { size: smallest }),
            "nothing is shown before it is sent"
        );

        assert_eq!(chip.begin(texture, smallest, parts(blocks, smallest, smallest)), Ok(()));
        assert_eq!(wait_chip(chip, pump), [whole(smallest)], "the smallest size arrives");
        assert_eq!(chip.show(texture, smallest), Ok(()), "a whole texture is shown");
        assert_eq!(chip.memory(), small_bytes, "the smallest size counts");

        assert_eq!(chip.begin(texture, big, parts(blocks, smallest, big)), Ok(()));
        assert_eq!(
            chip.show(texture, big),
            Err(ChipError::NotReady { size: big }),
            "a texture on its way is not shown"
        );
        assert_eq!(
            chip.memory(),
            small_bytes + blocks.chain_bytes(big),
            "a texture on its way counts"
        );
        assert_eq!(wait_chip(chip, pump), [whole(big)], "a bigger size arrives");
        assert_eq!(chip.show(texture, big), Ok(()), "the bigger size is shown");

        assert_eq!(chip.show(texture, smallest), Ok(()), "the smallest size is shown again");
        assert_eq!(chip.memory(), small_bytes, "the bigger size is freed once it is not shown");
        assert_eq!(
            chip.show(texture, big),
            Err(ChipError::NotReady { size: big }),
            "a freed size is not shown"
        );

        let mut short = parts(blocks, smallest, big);
        short.remove(1);
        assert!(
            matches!(chip.begin(texture, big, short), Err(ChipError::Bytes(_))),
            "parts that do not make the texture are refused at once"
        );
        assert_eq!(wait_chip(chip, pump), [], "a refused texture ends no upload");

        assert_eq!(chip.begin(texture, big, parts(blocks, smallest, big)), Ok(()));
        chip.remove(texture);
        assert_eq!(wait_chip(chip, pump), [], "a removed texture ends no upload");
        assert_eq!(chip.memory(), 0, "a removed texture holds no bytes");
        chip.remove(texture);
    }
}
