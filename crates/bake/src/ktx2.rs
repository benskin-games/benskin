//! Writes a KTX2 file, the container that Bevy reads.

use crate::Format;

/// Returns a KTX2 file of a square texture of `edge` texels. `levels` holds the bytes of each
/// level, the largest first.
#[must_use]
pub fn write(format: Format, edge: u32, levels: &[Vec<u8>]) -> Vec<u8> {
    let _ = (format, edge, levels);
    Vec::new()
}

#[cfg(test)]
mod tests {
    use bevy::{
        asset::RenderAssetUsages,
        image::{CompressedImageFormats, Image, ImageSampler, ImageType},
        render::render_resource::TextureFormat,
    };

    use super::*;

    fn load(bytes: &[u8], supported: CompressedImageFormats) -> Result<Image, String> {
        Image::from_buffer(
            bytes,
            ImageType::Extension("ktx2"),
            supported,
            true,
            ImageSampler::Default,
            RenderAssetUsages::MAIN_WORLD,
        )
        .map_err(|error| error.to_string())
    }

    fn two_levels() -> Vec<Vec<u8>> {
        vec![vec![7; 4 * 16], vec![9; 16]]
    }

    #[test]
    fn bevy_reads_the_size() {
        let image =
            load(&write(Format::Bc7, 8, &two_levels()), CompressedImageFormats::BC).unwrap();
        assert_eq!((image.width(), image.height()), (8, 8));
    }

    #[test]
    fn bevy_reads_bc7_as_srgb() {
        let image =
            load(&write(Format::Bc7, 8, &two_levels()), CompressedImageFormats::BC).unwrap();
        assert_eq!(image.texture_descriptor.format, TextureFormat::Bc7RgbaUnormSrgb);
    }

    #[test]
    fn bevy_reads_etc2_as_srgb() {
        let file = write(Format::Etc2, 8, &[vec![7; 4 * 8], vec![9; 8]]);
        let image = load(&file, CompressedImageFormats::ETC2).unwrap();
        assert_eq!(image.texture_descriptor.format, TextureFormat::Etc2Rgb8UnormSrgb);
    }

    #[test]
    fn bevy_reads_uncompressed_as_srgb() {
        let file = write(Format::Rgba8, 2, &[vec![7; 16], vec![9; 4]]);
        let image = load(&file, CompressedImageFormats::NONE).unwrap();
        assert_eq!(image.texture_descriptor.format, TextureFormat::Rgba8UnormSrgb);
    }

    #[test]
    fn bevy_reads_every_level() {
        let image =
            load(&write(Format::Bc7, 8, &two_levels()), CompressedImageFormats::BC).unwrap();
        assert_eq!(image.texture_descriptor.mip_level_count, 2);
    }

    #[test]
    fn bevy_reads_the_bytes_largest_level_first() {
        let image =
            load(&write(Format::Bc7, 8, &two_levels()), CompressedImageFormats::BC).unwrap();
        assert_eq!(image.data, Some(two_levels().concat()));
    }

    #[test]
    fn graphics_chip_without_the_format_refuses_the_file() {
        let refused = load(&write(Format::Bc7, 8, &two_levels()), CompressedImageFormats::NONE);
        assert!(refused.is_err());
    }
}
