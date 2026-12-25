//! Photos of real ground: asphalt, broken asphalt, earth, paving stones and grass. `ground.wesl`
//! takes the grain of the ground from them, and its colours from the palette.
//!
//! The five photos become the layers of one picture. `docs/reference/roads.md` lists them.

use benskin_sim::quality::Platform;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageLoaderSettings,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{quality::QualityChoice, view::Earth, wet::Wet, work::Work};

/// The photos, in the order of the layers that `ground.wesl` reads.
const PHOTOS: [&str; 5] = ["asphalt", "broken-asphalt", "earth", "paving", "grass"];
/// Bytes of one texel.
const TEXEL: usize = 4;

/// The side of the photos for this platform. The large ones take four times the memory and the
/// download.
fn side(platform: Platform) -> u32 {
    match platform {
        Platform::Computer => 1024,
        // `just web` leaves the large ones out.
        Platform::Phone | Platform::Browser => 512,
    }
}

/// The photos that the ground shows, or soon will.
#[derive(Resource, Default)]
struct Photos {
    side: Option<u32>,
    loading: Vec<Handle<Image>>,
    shrinking: Option<Work<Vec<u8>>>,
}

/// Loads the photos and gives them to the ground.
pub(crate) struct GroundPhotosPlugin;

impl Plugin for GroundPhotosPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Photos>().add_systems(
            Update,
            (ask, shrink, show).chain().run_if(resource_exists::<Assets<Image>>),
        );
    }
}

fn ask(
    choice: Option<Res<QualityChoice>>,
    assets: Option<Res<AssetServer>>,
    mut photos: ResMut<Photos>,
) {
    let platform = choice.map_or_else(Platform::of_this_build, |choice| choice.platform);
    let (side, Some(assets)) = (side(platform), assets) else { return };
    if photos.side == Some(side) {
        return;
    }
    let settings = |settings: &mut ImageLoaderSettings| {
        settings.is_srgb = false;
        settings.asset_usage = RenderAssetUsages::MAIN_WORLD;
    };
    let load = |name| {
        assets.load_builder().with_settings(settings).load(format!("ground/{name}-{side}.png"))
    };
    photos.loading = PHOTOS.map(load).into();
    photos.shrinking = None;
    photos.side = Some(side);
}

/// Once all files are there, makes the smaller copies for the ground far away.
fn shrink(mut photos: ResMut<Photos>, mut images: ResMut<Assets<Image>>) {
    if photos.loading.is_empty() || !photos.loading.iter().all(|it| images.contains(it)) {
        return;
    }
    let Some(side) = photos.side else { return };
    let loaded: Vec<_> = photos.loading.drain(..).filter_map(|it| images.remove(&it)).collect();
    photos.shrinking = Some(Work::start(move || {
        let data: Vec<_> = loaded.into_iter().filter_map(|it| it.data).flatten().collect();
        with_smaller_copies(&data, side as usize)
    }));
}

fn show(
    mut photos: ResMut<Photos>,
    earth: Res<Earth>,
    mut images: ResMut<Assets<Image>>,
    mut grounds: ResMut<Assets<Wet>>,
) {
    let Some(side) = photos.side else { return };
    let Some(work) = photos.shrinking.take_if(|work| work.is_ready()) else { return };
    let layers = Extent3d { width: side, height: side, depth_or_array_layers: PHOTOS.len() as u32 };
    let format = TextureFormat::Rgba8Unorm;
    let usage = RenderAssetUsages::RENDER_WORLD;
    let mut image = Image::new_uninit(layers, TextureDimension::D2, format, usage);
    image.texture_descriptor.mip_level_count = side.ilog2() + 1;
    image.data = Some(work.finish());
    if let Some(mut ground) = grounds.get_mut(&earth.0) {
        ground.extension.photos = Some(images.add(image));
        ground.extension.land.paving.alpha = 1.0;
    }
}

/// Square photos of `side` texels, each followed by all its smaller copies.
fn with_smaller_copies(photos: &[u8], side: usize) -> Vec<u8> {
    let mut all = Vec::with_capacity(photos.len() * 4 / 3 + PHOTOS.len() * TEXEL);
    for photo in photos.chunks_exact(side * side * TEXEL) {
        let (mut last, mut side) = (photo.to_vec(), side);
        while side > 1 {
            let next = half(&last, side);
            all.append(&mut last);
            (last, side) = (next, side / 2);
        }
        all.append(&mut last);
    }
    all
}

/// The same photo at half its size.
fn half(photo: &[u8], side: usize) -> Vec<u8> {
    let mut small = Vec::with_capacity(photo.len() / 4);
    for rows in photo.chunks_exact(2 * side * TEXEL) {
        let (one, other) = rows.split_at(side * TEXEL);
        for (one, other) in one.chunks_exact(2 * TEXEL).zip(other.chunks_exact(2 * TEXEL)) {
            small.extend((0..TEXEL).map(|channel| {
                let four =
                    [one[channel], one[channel + TEXEL], other[channel], other[channel + TEXEL]];
                (four.map(u16::from).iter().sum::<u16>() / 4) as u8
            }));
        }
    }
    small
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_photo_is_followed_by_its_smaller_copies() {
        let photos: Vec<u8> =
            (0..2 * 4 * 4 * TEXEL).map(|at| if at < 64 { 10 } else { 200 }).collect();
        let all = with_smaller_copies(&photos, 4);
        // 16, 4 and 1 texels for each of the two.
        assert_eq!(all.len(), 2 * 21 * TEXEL);
        assert!(all[..21 * TEXEL].iter().all(|&it| it == 10));
        assert!(all[21 * TEXEL..].iter().all(|&it| it == 200));
    }

    #[test]
    fn a_smaller_copy_is_the_mean_of_four_texels() {
        let photo: Vec<u8> = [0, 40, 80, 120].into_iter().flat_map(|it| [it; TEXEL]).collect();
        assert_eq!(half(&photo, 2), [60; TEXEL]);
    }
}
