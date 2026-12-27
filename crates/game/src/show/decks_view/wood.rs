//! The picture of the planks: grey old boards that the sun and the rain have worn.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{town_view::with_smaller_copies, work::now};

/// The picture shows so many metres of a boardwalk.
pub(super) const WIDE: f32 = 3.2;
/// Its texels on each side, and the planks side by side in it.
const TEXELS: usize = 512;
const PLANKS: usize = 17;
/// Half the gap between two planks, as a share of a plank.
const GAP: f32 = 0.035;
/// Where the nails are, as a share of a plank and of the picture.
const NAILS: [f32; 2] = [0.27, 0.73];
/// The colours of the darkest wood, of the palest one, and of the brown that is left in some planks.
const COLORS: [Vec3; 3] =
    [Vec3::new(92.0, 84.0, 74.0), Vec3::new(168.0, 159.0, 145.0), Vec3::new(128.0, 98.0, 68.0)];

/// Smooth noise that goes on over the edges of the picture: `cells` numbers along each side.
struct Grain {
    cells: (usize, usize),
    numbers: Vec<f32>,
}

impl Grain {
    fn new(rng: &mut fastrand::Rng, cells: (usize, usize)) -> Self {
        Self { cells, numbers: (0..cells.0 * cells.1).map(|_| rng.f32()).collect() }
    }

    /// From 0 to 1, at a place from 0 to 1 along both sides.
    fn at(&self, at: Vec2) -> f32 {
        let at = at * Vec2::new(self.cells.0 as f32, self.cells.1 as f32);
        let (cell, share) = (at.floor(), at - at.floor());
        let share = share * share * (3.0 - 2.0 * share);
        let number = |right: usize, down: usize| {
            let column = (cell.x as usize + right) % self.cells.0;
            let row = (cell.y as usize + down) % self.cells.1;
            self.numbers[row * self.cells.0 + column]
        };
        let row = |down| number(0, down).lerp(number(1, down), share.x);
        row(0).lerp(row(1), share.y)
    }
}

/// One plank, and the place where another one goes on after it.
struct Plank {
    shade: f32,
    brown: f32,
    ends: f32,
}

/// Planks side by side along the first side of the picture. Their grain runs along the second one.
pub(super) fn picture() -> Image {
    let mut rng = fastrand::Rng::with_seed(0x91a4);
    let planks: Vec<Plank> = (0..PLANKS)
        .map(|_| Plank { shade: rng.f32(), brown: rng.f32().powi(3), ends: rng.f32() })
        .collect();
    let fibres = Grain::new(&mut rng, (256, 10));
    let streaks = Grain::new(&mut rng, (90, 4));
    let spots = Grain::new(&mut rng, (14, 14));
    let mut data = Vec::with_capacity(TEXELS * TEXELS * 4);
    for texel in 0..TEXELS * TEXELS {
        let at = Vec2::new((texel % TEXELS) as f32, (texel / TEXELS) as f32) / TEXELS as f32;
        let across = at.x * PLANKS as f32;
        let plank = &planks[(across as usize).min(PLANKS - 1)];
        let across = across.fract();
        let worn = 0.55 * fibres.at(at) + 0.45 * streaks.at(at);
        let pale = (0.25 + 0.4 * plank.shade + 0.45 * (worn - 0.5) + 0.3 * (spots.at(at) - 0.5))
            .clamp(0.0, 1.0);
        let wood = COLORS[0].lerp(COLORS[1], pale).lerp(COLORS[2], 0.55 * plank.brown);
        // One sees the dark water through the gaps, and the edges of a plank are round.
        let to_the_gap = across.min(1.0 - across);
        let end = (at.y - plank.ends).abs() * WIDE;
        let edge =
            ((to_the_gap - GAP) / 0.05).clamp(0.0, 1.0) * ((end - 0.004) / 0.008).clamp(0.0, 1.0);
        // A thin crack in the middle of some fibres.
        let crack = 1.0 - 0.35 * ((fibres.at(at) - 0.16) / -0.08).clamp(0.0, 1.0);
        let nail = NAILS.iter().any(|&nail| {
            let away =
                Vec2::new((across - nail) / PLANKS as f32, (at.y * 4.0).fract() / 4.0 - 0.125);
            away.length() * WIDE < 0.0075
        });
        let nail = if nail { 0.45 } else { 1.0 };
        let color = wood * crack * nail * (0.16 + 0.84 * edge);
        data.extend([color.x as u8, color.y as u8, color.z as u8, 255]);
    }
    let side = TEXELS as u32;
    let size = Extent3d { width: side, height: side, depth_or_array_layers: 1 };
    let usage = RenderAssetUsages::RENDER_WORLD;
    let format = TextureFormat::Rgba8UnormSrgb;
    let mut picture = Image::new(size, TextureDimension::D2, data, format, usage);
    picture.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    now(with_smaller_copies(picture))
}
