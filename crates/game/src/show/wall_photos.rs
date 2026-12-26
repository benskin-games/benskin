//! Photos of real walls, roofs and boards. `finish.wesl` takes the grain of what people built from
//! them, and its colours from the models. `docs/reference/model-look.md` lists them.

use benskin_sim::quality::Platform;
use bevy::{
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
};

use crate::{
    finish::{Finished, ModelDetail, TownPaint},
    photos::Album,
    quality::{self, QualityChoice},
};

/// The photos, in the order of the layers that `finish.wesl` reads.
const PHOTOS: [&str; 6] = ["plaster", "concrete", "bricks", "tiles", "wood", "metal"];
/// How sharp the grain stays on a wall that the camera sees at a small angle.
const SHARP: u16 = 8;

/// The photos that the walls show, or soon will.
#[derive(Resource)]
pub(crate) struct WallPhotos(Album);

impl Default for WallPhotos {
    fn default() -> Self {
        Self(Album::new("walls", &PHOTOS))
    }
}

/// Loads the photos and gives them to the town, once a level shows the relief of the walls. The
/// lowest level never loads them.
pub(crate) fn show(
    choice: Option<Res<QualityChoice>>,
    asked: Res<ModelDetail>,
    assets: Res<AssetServer>,
    paint: Res<TownPaint>,
    mut photos: ResMut<WallPhotos>,
    mut images: ResMut<Assets<Image>>,
    mut paints: ResMut<Assets<Finished>>,
) {
    let platform = choice.as_ref().map_or_else(Platform::of_this_build, |choice| choice.platform);
    if asked.has_relief(quality::now(choice)) {
        photos.0.ask(platform, &assets);
    }
    let Some(mut picture) = photos.0.picture(&mut images) else { return };
    picture.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        anisotropy_clamp: SHARP,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    if let Some(mut paint) = paints.get_mut(&paint.0) {
        paint.extension.photos = Some(images.add(picture));
    }
}
