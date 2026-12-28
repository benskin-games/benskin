//! Gives the pictures of the models their smaller copies. Without them, a picture glitters where many
//! of its texels fall into one pixel.

use std::sync::LazyLock;

use bevy::{
    asset::{AssetMut, RenderAssetUsages},
    image::{
        CompressedImageFormatSupport, CompressedImageFormats, ImageFilterMode, ImageSampler,
        ImageSamplerDescriptor,
    },
    prelude::*,
    render::render_resource::TextureFormat,
};

use super::{afar::is_a_copy, squeeze, veil::Veil};
use crate::{
    finish::Finished,
    work::{Steps, Work, now, pause},
};

/// Bytes of one texel.
const TEXEL: usize = 4;
/// How many samples the graphics chip takes at most where it sees a picture from the side.
const FROM_THE_SIDE: u16 = 8;
/// How many pictures of copies for afar are squeezed at once. All of them come when the game starts.
const COPIES_AT_ONCE: usize = 4;

/// The pictures that wait for their smaller copies: the loaded one, and the one that the materials
/// show. They may be the same.
#[derive(Resource, Default)]
pub(super) struct Shrinking {
    waiting: Vec<(Handle<Image>, Handle<Image>)>,
    /// Those of `waiting` that `large.rs` brings, by what they replace. They are squeezed at any size.
    apart: Vec<Handle<Image>>,
    working: Vec<(Handle<Image>, Steps<Image>)>,
    /// Large pictures take whole seconds. So they have threads of their own: the shared ones are few, and
    /// the town would wait behind them. `large.rs` brings a few at a time.
    large: Vec<(Handle<Image>, Work<Image>)>,
}

impl Shrinking {
    /// Once this picture is loaded, it gets its smaller copies. One without a file is shared, and
    /// `pictures.rs` fills it.
    pub(super) fn add(&mut self, picture: Handle<Image>) {
        if picture.path().is_some() {
            self.waiting.push((picture.clone(), picture));
        }
    }

    /// Once `loaded` is there, it takes the place of `shown`, with its smaller copies. An older one that
    /// is still on its way does not.
    pub(super) fn replace(&mut self, shown: Handle<Image>, loaded: Handle<Image>) {
        self.waiting.retain(|it| it.1 != shown);
        self.working.retain(|it| it.0 != shown);
        self.large.retain(|it| it.0 != shown);
        self.waiting.push((loaded, shown));
    }

    /// The same for a large picture with a file of its own.
    pub(super) fn replace_with_large(&mut self, shown: Handle<Image>, loaded: Handle<Image>) {
        self.apart.push(shown.clone());
        self.replace(shown, loaded);
    }

    /// Whether another picture is on its way to the place of this one.
    pub(super) fn works_on(&self, shown: &Handle<Image>) -> bool {
        self.waiting.iter().any(|it| it.1 == *shown)
            || self.working.iter().any(|it| it.0 == *shown)
            || self.large.iter().any(|it| it.0 == *shown)
    }

    /// What was to take the place of this one never comes.
    pub(super) fn give_up(&mut self, shown: &Handle<Image>) {
        self.waiting.retain(|it| it.1 != *shown);
        self.apart.retain(|it| it != shown);
    }
}

/// Another thread makes the copies of each picture that is loaded.
pub(super) fn shrink(
    mut shrinking: ResMut<Shrinking>,
    mut images: ResMut<Assets<Image>>,
    formats: Option<Res<CompressedImageFormatSupport>>,
) {
    if shrinking.waiting.is_empty() {
        return;
    }
    let squeezes = formats.is_some_and(|it| it.0.contains(CompressedImageFormats::BC));
    let Shrinking { waiting, apart, working, large } = &mut *shrinking;
    waiting.retain(|(loaded, shown)| {
        let Some(image) = images.get(loaded) else { return true };
        let is_a_copy = shows_afar(shown);
        if is_a_copy && large.len() >= COPIES_AT_ONCE {
            return true;
        }
        let has_a_file = apart.iter().position(|it| it == shown).map(|at| apart.swap_remove(at));
        let is_large = is_a_copy || has_a_file.is_some() || image.width() >= squeeze::LARGE;
        // The material keeps the loaded picture until its copies are ready.
        let image = if loaded == shown { Some(image.clone()) } else { images.remove(loaded) };
        match image {
            Some(image) if is_large => {
                large.push((shown.clone(), Work::aside(move || now(ready(image, squeezes)))));
            }
            Some(image) => {
                working.push((shown.clone(), Steps::start(with_smaller_copies(image))));
            }
            None => {}
        }
        false
    });
}

