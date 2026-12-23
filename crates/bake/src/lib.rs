//! Turns one square texture into every size the game streams.
//!
//! The 64 px file holds the sizes from 64 px down to 1 px, and the game always loads it. Each
//! bigger size is a file of its own, which the game loads when the object is close.
//!
//! The same input gives the same bytes on every computer: the work uses whole numbers, and the
//! few fractions use only operations that every processor rounds the same way.

pub mod bc7;
pub mod eac;
pub mod etc2;
pub mod ktx2;
pub mod pixels;
pub mod rules;
pub mod sample;
pub mod tree;

use pixels::Pixels;

/// The size that is always loaded, in pixels.
pub const SMALLEST: u32 = 64;

/// How the texels are stored for the graphics chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// BC7, for computers. 8 bits a texel.
    Bc7,
    /// ETC2 without transparency, for phones. 4 bits a texel.
    Etc2,
    /// ETC2 with transparency, for phones. 8 bits a texel. [`bake`] picks it over
    /// [`Format::Etc2`] for a texture that has some, and its files have the same names.
    Etc2Opacity,
    /// No compression, for a graphics chip that reads neither. 32 bits a texel.
    Rgba8,
}

impl Format {
    /// Every format that a person asks for.
    pub const ALL: [Self; 3] = [Self::Bc7, Self::Etc2, Self::Rgba8];

    /// The name of the format in a path and on the command line.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Bc7 => "bc7",
            Self::Etc2 | Self::Etc2Opacity => "etc2",
            Self::Rgba8 => "rgba8",
        }
    }

    /// The format with this name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|format| format.name() == name)
    }

    /// The format that keeps what `pixels` holds: [`Format::Etc2Opacity`] in the place of
    /// [`Format::Etc2`] when it has transparency. The other formats always keep it.
    #[must_use]
    pub fn keeping(self, pixels: &Pixels) -> Self {
        if self == Self::Etc2 && pixels.is_transparent() { Self::Etc2Opacity } else { self }
    }

    /// Stores every texel of `pixels` in this format.
    #[must_use]
    pub fn encode(self, pixels: &Pixels) -> Vec<u8> {
        match self {
            Self::Bc7 => bc7::encode(pixels),
            Self::Etc2 => etc2::encode(pixels),
            Self::Etc2Opacity => etc2::encode_with_opacity(pixels),
            Self::Rgba8 => pixels.data.clone(),
        }
    }
}

/// One file of one size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Baked {
    /// The size of the largest level in the file, in pixels.
    pub size: u32,
    /// The bytes of the KTX2 file.
    pub bytes: Vec<u8>,
}

/// Why a texture cannot be baked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum BakeError {
    /// The original is not a square with a side that is a power of two.
    #[error(
        "the original is {width} by {height} px: it must be a square with a power of two as its side"
    )]
    NotASquarePowerOfTwo {
        /// Its width in pixels.
        width: u32,
        /// Its height in pixels.
        height: u32,
    },
    /// The original is smaller than the size that is always loaded.
    #[error("the original is {edge} px: it must be at least {SMALLEST} px")]
    TooSmall {
        /// Its side in pixels.
        edge: u32,
    },
}

