//! The Bevy adapters and the plugin, without a graphics chip: the files are read from memory
//! by Bevy's own asset server and KTX2 reader, and every upload ends at once.
#![expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "the helpers of these tests stop at the first surprise, as the tests do"
)]

mod asset_files;
mod limits;
mod plugin;
mod render_chip;

use std::{path::Path, time::Duration};

use benskin_bake::{Format, bake, sample};
use benskin_streaming::{
    adapters::asset_files::{AssetFiles, AssetFilesState},
    domain::{encoding::Encoding, streams::TextureId},
    plugin::{
        StreamedTexture, StreamingConfig, StreamingPlugin, StreamingViewer, TextureStreams,
        Viewpoints,
    },
    ports::{
        FileError, Files,
        testkit::{self, FilesCase},
    },
};
use bevy::{
    asset::{
        AssetApp, AssetPlugin, AssetServer, Assets, RenderAssetUsages,
        io::{
            AssetSourceBuilder, AssetSourceId,
            memory::{Dir, MemoryAssetReader},
        },
    },
    image::{CompressedImageFormats, Image, ImageLoader, ImageSampler, ImageType},
    prelude::*,
};

/// An app that reads its assets from memory: two textures baked up to 512 px, one of them
/// without its 512 px file.
fn app() -> App {
    let files = Dir::default();
    for (index, name) in ["whole", "short"].into_iter().enumerate() {
        for file in bake(&sample::texture(index as u32, 512), 512, Format::Bc7).unwrap() {
            if (name, file.size) != ("short", 512) {
                let path = format!("textures/bc7/{name}/{}.ktx2", file.size);
                files.insert_asset(Path::new(&path), file.bytes);
            }
        }
    }
    let uncompressed = bake(&sample::texture(0, 128), 128, Format::Rgba8).unwrap().remove(1);
    files.insert_asset(Path::new("textures/bc7/wrong-format/128.ktx2"), uncompressed.bytes);
    let large = bake(&sample::texture(0, 256), 256, Format::Bc7).unwrap().remove(2);
    files.insert_asset(Path::new("textures/bc7/wrong-size/128.ktx2"), large.bytes);

    for (name, original) in
        [("solid", sample::texture(3, 128)), ("cut-out", sample::cut_out(3, 128))]
    {
        for file in bake(&original, 128, Format::Etc2).unwrap() {
            let path = format!("textures/etc2/{name}/{}.ktx2", file.size);
            files.insert_asset(Path::new(&path), file.bytes);
        }
    }

    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || Box::new(MemoryAssetReader { root: files.clone() })),
    )
    .add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
    .init_asset::<Image>()
    .init_asset::<StandardMaterial>()
    .register_asset_loader(ImageLoader::new(
        CompressedImageFormats::BC | CompressedImageFormats::ETC2,
    ));
    app
}

/// Runs frames until `done`, with time for the asset server to read in the background.
fn run_until(app: &mut App, mut done: impl FnMut(&mut App) -> bool) -> bool {
    for _ in 0..2000 {
        app.update();
        if done(app) {
            return true;
        }
        std::thread::sleep(Duration::from_micros(200));
    }
    false
}
