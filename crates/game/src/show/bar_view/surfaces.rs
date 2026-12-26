//! The grain of the walls and the wood inside, from the photos of real surfaces that the houses use.

use benskin_sim::quality::Level;
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::TextureFormat,
};

use super::room::as_numbers;
use crate::photos::with_smaller_copies;

const FILES: [&str; 3] = ["plaster", "concrete", "wood"];

/// The photos on their way.
#[derive(Default)]
pub(super) struct Loading(Vec<Handle<Image>>);

/// The light and the height of one surface.
#[derive(Clone)]
struct Surface {
    light: Handle<Image>,
    lean: Handle<Image>,
}

/// The surfaces that are there. The light levels have none, as in the street.
#[derive(Default, Clone)]
pub(super) struct Surfaces(Vec<Surface>);

impl Loading {
    pub(super) fn start(level: Level, assets: &AssetServer) -> Self {
        if level.is_light() {
            return Self::default();
        }
        let load = |name| {
            let file = format!("walls/{name}-512.png");
            assets.load_builder().with_settings(as_numbers).load(file)
        };
        Self(FILES.iter().map(load).collect())
    }

    /// The surfaces, once every photo is there.
    pub(super) fn surfaces(
        &self,
        images: &mut Assets<Image>,
        assets: &AssetServer,
    ) -> Option<Surfaces> {
        // Plain walls are better than none.
        if self.0.iter().any(|photo| assets.load_state(photo).is_failed()) {
            return Some(Surfaces::default());
        }
        let photos: Option<Vec<_>> = self.0.iter().map(|it| images.get(it).cloned()).collect();
        let photos = photos?;
        let made = photos.iter().filter_map(|photo| {
            let texels = photo.data.as_ref()?;
            // A photo holds the light, the height and how far the surface leans to both sides.
            let light = texels.chunks_exact(4).flat_map(|it| [it[0], it[0], it[0], 255]);
            let lean = texels.chunks_exact(4).flat_map(|it| {
                let [x, y] = [it[2], it[3]].map(|it| f32::from(it) / 127.5 - 1.0);
                let z = (1.0 - x * x - y * y).max(0.0).sqrt();
                [it[2], it[3], ((z + 1.0) * 127.5) as u8, 255]
            });
            let [light, lean] = [
                (light.collect::<Vec<_>>(), TextureFormat::Rgba8UnormSrgb),
                (lean.collect(), TextureFormat::Rgba8Unorm),
            ]
            .map(|(data, format)| images.add(picture(photo, &data, format)));
            Some(Surface { light, lean })
        });
        Some(Surfaces(made.collect()))
    }
}

/// A picture that repeats, with its smaller copies for what is far away.
fn picture(photo: &Image, texels: &[u8], format: TextureFormat) -> Image {
    let side = photo.width();
    let mut image = Image::new_uninit(
        photo.texture_descriptor.size,
        photo.texture_descriptor.dimension,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = side.ilog2() + 1;
    image.data = Some(with_smaller_copies(texels, side as usize));
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        anisotropy_clamp: 8,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

impl Surfaces {
    fn on(&self, at: usize, color: Color, roughness: f32) -> StandardMaterial {
        let surface = self.0.get(at);
        // The photo is darker than white: the colour makes up for it.
        let lighter = if surface.is_some() { 4.2 } else { 1.0 };
        StandardMaterial {
            base_color: (color.to_linear() * lighter).into(),
            base_color_texture: surface.map(|it| it.light.clone()),
            normal_map_texture: surface.map(|it| it.lean.clone()),
            perceptual_roughness: roughness,
            reflectance: 0.3,
            ..default()
        }
    }

    pub(super) fn plaster(&self, color: Color) -> StandardMaterial {
        self.on(0, color, 0.85)
    }

    pub(super) fn concrete(&self, color: Color, roughness: f32) -> StandardMaterial {
        self.on(1, color, roughness)
    }

    pub(super) fn wood(&self, color: Color) -> StandardMaterial {
        self.on(2, color, 0.7)
    }
}
