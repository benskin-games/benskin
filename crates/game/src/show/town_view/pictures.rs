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