/// Returns one file for each size from [`SMALLEST`] to `largest`, smallest first.
///
/// `largest` is lowered to the size of the original when the original is smaller. Every file
/// is in the format that [`Format::keeping`] gives for the original.
///
/// # Errors
///
/// Fails when the original is not a square, when its side is not a power of two, or when it is
/// under [`SMALLEST`].
pub fn bake(original: &Pixels, largest: u32, format: Format) -> Result<Vec<Baked>, BakeError> {
    let (width, height) = (original.width, original.height);
    if width != height || !width.is_power_of_two() {
        return Err(BakeError::NotASquarePowerOfTwo { width, height });
    }
    if width < SMALLEST {
        return Err(BakeError::TooSmall { edge: width });
    }
    let largest = largest.clamp(SMALLEST, width);
    let format = format.keeping(original);

    let mut files = Vec::new();
    let mut always_loaded = Vec::new();
    let mut level = original.clone();
    loop {
        let edge = level.width;
        if edge <= SMALLEST {
            always_loaded.push(format.encode(&level));
        } else if edge <= largest {
            files.push(Baked {
                size: edge,
                bytes: ktx2::write(format, edge, &[format.encode(&level)]),
            });
        }
        if edge == 1 {
            break;
        }
        level = level.halve();
    }
    files.push(Baked { size: SMALLEST, bytes: ktx2::write(format, SMALLEST, &always_loaded) });
    files.reverse();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use bevy::{
        asset::RenderAssetUsages,
        image::{CompressedImageFormats, Image, ImageSampler, ImageType},
        render::render_resource::TextureFormat,
    };

    use super::*;

    fn load(bytes: &[u8]) -> Image {
        Image::from_buffer(
            bytes,
            ImageType::Extension("ktx2"),
            CompressedImageFormats::all(),
            true,
            ImageSampler::Default,
            RenderAssetUsages::MAIN_WORLD,
        )
        .unwrap()
    }

    fn sizes(files: &[Baked]) -> Vec<u32> {
        files.iter().map(|file| file.size).collect()
    }

    #[test]
    fn bake_gives_one_file_for_each_size() {
        let files = bake(&sample::texture(0, 512), 512, Format::Bc7).unwrap();
        assert_eq!(sizes(&files), [64, 128, 256, 512]);
    }

    #[test]
    fn smallest_file_holds_every_level_down_to_one_pixel() {
        let files = bake(&sample::texture(0, 256), 256, Format::Bc7).unwrap();
        assert_eq!(load(&files[0].bytes).texture_descriptor.mip_level_count, 7);
    }

    #[test]
    fn bigger_file_holds_one_level() {
        let files = bake(&sample::texture(0, 256), 256, Format::Bc7).unwrap();
        assert_eq!(load(&files[2].bytes).texture_descriptor.mip_level_count, 1);
    }

    #[test]
    fn bigger_file_has_the_size_of_its_name() {
        let files = bake(&sample::texture(0, 256), 256, Format::Etc2).unwrap();
        assert_eq!(load(&files[2].bytes).width(), 256);
    }

    fn formats(original: &Pixels) -> Vec<TextureFormat> {
        let files = bake(original, 256, Format::Etc2).unwrap();
        files.iter().map(|file| load(&file.bytes).texture_descriptor.format).collect()
    }

    #[test]
    fn opaque_texture_keeps_4_bits_a_texel_on_a_phone() {
        assert_eq!(formats(&sample::texture(0, 256)), [TextureFormat::Etc2Rgb8UnormSrgb; 3]);
    }

    #[test]
    fn transparent_texture_keeps_its_opacity_on_a_phone_in_every_size() {
        assert_eq!(formats(&sample::cut_out(0, 256)), [TextureFormat::Etc2Rgba8UnormSrgb; 3]);
    }

    /// The largest file of a transparent texture, read by Bevy and decoded, against the original.
    #[test]
    fn opacity_comes_back_from_the_phone_file_within_the_stated_error() {
        let original = sample::cut_out(4, 256);
        let file = bake(&original, 256, Format::Etc2).unwrap().remove(2);
        let blocks = load(&file.bytes).data.unwrap();
        let mut worst = 0;
        for (index, block) in blocks.chunks_exact(etc2::OPACITY_BLOCK_BYTES).enumerate() {
            let (left, top) = (index as u32 % 64 * 4, index as u32 / 64 * 4);
            let opacity = eac::decode_block(block[..eac::BLOCK_BYTES].try_into().unwrap());
            for (texel, found) in (0..).zip(opacity) {
                let wanted = original.texel(left + texel % 4, top + texel / 4)[3];
                worst = worst.max(wanted.abs_diff(found));
            }
        }
        assert!(worst <= 18, "off by {worst}");
    }

    #[test]
    fn largest_size_of_the_model_stops_the_files() {
        let files = bake(&sample::texture(0, 512), 128, Format::Rgba8).unwrap();
        assert_eq!(sizes(&files), [64, 128]);
    }

    #[test]
    fn original_under_the_largest_size_stops_the_files() {
        let files = bake(&sample::texture(0, 128), 2048, Format::Rgba8).unwrap();
        assert_eq!(sizes(&files), [64, 128]);
    }

    #[test]
    fn same_original_gives_the_same_bytes() {
        let original = sample::texture(3, 256);
        assert_eq!(bake(&original, 256, Format::Bc7), bake(&original, 256, Format::Bc7));
    }

    #[test]
    fn original_that_is_not_square_is_refused() {
        let wide = Pixels { width: 128, height: 64, data: vec![0; 128 * 64 * 4] };
        assert_eq!(
            bake(&wide, 512, Format::Bc7),
            Err(BakeError::NotASquarePowerOfTwo { width: 128, height: 64 })
        );
    }

    #[test]
    fn original_that_is_not_a_power_of_two_is_refused() {
        let odd = Pixels { width: 100, height: 100, data: vec![0; 100 * 100 * 4] };
        assert_eq!(
            bake(&odd, 512, Format::Bc7),
            Err(BakeError::NotASquarePowerOfTwo { width: 100, height: 100 })
        );
    }

    #[test]
    fn original_under_the_smallest_size_is_refused() {
        let tiny = Pixels { width: 32, height: 32, data: vec![0; 32 * 32 * 4] };
        assert_eq!(bake(&tiny, 512, Format::Bc7), Err(BakeError::TooSmall { edge: 32 }));
    }

    #[test]
    fn format_is_found_by_its_name() {
        assert_eq!(Format::from_name("etc2"), Some(Format::Etc2));
    }
}
