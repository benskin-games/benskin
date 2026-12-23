//! How the files store their texels.

use super::levels::Blocks;

/// The formats the files come in. A graphics chip reads only some of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    /// BC7, which computers read. 8 bits a texel.
    Bc7,
    /// ETC2 without transparency, which phones read. 4 bits a texel.
    Etc2,
    /// ETC2 with transparency, which every phone that reads ETC2 reads too. 8 bits a texel.
    Etc2Opacity,
    /// No compression, which every chip reads. 32 bits a texel.
    Rgba8,
}

impl Encoding {
    /// The name of the folder that holds the files of this format. The two kinds of ETC2 share
    /// one: a texture has files of one kind only.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Bc7 => "bc7",
            Self::Etc2 | Self::Etc2Opacity => "etc2",
            Self::Rgba8 => "rgba8",
        }
    }

    /// How this format packs texels.
    #[must_use]
    pub fn blocks(self) -> Blocks {
        match self {
            Self::Bc7 => Blocks::BC7,
            Self::Etc2 => Blocks::ETC2_RGB8,
            Self::Etc2Opacity => Blocks::ETC2_RGBA8,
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

    /// The format of the files of a texture with transparency, on a chip that uses this format
    /// for the others. Only ETC2 changes: BC7 and no compression always keep transparency.
    #[must_use]
    pub fn with_transparency(self) -> Self {
        match self {
            Self::Etc2 => Self::Etc2Opacity,
            other => other,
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
    fn phone_uses_etc2_with_opacity_for_a_transparent_texture() {
        assert_eq!(Encoding::Etc2.with_transparency(), Encoding::Etc2Opacity);
    }

    #[test]
    fn computer_uses_bc7_for_a_transparent_texture_too() {
        assert_eq!(Encoding::Bc7.with_transparency(), Encoding::Bc7);
    }

    #[test]
    fn both_kinds_of_etc2_are_in_the_same_folder() {
        assert_eq!(Encoding::Etc2Opacity.name(), Encoding::Etc2.name());
    }

    #[test]
    fn etc2_with_opacity_takes_the_memory_of_bc7() {
        assert_eq!(
            Encoding::Etc2Opacity.blocks().chain_bytes(512),
            Encoding::Bc7.blocks().chain_bytes(512)
        );
    }

    #[test]
    fn etc2_takes_half_the_memory_of_bc7() {
        assert_eq!(
            Encoding::Etc2.blocks().chain_bytes(512) * 2,
            Encoding::Bc7.blocks().chain_bytes(512)
        );
    }
}
