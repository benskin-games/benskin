//! The `fixed` mode, which the numbers of streaming are compared with.

use benskin_streaming::{
    adapters::{
        asset_files::{AssetFiles, AssetFilesState},
        texture_format,
    },
    domain::{
        encoding::Encoding,
        levels::{level_count, sizes},
        streams::TextureId,
    },
    ports::Files,
};
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormatSupport, CompressedImageFormats},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension},
};

use super::{Ask, Models, Thing};

/// The textures of the `fixed` mode while they load.
#[derive(Resource)]
pub(super) struct Fixed {
    files: AssetFilesState,
    asked: bool,
    pub(super) built: bool,
}

impl Fixed {
    pub(super) fn new() -> Self {
        Self { files: AssetFilesState::new("textures", Encoding::Bc7), asked: false, built: false }
    }
}

/// The `fixed` mode: loads every size up to `FIXED` px of every texture, then gives each
/// object one whole texture, the way a game without streaming does.
pub(super) fn load_fixed(
    fixed: Option<ResMut<Fixed>>,
    (ask, models): (Res<Ask>, Res<Models>),
    support: Res<CompressedImageFormatSupport>,
    server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    things: Query<&Thing>,
) {
    let Some(mut fixed) = fixed else {
        return;
    };
    if fixed.built {
        return;
    }
    assert!(support.0.contains(CompressedImageFormats::BC), "the fixed mode reads BC7 files");
    let wanted = || sizes(64, ask.fixed);
    if !fixed.asked {
        fixed.asked = true;
        for (index, (name, _)) in models.0.iter().enumerate() {
            fixed.files.name(TextureId(index as u32), name.clone());
            let mut files = AssetFiles { state: &mut fixed.files, server: &server };
            wanted().for_each(|size| files.request(TextureId(index as u32), size));
        }
    }
    fixed.files.collect(&server, &mut images);
    let mut files = AssetFiles { state: &mut fixed.files, server: &server };
    for ended in files.poll() {
        ended
            .result
            .unwrap_or_else(|error| panic!("{:?} at {} px: {error}", ended.texture, ended.size));
    }
    let all = (0..models.0.len() as u32)
        .all(|index| wanted().all(|size| files.bytes(TextureId(index), size).is_some()));
    if !all {
        return;
    }
    for (index, thing) in things.iter().enumerate() {
        let mut data = Vec::new();
        let mut parts: Vec<u32> = wanted().collect();
        parts.reverse();
        for size in parts {
            data.extend_from_slice(&files.bytes(TextureId(index as u32), size).unwrap());
        }
        let mut image = Image::new_uninit(
            Extent3d { width: ask.fixed, height: ask.fixed, depth_or_array_layers: 1 },
            TextureDimension::D2,
            texture_format(Encoding::Bc7),
            RenderAssetUsages::RENDER_WORLD,
        );
        image.texture_descriptor.mip_level_count = level_count(ask.fixed);
        image.data = Some(data);
        materials.get_mut(&thing.0).unwrap().base_color_texture = Some(images.add(image));
    }
    fixed.built = true;
}