/// Whether nobody sees the texels of this picture, because what wears it shows only from far away.
fn shows_afar(shown: &Handle<Image>) -> bool {
    shown.path().is_some_and(|it| is_a_copy(&it.path().to_string_lossy()))
}

/// A picture with its smaller copies, squeezed when the graphics chip can read that.
async fn ready(image: Image, squeezes: bool) -> Image {
    let image = with_smaller_copies(image).await;
    if squeezes { squeeze::squeezed(image).await } else { image }
}

/// Puts each finished picture in the place of the one without copies.
pub(super) fn show(
    mut shrinking: ResMut<Shrinking>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mossy: Option<ResMut<Assets<Finished>>>,
    mut veil: ResMut<Veil>,
) {
    let Shrinking { working, large, .. } = shrinking.bypass_change_detection();
    // One at a time: in a browser, this makes the copies.
    let (shown, image) = if let Some(at) = large.iter().position(|(_, work)| work.is_ready()) {
        let (shown, work) = large.swap_remove(at);
        (shown, work.finish())
    } else {
        let Some((_, steps)) = working.first_mut() else { return };
        let Some(image) = veil.go_on(steps) else { return };
        (working.remove(0).0, image)
    };
    if images.insert(shown.id(), image).is_err() {
        return;
    }
    // A material keeps the picture that it had until somebody writes to it.
    wear_again(&mut materials, &shown, |it| it);
    if let Some(mut mossy) = mossy {
        wear_again(&mut mossy, &shown, |it| &it.base);
    }
}

/// Writes to the materials that show this picture.
fn wear_again<Paint: Asset>(
    paints: &mut Assets<Paint>,
    shown: &Handle<Image>,
    base: impl Fn(&Paint) -> &StandardMaterial,
) {
    let wears_it = |paint: &Paint| base(paint).base_color_texture.as_ref() == Some(shown);
    let wearers: Vec<_> = paints.iter().filter(|(_, it)| wears_it(it)).map(|(id, _)| id).collect();
    for id in wearers {
        // This tells the engine that it changed.
        paints.get_mut(id).map(AssetMut::into_inner);
    }
}

/// The same picture followed by all its smaller copies. One that has them, or whose sides are not the
/// same power of two, stays as it is.
pub(crate) async fn with_smaller_copies(mut image: Image) -> Image {
    let side = image.width();
    let is_square = side == image.height() && side.is_power_of_two();
    let is_plain = image.texture_descriptor.format == TextureFormat::Rgba8UnormSrgb
        && image.texture_descriptor.mip_level_count == 1;
    // The graphics chip alone needs the copies.
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    if !(is_square && is_plain) {
        return image;
    }
    let Some(mut all) = image.data.take() else { return image };
    let (mut from, mut across) = (0, side as usize);
    while across > 1 {
        let smaller = half(&all[from..], across).await;
        from = all.len();
        all.extend(smaller);
        across /= 2;
    }
    image.data = Some(all);
    image.texture_descriptor.mip_level_count = side.ilog2() + 1;
    let sampler = match &image.sampler {
        ImageSampler::Descriptor(sampler) => sampler.clone(),
        ImageSampler::Default => ImageSamplerDescriptor::linear(),
    };
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        // The chip only looks from the side with all three.
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: FROM_THE_SIDE,
        ..sampler
    });
    image
}

/// How much light each number of an sRGB picture means.
static LIGHT: LazyLock<[f32; 256]> =
    LazyLock::new(|| std::array::from_fn(|it| Srgba::gamma_function(it as f32 / 255.0)));

/// A picture at half its size: each texel has the mean light of four.
async fn half(picture: &[u8], side: usize) -> Vec<u8> {
    let mut small = Vec::with_capacity(picture.len() / 4);
    for rows in picture.chunks_exact(2 * side * TEXEL) {
        pause().await;
        let (one, other) = rows.split_at(side * TEXEL);
        for (one, other) in one.chunks_exact(2 * TEXEL).zip(other.chunks_exact(2 * TEXEL)) {
            let four = |at: usize| {
                [one[at], one[at + TEXEL], other[at], other[at + TEXEL]].map(usize::from)
            };
            small.extend((0..3).map(|channel| {
                let light = four(channel).map(|it| LIGHT[it]).iter().sum::<f32>() / 4.0;
                (Srgba::gamma_function_inverse(light) * 255.0).round() as u8
            }));
            small.push((four(3).iter().sum::<usize>() / 4) as u8);
        }
    }
    small
}

