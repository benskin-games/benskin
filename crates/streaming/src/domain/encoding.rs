//! How the files store their texels.

use super::levels::Blocks;

/// The formats the files come in. A graphics chip reads only some of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    /// BC7, which computers read. 8 bits a texel.
    Bc7,
    /// ETC2 without transparency, which phones read. 4 bits a texel.
    Etc2,
    /// No compression, which every chip reads. 32 bits a texel.
    Rgba8,
}

impl Encoding {
    /// The name of the folder that holds the files of this format.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Bc7 => "bc7",
            Self::Etc2 => "etc2",
            Self::Rgba8 => "rgba8",
        }
    }

    /// How this format packs texels.
    #[must_use]
    pub fn blocks(self) -> Blocks {
        match self {
            Self::Bc7 => Blocks::BC7,
            Self::Etc2 => Blocks::ETC2_RGB8,
            Self::Rgba8 => Blocks::RGBA8,
        }
    }

    /// The format to use on a chip that reads BC, ETC2, both or neither. BC7 comes first
    /// because it keeps more detail, and no compression comes last because it takes the most
    /// memory.
    #[must_use]
    pub fn for_chip(reads_bc: bool, reads_etc2: bool) -> Self {
        match (reads_bc, reads_etc2) {
            (true, _) => Self::Bc7,
            (false, true) => Self::Etc2,
            (false, false) => Self::Rgba8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computer_uses_bc7() {
        assert_eq!(Encoding::for_chip(true, false), Encoding::Bc7);
    }

    #[test]
    fn phone_uses_etc2() {
        assert_eq!(Encoding::for_chip(false, true), Encoding::Etc2);
    }

    #[test]
    fn chip_that_reads_both_uses_bc7() {
        assert_eq!(Encoding::for_chip(true, true), Encoding::Bc7);
    }

    #[test]
    fn chip_that_reads_neither_uses_no_compression() {
        assert_eq!(Encoding::for_chip(false, false), Encoding::Rgba8);
    }

    #[test]
    fn etc2_takes_half_the_memory_of_bc7() {
        assert_eq!(
            Encoding::Etc2.blocks().chain_bytes(512) * 2,
            Encoding::Bc7.blocks().chain_bytes(512)
        );
    }
}
