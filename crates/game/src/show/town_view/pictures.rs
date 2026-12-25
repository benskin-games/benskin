//! The pictures that several models share. Their files stand beside the models, in more than one size.

use std::collections::HashMap;

use bevy::{
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
};

use super::mipmaps::Shrinking;
use crate::{
    quality::{self, QualityChoice},
    town_look::Look,
};

/// How many texels each side of a shared picture has: on the light levels, and on the others.
const SIDES: [u16; 2] = [256, 1024];

/// Each shared picture by its name. The models wear it from the start, and its texels come later.
#[derive(Resource, Default)]
pub(super) struct Pictures {
    shown: HashMap<&'static str, Handle<Image>>,
    /// The size that was last asked for.
    side: Option<u16>,
}

impl Pictures {
    /// The shared picture that this look wears.
    pub(super) fn of(&self, look: Look) -> Option<Handle<Image>> {
        self.shown.get(look.picture()?).cloned()
    }
}

pub(super) fn hang(mut pictures: ResMut<Pictures>, mut images: ResMut<Assets<Image>>) {
    let names = Look::all().filter_map(Look::picture);
    for name in names {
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
        let loaded = assets
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                // A long wall repeats its boards.
                settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    address_mode_u: ImageAddressMode::Repeat,
                    ..ImageSamplerDescriptor::linear()
                });
            })
            .load(format!("materials/{name}-{side}.png"));
        shrinking.replace(shown.clone(), loaded);
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use benskin_sim::map::BuildingKind;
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
        let house = Look::of(BuildingKind::Containers, 0);
        let shown = app.world().resource::<Pictures>().of(house).unwrap();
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
