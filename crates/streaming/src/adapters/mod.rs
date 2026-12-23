//! The adapters that do the work of the ports with Bevy: files through the asset server, and
//! the graphics chip through the render world.

pub mod asset_files;
pub mod render_chip;

use bevy::render::render_resource::TextureFormat;

use crate::domain::encoding::Encoding;

/// The name Bevy gives to each format of the files.
#[must_use]
pub fn texture_format(encoding: Encoding) -> TextureFormat {
    match encoding {
        Encoding::Bc7 => TextureFormat::Bc7RgbaUnormSrgb,
        Encoding::Etc2 => TextureFormat::Etc2Rgb8UnormSrgb,
        Encoding::Etc2Opacity => TextureFormat::Etc2Rgba8UnormSrgb,
        Encoding::Rgba8 => TextureFormat::Rgba8UnormSrgb,
    }
}
