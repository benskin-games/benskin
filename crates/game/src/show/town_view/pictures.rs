//! The pictures that several models share. Their files stand beside the models, in more than one size.

use std::collections::HashMap;

use bevy::{
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
};

use super::{food, making::PLAIN, mipmaps::Shrinking};
use crate::quality::{self, QualityChoice};

/// How many texels each side of a shared picture has: on the light levels, and on the others.
pub(super) const SIDES: [u16; 2] = [256, 1024];
/// The start of the name of each shared picture.
const NAMES: [&str; 1] = [food::PICTURE];

/// Each shared picture by its name. The models wear it from the start, and its texels come later.
#[derive(Resource, Default)]
pub(super) struct Pictures {
    shown: HashMap<&'static str, Handle<Image>>,
    /// The size that was last asked for.
    side: Option<u16>,
}

impl Pictures {
    pub(super) fn of(&self, name: &str) -> Option<Handle<Image>> {
        self.shown.get(name).cloned()
    }
}

pub(super) fn hang(mut pictures: ResMut<Pictures>, mut images: ResMut<Assets<Image>>) {
    for name in NAMES {
        pictures.shown.entry(name).or_insert_with(|| images.add(Image::default()));
    }
}

/// Loads the pictures in the size of the level, and again when the player picks another one.
pub(super) fn load(
    mut pictures: ResMut<Pictures>,
    mut shrinking: ResMut<Shrinking>,
    assets: Res<AssetServer>,
    choice: Option<Res<QualityChoice>>,
) {
    let side = SIDES[usize::from(!quality::now(choice).is_light())];
    if pictures.side.replace(side) == Some(side) {
        return;
    }
    for (name, shown) in &pictures.shown {
        let loaded = open(&assets, name, side);
        shrinking.replace(shown.clone(), loaded);
    }
}

/// The file of a shared picture in one of its `SIDES`.
pub(super) fn open(assets: &AssetServer, name: &str, side: u16) -> Handle<Image> {
    let with_repeats = |settings: &mut ImageLoaderSettings| {
        // A long board repeats its picture.
        settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            ..ImageSamplerDescriptor::linear()
        });
    };
    let file = format!("materials/{name}-{side}.png");
    assets.load_builder().with_settings(with_repeats).load(file)
}

/// The colour of the texture there, linear. A shared picture repeats from left to right.
pub(crate) fn texel(image: &Image, at: Vec2) -> [f32; 4] {
    let at = if at.x > 1.0 { at.with_x(at.x.fract()) } else { at };
    let size = image.size();
    let last = size.max(UVec2::ONE) - UVec2::ONE;
    let at = (at * size.as_vec2()).as_uvec2().min(last);
    image.get_color_at(at.x, at.y).unwrap_or(PLAIN).to_linear().to_f32_array()
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use bevy::image::{CompressedImageFormats, ImageLoader, ImagePlugin};

    use super::{super::mipmaps, *};

    #[test]
    fn a_shared_picture_comes_in_the_size_of_the_level_with_its_smaller_copies() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), ImagePlugin::default()))
            .init_asset::<StandardMaterial>()
            .register_asset_loader(ImageLoader::new(CompressedImageFormats::NONE))
            .init_resource::<Pictures>()
            .init_resource::<Shrinking>()
            .add_systems(Startup, hang)
            .add_systems(Update, (load, mipmaps::shrink, mipmaps::show).chain());
        app.update();
        let shown = app.world().resource::<Pictures>().of(food::PICTURE).unwrap();
        let start = Instant::now();
        loop {
            // As `making.rs` does for every picture. It must not put the empty one back.
            app.world_mut().resource_mut::<Shrinking>().add(shown.clone());
            app.update();
            let images = app.world().resource::<Assets<Image>>();
            let image = images.get(&shown).unwrap();
            if image.width() > 1 {
                let side = SIDES[usize::from(!quality::now(None).is_light())];
                assert_eq!(image.width(), u32::from(side));
                assert_eq!(image.texture_descriptor.mip_level_count, side.ilog2() + 1);
                return;
            }
            assert!(start.elapsed() < Duration::from_secs(60), "the picture never loads");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