#[cfg(test)]
mod tests {
    use bevy::render::render_resource::{Extent3d, TextureDimension};

    use super::*;

    fn picture(side: u32, texel: impl Fn(u32) -> [u8; TEXEL]) -> Image {
        let size = Extent3d { width: side, height: side, depth_or_array_layers: 1 };
        let data = (0..side * side).flat_map(texel).collect();
        let format = TextureFormat::Rgba8UnormSrgb;
        Image::new(size, TextureDimension::D2, data, format, RenderAssetUsages::default())
    }

    #[test]
    fn a_picture_gets_every_smaller_copy() {
        let small = now(with_smaller_copies(picture(8, |_| [200, 90, 10, 255])));
        assert_eq!(small.texture_descriptor.mip_level_count, 4);
        let data = small.data.unwrap();
        assert_eq!(data.len(), (64 + 16 + 4 + 1) * TEXEL);
        assert!(data.chunks_exact(TEXEL).all(|it| it == [200, 90, 10, 255]));
    }

    #[test]
    fn a_smaller_copy_has_the_mean_light() {
        let checks = now(half(&[[0, 0, 0, 255], [255; 4], [255; 4], [0, 0, 0, 255]].concat(), 2));
        // Half the light is much more than half the number.
        assert_eq!(checks, [188, 188, 188, 255]);
    }

    #[test]
    fn a_picture_of_another_shape_stays_as_it_is() {
        let odd = now(with_smaller_copies(picture(6, |_| [9; 4])));
        assert_eq!(odd.texture_descriptor.mip_level_count, 1);
        assert_eq!(odd.data.unwrap().len(), 36 * TEXEL);
    }

    #[test]
    fn the_picture_of_a_copy_for_afar_is_squeezed() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .insert_resource(CompressedImageFormatSupport(CompressedImageFormats::BC))
            .init_resource::<Shrinking>()
            .init_resource::<Veil>()
            .add_systems(Update, (shrink, show).chain());
        let files =
            ["models/none-fine-halfway.glb#Texture0", "models/none-fine-light.glb#Texture0"];
        let shown = files.map(|file| app.world().resource::<AssetServer>().load::<Image>(file));
        for shown in &shown {
            let mut images = app.world_mut().resource_mut::<Assets<Image>>();
            images.insert(shown, picture(16, |_| [90, 60, 30, 255])).unwrap();
            app.world_mut().resource_mut::<Shrinking>().add(shown.clone());
        }
        let start = std::time::Instant::now();
        let is_working = |app: &App| {
            let shrinking = app.world().resource::<Shrinking>();
            shown.iter().any(|it| shrinking.works_on(it))
        };
        while is_working(&app) {
            assert!(start.elapsed() < std::time::Duration::from_secs(60), "never ready");
            app.update();
        }
        let images = app.world().resource::<Assets<Image>>();
        let formats = shown.map(|it| images.get(&it).unwrap().texture_descriptor.format);
        assert_eq!(formats, [TextureFormat::Bc1RgbaUnormSrgb, TextureFormat::Rgba8UnormSrgb]);
    }

    #[test]
    fn a_building_with_moss_takes_its_new_picture_too() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Finished>();
        let shown = app.world().resource::<Assets<Image>>().reserve_handle();
        let base = StandardMaterial { base_color_texture: Some(shown.clone()), ..default() };
        let mossy = Finished { base, extension: default() };
        let mossy = app.world_mut().resource_mut::<Assets<Finished>>().add(mossy);
        app.update();
        app.world_mut().resource_mut::<Messages<AssetEvent<Finished>>>().clear();
        let mut paints = app.world_mut().resource_mut::<Assets<Finished>>();
        wear_again(&mut paints, &shown, |it| &it.base);
        app.update();
        let mut told = app.world_mut().resource_mut::<Messages<AssetEvent<Finished>>>();
        assert!(told.drain().any(|it| it.is_modified(&mossy)));
    }
}
