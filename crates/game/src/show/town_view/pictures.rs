//! The pictures that several models share. Their files stand beside the models, in more than one size.
//! A model without a picture of its own wears the one that its material is named after.

use std::{collections::HashMap, sync::Arc};

use bevy::{
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
};

use super::mipmaps::Shrinking;
use crate::quality::{self, QualityChoice};

/// How many texels each side of a shared picture has: on the light levels, and on the others.
const SIDES: [u16; 2] = [256, 1024];

/// Each shared picture by its name, once a model wears it.
#[derive(Resource, Default)]
pub(super) struct Pictures(HashMap<String, Shared>);

struct Shared {
    /// What the materials show from the start. Its texels come later.
    shown: Handle<Image>,
    /// The size that was last asked for.
    side: Option<u16>,
}

impl Pictures {
    /// The shared picture of this name. The first model that wears it makes the game load it.
    fn wear(&mut self, name: &str, images: &Assets<Image>) -> Handle<Image> {
        let shared = self
            .0
            .entry(name.to_owned())
            .or_insert_with(|| Shared { shown: images.reserve_handle(), side: None });
        shared.shown.clone()
    }

    /// A dull material that shows it.
    pub(super) fn paint(&mut self, name: &str, images: &Assets<Image>) -> StandardMaterial {
        StandardMaterial {
            base_color_texture: Some(self.wear(name, images)),
            perceptual_roughness: 1.0,
            ..default()
        }
    }
}

/// Loads each picture in the size of the level, and again when the player picks another one. Lets go of
/// one that no model wears any more.
pub(super) fn load(
    mut pictures: ResMut<Pictures>,
    mut shrinking: ResMut<Shrinking>,
    mut images: ResMut<Assets<Image>>,
    assets: Res<AssetServer>,
    choice: Option<Res<QualityChoice>>,
) {
    let is_unworn =
        |it: &Shared| matches!(&it.shown, Handle::Strong(shown) if Arc::strong_count(shown) == 1);
    if pictures.0.values().any(is_unworn) {
        // The player is far from the last model with it.
        pictures.0.retain(|_, it| !is_unworn(it));
    }
    let side = SIDES[usize::from(!quality::now(choice).is_light())];
    if pictures.0.values().all(|it| it.side == Some(side)) {
        return;
    }
    for (name, shared) in &mut pictures.0 {
        let before = shared.side.replace(side);
        if before == Some(side) {
            continue;
        }
        if before.is_none() {
            // Plain white until the file is there. Without any picture, the model would not show.
            images.insert(shared.shown.id(), Image::default()).ok();
        }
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
        shrinking.replace(shared.shown.clone(), loaded);
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use benskin_sim::quality::{Platform, Quality};
    use bevy::image::{CompressedImageFormats, ImageLoader, ImagePlugin};

    use super::{
        super::{Veil, mipmaps},
        *,
    };

    fn on_a_phone(tier: Quality) -> QualityChoice {
        QualityChoice { tier, platform: Platform::Phone }
    }

    /// Waits until the picture has this many texels on each side, and all its smaller copies.
    fn wait_for(app: &mut App, shown: &Handle<Image>, side: u16) {
        let start = Instant::now();
        loop {
            // As `making.rs` does for every picture. It must not put the empty one back.
            app.world_mut().resource_mut::<Shrinking>().add(shown.clone());
            app.update();
            let image = app.world().resource::<Assets<Image>>().get(shown).unwrap();
            if image.width() == u32::from(side) {
                assert_eq!(image.texture_descriptor.mip_level_count, side.ilog2() + 1);
                return;
            }
            assert!(start.elapsed() < Duration::from_secs(60), "the picture never loads");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_shared_picture_follows_the_level_with_its_smaller_copies() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), ImagePlugin::default()))
            .init_asset::<StandardMaterial>()
            .register_asset_loader(ImageLoader::new(CompressedImageFormats::NONE))
            .init_resource::<Pictures>()
            .init_resource::<Shrinking>()
            .init_resource::<Veil>()
            .insert_resource(on_a_phone(Quality::High))
            .add_systems(Update, (load, mipmaps::shrink, mipmaps::show).chain());
        let wear = |app: &mut App| {
            app.world_mut().resource_scope(|world, mut pictures: Mut<Pictures>| {
                pictures.wear("fishing-village", world.resource::<Assets<Image>>())
            })
        };
        let shown = wear(&mut app);
        assert_eq!(shown, wear(&mut app), "two models of one name share one picture");
        wait_for(&mut app, &shown, 1024);
        app.insert_resource(on_a_phone(Quality::Low));
        wait_for(&mut app, &shown, 256);
        drop(shown);
        app.update();
        assert!(app.world().resource::<Pictures>().0.is_empty(), "nobody wears it any more");
    }
}
