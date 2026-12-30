//! Photos of real surfaces, as the shaders read them: each texel says how light the surface is, how
//! high it stands and which way it leans. The colours are those of the game.
//!
//! Several photos become the layers of one picture, because a browser allows few pictures.

use benskin_sim::quality::Platform;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageLoaderSettings,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::work::Work;

/// Bytes of one texel.
const TEXEL: usize = 4;

/// The side of the photos for this platform. The large ones take four times the memory and the
/// download.
fn side(platform: Platform) -> u32 {
    match platform {
        Platform::BuiltInChip | Platform::Computer => 1024,
        // `just web` leaves the large ones out.
        Platform::Phone | Platform::Browser => 512,
    }
}

/// Photos of one folder, in the order of the layers that a shader reads.
pub(crate) struct Album {
    folder: &'static str,
    names: &'static [&'static str],
    side: Option<u32>,
    loading: Vec<Handle<Image>>,
    shrinking: Option<Work<Vec<u8>>>,
}

impl Album {
    pub(crate) fn new(folder: &'static str, names: &'static [&'static str]) -> Self {
        Self { folder, names, side: None, loading: Vec::new(), shrinking: None }
    }

    /// Starts to load the photos, unless they are there or on their way.
    pub(crate) fn ask(&mut self, platform: Platform, assets: &AssetServer) {
        let side = side(platform);
        if self.side == Some(side) {
            return;
        }
        let settings = |settings: &mut ImageLoaderSettings| {
            settings.is_srgb = false;
            settings.asset_usage = RenderAssetUsages::MAIN_WORLD;
        };
        let folder = self.folder;
        let load = |name| {
            let file = format!("{folder}/{name}-{side}.png");
            assets.load_builder().with_settings(settings).load(file)
        };
        self.loading = self.names.iter().map(load).collect();
        self.shrinking = None;
        self.side = Some(side);
    }

    /// Once all files are there, another thread makes the smaller copies for what is far away. Then
    /// this gives the picture, once.
    pub(crate) fn picture(&mut self, images: &mut Assets<Image>) -> Option<Image> {
        let side = self.side?;
        if !self.loading.is_empty() && self.loading.iter().all(|it| images.contains(it)) {
            let loaded: Vec<_> =
                self.loading.drain(..).filter_map(|it| images.remove(&it)).collect();
            self.shrinking = Some(Work::start(move || {
                let data: Vec<_> = loaded.into_iter().filter_map(|it| it.data).flatten().collect();
                with_smaller_copies(&data, side as usize)
            }));
        }
        let work = self.shrinking.take_if(|work| work.is_ready())?;
        let mut data = work.finish();
        let depth_or_array_layers = no_cube(&mut data, self.names.len()) as u32;
        let layers = Extent3d { width: side, height: side, depth_or_array_layers };
        let format = TextureFormat::Rgba8Unorm;
        let usage = RenderAssetUsages::RENDER_WORLD;
        let mut image = Image::new_uninit(layers, TextureDimension::D2, format, usage);
        image.texture_descriptor.mip_level_count = side.ilog2() + 1;
        image.data = Some(data);
        Some(image)
    }
}

/// OpenGL takes a picture with 6 square layers for a cube, or with a multiple of 6 for several, and the
/// shader then reads something else. One empty layer more avoids that. Returns the number of layers.
fn no_cube(data: &mut Vec<u8>, photos: usize) -> usize {
    if photos == 0 || !photos.is_multiple_of(6) {
        return photos;
    }
    data.resize(data.len() / photos * (photos + 1), 0);
    photos + 1
}

/// Square photos of `side` texels, each followed by all its smaller copies.
pub(crate) fn with_smaller_copies(photos: &[u8], side: usize) -> Vec<u8> {
    let mut all = Vec::with_capacity(photos.len() * 3 / 2);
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
    fn no_album_looks_like_a_cube() {
        for (photos, layers) in [(1, 1), (5, 5), (6, 7), (7, 7), (12, 13)] {
            let mut data = vec![9; photos * 21 * TEXEL];
            assert_eq!(no_cube(&mut data, photos), layers);
            assert_eq!(data.len(), layers * 21 * TEXEL);
            assert!(data[..photos * 21 * TEXEL].iter().all(|&it| it == 9));
        }
    }

    #[test]
    fn a_smaller_copy_is_the_mean_of_four_texels() {
        let photo: Vec<u8> = [0, 40, 80, 120].into_iter().flat_map(|it| [it; TEXEL]).collect();
        assert_eq!(half(&photo, 2), [60; TEXEL]);
    }
}
