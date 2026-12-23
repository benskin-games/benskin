//! Writes a KTX2 file, the container that Bevy reads.

use crate::Format;

/// Returns a KTX2 file of a square texture of `edge` texels. `levels` holds the bytes of each
/// level, the largest first.
#[must_use]
pub fn write(format: Format, edge: u32, levels: &[Vec<u8>]) -> Vec<u8> {
    let layout = Layout::of(format);
    let descriptor = descriptor(&layout);
    let index_end = HEADER_BYTES + levels.len() * 24;
    let descriptor_end = index_end + descriptor.len();

    // The file stores the smallest level first, and the index lists the largest first.
    let mut offsets = vec![0; levels.len()];
    let mut end = descriptor_end;
    for (level, bytes) in levels.iter().enumerate().rev() {
        offsets[level] = end.next_multiple_of(layout.block_bytes.max(4));
        end = offsets[level] + bytes.len();
    }

    let mut file = Vec::with_capacity(end);
    file.extend_from_slice(&MAGIC);
    for field in [layout.vulkan_format, 1, edge, edge, 0, 0, 1, levels.len() as u32, 0] {
        file.extend_from_slice(&field.to_le_bytes());
    }
    // Where the format description is, then two parts this file does not have.
    for field in [index_end as u32, descriptor.len() as u32, 0, 0] {
        file.extend_from_slice(&field.to_le_bytes());
    }
    file.extend_from_slice(&[0; 16]);
    for (offset, bytes) in offsets.iter().zip(levels) {
        for field in [*offset as u64, bytes.len() as u64, bytes.len() as u64] {
            file.extend_from_slice(&field.to_le_bytes());
        }
    }
    file.extend_from_slice(&descriptor);
    for (offset, bytes) in offsets.iter().zip(levels).rev() {
        file.resize(*offset, 0);
        file.extend_from_slice(bytes);
    }
    file
}

const MAGIC: [u8; 12] = [0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A];
const HEADER_BYTES: usize = 80;

/// What the file says about a format. The numbers come from the Vulkan and the Khronos Data
/// Format specifications.
struct Layout {
    vulkan_format: u32,
    colour_model: u8,
    block_edge: u8,
    block_bytes: usize,
    /// For each channel: its first bit, its number of bits less one, and its name in the
    /// colour model.
    channels: &'static [(u16, u8, u8)],
}

impl Layout {
    fn of(format: Format) -> Self {
        match format {
            Format::Bc7 => Self {
                vulkan_format: 146,
                colour_model: 134,
                block_edge: 4,
                block_bytes: 16,
                channels: &[(0, 127, 0)],
            },
            Format::Etc2 => Self {
                vulkan_format: 148,
                colour_model: 161,
                block_edge: 4,
                block_bytes: 8,
                channels: &[(0, 63, 2)],
            },
            Format::Etc2Opacity => Self {
                vulkan_format: 152,
                colour_model: 161,
                block_edge: 4,
                block_bytes: 16,
                channels: &[(0, 63, 15), (64, 63, 2)],
            },
            Format::Rgba8 => Self {
                vulkan_format: 43,
                colour_model: 1,
                block_edge: 1,
                block_bytes: 4,
                channels: &[(0, 7, 0), (8, 7, 1), (16, 7, 2), (24, 7, 15)],
            },
        }
    }
}

/// The description of the format that every KTX2 file carries: sRGB colours with the usual
/// primaries, and where each channel is in a block.
fn descriptor(layout: &Layout) -> Vec<u8> {
    const SRGB_PRIMARIES: u8 = 1;
    const SRGB_CURVE: u8 = 2;
    const OPACITY: u8 = 15;
    const LINEAR: u8 = 0x10;
    let block_bytes = 24 + 16 * layout.channels.len();
    let mut bytes = Vec::with_capacity(4 + block_bytes);
    bytes.extend_from_slice(&(4 + block_bytes as u32).to_le_bytes());
    bytes.extend_from_slice(&0_u32.to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&(block_bytes as u16).to_le_bytes());
    bytes.extend_from_slice(&[layout.colour_model, SRGB_PRIMARIES, SRGB_CURVE, 0]);
    bytes.extend_from_slice(&[layout.block_edge - 1, layout.block_edge - 1, 0, 0]);
    bytes.extend_from_slice(&[layout.block_bytes as u8, 0, 0, 0, 0, 0, 0, 0]);
    for &(first_bit, bits_less_one, name) in layout.channels {
        let uncompressed = layout.block_edge == 1;
        let kind = if name == OPACITY { name | LINEAR } else { name };
        let top = if uncompressed { 255 } else { u32::MAX };
        bytes.extend_from_slice(&first_bit.to_le_bytes());
        bytes.extend_from_slice(&[bits_less_one, kind, 0, 0, 0, 0]);
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(&top.to_le_bytes());
    }
    bytes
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
    fn bevy_reads_etc2_with_opacity_as_srgb() {
        let file = write(Format::Etc2Opacity, 8, &two_levels());
        let image = load(&file, CompressedImageFormats::ETC2).unwrap();
        assert_eq!(image.texture_descriptor.format, TextureFormat::Etc2Rgba8UnormSrgb);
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
