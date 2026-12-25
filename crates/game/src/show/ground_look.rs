//! What the ground shows between the corners of its meshes: small pictures that the game makes
//! when it starts. The shader `ground.wesl` draws asphalt, earth, stones, cracks and paint from them.

use benskin_sim::{
    map::{Area, Map},
    relief::{Cover, Relief, Surface},
    verge::Verge,
};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{
    ground::{Shape, Town},
    soil_look,
    view::Earth,
    wet::{Land, Wet},
    work,
};

/// The cover is made in squares of this many metres, because a small part of the map answers
/// faster than all of it.
const SQUARE: usize = 24;
/// Texels along each side of the grain, a power of two.
const GRAIN: usize = 256;
/// How many stones and how many slabs between cracks fit along the grain.
const STONES: usize = 40;
const SLABS: usize = 7;
/// Size of the largest stains, as a share of the grain: one of this many.
const STAINS: usize = 4;
/// How many times each stain holds one half as large.
const STAIN_LAYERS: u32 = 5;
/// Half the width of a crack, as a share of a slab.
const CRACK: f32 = 0.035;
/// How sharp the grain stays on ground that the camera sees at a small angle. With less, the road is
/// a blur until the bike is close.
const ANISOTROPY: u16 = if cfg!(target_os = "android") { 8 } else { 16 };

/// The old paint of a road.
const PAINT: Color = Color::srgb_u8(0xe6, 0xdc, 0xc3);

/// Pale sand that rain washed to the edge of the asphalt.
const SAND: Color = Color::srgb_u8(0xda, 0xb6, 0x8a);
/// The approved green of all leaves.
pub(crate) const GRASS: Color = Color::srgb_u8(0x3f, 0x7d, 0x3a);
/// From one dash in the middle of a road to the next, in metres.
const DASHES: f32 = 9.0;
/// The thickest wild grass, as `ground.wesl` knows it too. What is over it is a lawn.
const WILD: f32 = 0.8;
/// How far from the middle of a road a texel still says where that middle is, in metres. A byte has
/// few steps: with a longer reach, the line in the middle would have stairs.
const BESIDE_THE_MIDDLE: f32 = 2.0;

/// The approved colour of a surface.
pub(crate) fn surface_color(surface: Surface) -> Color {
    match surface {
        Surface::Dust => Color::srgb_u8(0xc9, 0x8b, 0x5e),
        Surface::RedEarth => Color::srgb_u8(0xa8, 0x53, 0x2b),
        Surface::WetEarth => Color::srgb_u8(0x6b, 0x32, 0x19),
        Surface::Asphalt => Color::srgb_u8(0x4a, 0x4a, 0x4f),
        Surface::Paving => Color::srgb_u8(0x92, 0x8c, 0x82),
    }
}

/// The colours of the ground, before it has a cover.
pub(crate) fn palette() -> Land {
    let color = |surface| surface_color(surface).to_linear();
    Land {
        dust: color(Surface::Dust),
        asphalt: color(Surface::Asphalt),
        paving: color(Surface::Paving).with_alpha(0.0),
        paint: PAINT.to_linear(),
        sand: SAND.to_linear(),
        grass: GRASS.to_linear(),
        soils: default(),
        from: Vec2::ZERO,
        size: Vec2::ZERO,
    }
}

/// What a corner of the ground knows better than the cover, because it is smaller than a metre:
/// how wet the earth of a hole is, and how much cars wore a rut.
///
/// The first is [`PAINTED`] on the paint of a speed bump.
pub(crate) fn marks(relief: &Relief, x: f32, z: f32) -> [f32; 2] {
    [relief.wet_earth(x, z), relief.worn(x, z)]
}

/// In place of how wet the earth is, where someone painted the asphalt.
pub(crate) const PAINTED: f32 = -1.0;

/// Makes the pictures and gives them to the ground.
pub(crate) fn cover_the_ground(
    shape: Res<Shape>,
    town: Res<Town>,
    earth: Res<Earth>,
    images: Option<ResMut<Assets<Image>>>,
    mut materials: ResMut<Assets<Wet>>,
) {
    // A test has nothing to draw with.
    let Some(mut images) = images else { return };
    let Some(mut ground) = materials.get_mut(&earth.0) else { return };
    let (cover, from, size) = cover(&shape.0, &town.0);
    let soils = town.0.soils();
    let water = &mut ground.extension;
    (water.land.from, water.land.size) = (from, size);
    water.land.soils = soil_look::looks(&soils);
    water.soils = Some(images.add(soil_look::spread(&soils, from, size)));
    water.cover = Some(images.add(cover));
    water.grain = Some(images.add(grain()));
}

/// A number from 0 to 1 as a byte.
pub(crate) fn byte(share: f32) -> u8 {
    (share.clamp(0.0, 1.0) * 255.0).round() as u8
}

pub(crate) fn image(
    size: (usize, usize),
    data: Vec<u8>,
    levels: u32,
    sampler: ImageSamplerDescriptor,
) -> Image {
    let size = Extent3d { width: size.0 as u32, height: size.1 as u32, depth_or_array_layers: 1 };
    let mut image = Image::new_uninit(
        size,
        TextureDimension::D2,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = ImageSampler::Descriptor(sampler);
    image
}

/// What covers the whole map, and on a second layer the paint on it, with one texel for each metre.
/// Then the place of the first texel and the number of texels.
fn cover(relief: &Relief, map: &Map) -> (Image, Vec2, Vec2) {
    let low = map.ground.iter().map(|area| Vec2::from(area.low)).reduce(Vec2::min);
    let high = map.ground.iter().map(|area| Vec2::from(area.high)).reduce(Vec2::max);
    let from = low.unwrap_or_default().floor();
    let size = high.unwrap_or_default().ceil() - from + 1.0;
    let (width, height) = (size.x as usize, size.y as usize);
    let verge = Verge::of(map);
    let tops: Vec<usize> = (0..height).step_by(SQUARE).collect();
    let rows = work::on_all_cores(&tops, |&top| {
        let texels = width * (height - top).min(SQUARE);
        let (mut data, mut lanes) = (vec![0; texels * 4], vec![0; texels * 4]);
        for left in (0..width).step_by(SQUARE) {
            let (right, bottom) = ((left + SQUARE).min(width), (top + SQUARE).min(height));
            let place = |x: usize, z: usize| (from.x + x as f32, from.y + z as f32);
            let area = Area { low: place(left, top), high: place(right, bottom) };
            // Nobody sees the picture where the map has no ground.
            if !map.ground.iter().any(|ground| ground.grown(1.0).overlaps(&area)) {
                continue;
            }
            let (near, verge) = (relief.within(&area), verge.within(&area));
            for row in top..bottom {
                for column in left..right {
                    let (x, z) = place(column, row);
                    let at = ((row - top) * width + column) * 4;
                    let cover = near.cover(x, z);
                    data[at..at + 4].copy_from_slice(&texel(cover));
                    lanes[at..at + 4].copy_from_slice(&lane(cover, planted(&verge, x, z)));
                }
            }
        }
        (data, lanes)
    });
    let (mut data, lanes): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
    data.extend(lanes);
    let data = data.concat();
    let mut image = image((width, height), data, 1, ImageSamplerDescriptor::linear());
    image.texture_descriptor.size.depth_or_array_layers = 2;
    (image, from, size)
}

/// `ground.wesl` turns these bytes back into a cover.
fn texel(cover: Cover) -> [u8; 4] {
    [
        byte(0.5 + cover.asphalt / (2.0 * Cover::FAR_INSIDE)),
        byte(0.5 + cover.dust / 2.0),
        byte(cover.across / Cover::FAR_ACROSS),
        road(cover),
    ]
}

/// How well a road of asphalt is cared for, in the lower half. Paving stones start in the middle of
/// the upper half, so that a texel next to them still says how far they are.
fn road(cover: Cover) -> u8 {
    let stones = 0.75 + 0.25 * cover.paving;
    byte(if cover.paving > -1.0 { stones } else { cover.kept / 2.0 })
}

/// The grass of the shader: wild grass in the lower part, and a lawn above it.
fn planted(verge: &Verge, x: f32, z: f32) -> f32 {
    (verge.grass(x, z) * WILD).max(verge.tended(x, z))
}

/// The place in the lane, and the grass. The dashes are a turn of a circle, because the place along
/// the road jumps back after each one: between two texels, a cosine and a sine do not.
fn lane(cover: Cover, grass: f32) -> [u8; 4] {
    let (sin, cos) = (cover.along / DASHES * std::f32::consts::TAU).sin_cos();
    [
        byte(0.5 + cover.side / (2.0 * BESIDE_THE_MIDDLE)),
        byte(0.5 + cos / 2.0),
        byte(0.5 + sin / 2.0),
        byte(grass),
    ]
}

/// A picture without a border: stains in red, stones in green, cracks in blue and sand in alpha.
fn grain() -> Image {
    let mut texels: Vec<[f32; 4]> = Vec::with_capacity(GRAIN * GRAIN);
    for row in 0..GRAIN {
        for column in 0..GRAIN {
            let at = Vec2::new(column as f32, row as f32) / GRAIN as f32;
            let stain = stains(at, 1);
            // Bends the cracks.
            let bent = at + (Vec2::new(stains(at, 2), stains(at, 3)) - 0.5) * 0.12;
            let sand = random(9, column, row).x;
            texels.push([stain, stone(at), crack(bent), sand]);
        }
    }
    let mut data = Vec::with_capacity(GRAIN * GRAIN * 16 / 3 + 4);
    let (mut side, mut levels) = (GRAIN, 0);
    loop {
        data.extend(texels.iter().flatten().map(|&share| byte(share)));
        levels += 1;
        if side == 1 {
            break;
        }
        texels = half(&texels, side);
        side /= 2;
    }
    let mut sampler = ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mipmap_filter: ImageFilterMode::Linear,
        ..ImageSamplerDescriptor::linear()
    };
    sampler.set_anisotropic_filter(ANISOTROPY);
    image((GRAIN, GRAIN), data, levels, sampler)
}

/// The same picture at half its size.
fn half(texels: &[[f32; 4]], side: usize) -> Vec<[f32; 4]> {
    let mean = |row: usize, column: usize| {
        let four = [(0, 0), (0, 1), (1, 0), (1, 1)]
            .map(|(down, right)| texels[(row * 2 + down) * side + column * 2 + right]);
        std::array::from_fn(|channel| four.iter().map(|it| it[channel]).sum::<f32>() / 4.0)
    };
    (0..side / 2).flat_map(|row| (0..side / 2).map(move |column| mean(row, column))).collect()
}

/// Three random numbers from 0 to 1 that depend only on the place.
fn random(seed: u32, x: usize, y: usize) -> Vec3 {
    let mut bits = seed ^ (x as u32).wrapping_mul(0x9e37_79b1);
    bits = (bits ^ (bits >> 15)).wrapping_mul(0x85eb_ca77) ^ y as u32;
    let mut next = || {
        bits = (bits ^ (bits >> 13)).wrapping_mul(0xc2b2_ae3d);
        bits ^= bits >> 16;
        (bits >> 8) as f32 / (1 << 24) as f32
    };
    Vec3::new(next(), next(), next())
}

/// Noise from 0 to 1 in several sizes. It repeats after 1.
fn stains(at: Vec2, seed: u32) -> f32 {
    let (mut sum, mut weight, mut cells) = (0.0, 0.5, STAINS);
    for layer in 0..STAIN_LAYERS {
        let place = at.rem_euclid(Vec2::ONE) * cells as f32;
        let (cell, part) = (place.floor(), place.fract());
        let ease = part * part * (3.0 - 2.0 * part);
        let corner = |dx: usize, dy: usize| {
            let (x, y) = (cell.x as usize + dx, cell.y as usize + dy);
            random(seed + 17 * layer, x % cells, y % cells).x
        };
        let near = corner(0, 0).lerp(corner(1, 0), ease.x);
        let far = corner(0, 1).lerp(corner(1, 1), ease.x);
        sum += weight * near.lerp(far, ease.y);
        weight /= 2.0;
        cells *= 2;
    }
    // The sum of all weights is a little less than 1.
    sum / (1.0 - weight * 2.0)
}

/// The points around a place, one in each of `cells` × `cells` squares: how far each is, in
/// squares, and its random numbers.
fn around(at: Vec2, cells: usize, seed: u32) -> [(f32, Vec3); 9] {
    let place = at.rem_euclid(Vec2::ONE) * cells as f32;
    let cell = place.floor();
    std::array::from_fn(|index| {
        let next = cell + Vec2::new((index % 3) as f32 - 1.0, (index / 3) as f32 - 1.0);
        let wrapped = next.rem_euclid(Vec2::splat(cells as f32));
        let own = random(seed, wrapped.x as usize, wrapped.y as usize);
        (place.distance(next + 0.1 + 0.8 * own.xy()), own)
    })
}

/// How much of a stone lies here: 0 between them, and up to 1 in the middle of a large one.
fn stone(at: Vec2) -> f32 {
    let stones = around(at, STONES, 5).map(|(distance, own)| {
        // Few stones are large.
        let radius = 0.12 + 0.45 * own.z * own.z * own.z;
        (1.0 - distance / radius).max(0.0)
    });
    stones.into_iter().fold(0.0, f32::max)
}

/// 1 in the middle of a crack, 0 beside it. A crack is as far from two slabs.
fn crack(at: Vec2) -> f32 {
    let (nearest, second) =
        around(at, SLABS, 7).into_iter().fold((f32::MAX, f32::MAX), |(nearest, second), it| {
            (nearest.min(it.0), second.min(it.0.max(nearest)))
        });
    1.0 - ((second - nearest) / (2.0 * CRACK)).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(image: &Image) -> &[u8] {
        image.data.as_deref().unwrap()
    }

    #[test]
    fn the_cover_has_a_texel_for_each_metre_of_the_map() {
        let (shape, town) = (Shape::default().0, Town::default().0);
        let verge = Verge::of(&town);
        let start = std::time::Instant::now();
        let (image, from, size) = cover(&shape, &town);
        let lanes = (size.x * size.y) as usize * 4;
        println!("made in {:?}", start.elapsed());
        assert_eq!((from, size), (Vec2::new(-770.0, -1_160.0), Vec2::new(1_961.0, 1_961.0)));
        for (x, z) in [(0.0, 0.0), (60.0, -150.0), (0.0, -450.0), (120.0, 20.0), (-190.0, 300.0)] {
            let at = (((z - from.y) * size.x + (x - from.x)) * 4.0) as usize;
            let cover = shape.cover(x, z);
            assert_eq!(bytes(&image)[at..at + 4], texel(cover), "at {x}, {z}");
            let lane = lane(cover, planted(&verge, x, z));
            assert_eq!(bytes(&image)[lanes + at..lanes + at + 4], lane, "at {x}, {z}");
        }
    }

    #[test]
    fn the_grain_becomes_smaller_down_to_one_texel() {
        let start = std::time::Instant::now();
        let image = grain();
        println!("made in {:?}", start.elapsed());
        let texels =
            (0..image.texture_descriptor.mip_level_count).map(|level| (GRAIN >> level).pow(2));
        assert_eq!(image.texture_descriptor.mip_level_count, 9);
        assert_eq!(bytes(&image).len(), texels.sum::<usize>() * 4);
    }

    /// `ground.wesl` finds the paving stones above 0.75, and how kept asphalt is below 0.5.
    #[test]
    fn paving_stones_and_kept_asphalt_share_a_number() {
        let bare = Shape::default().0.cover(0.0, 40.0);
        let road = |paving: f32, kept: f32| f32::from(road(Cover { paving, kept, ..bare })) / 255.0;
        assert!((road(-1.0, 1.0) - 0.5).abs() < 0.01);
        assert_eq!(road(-1.0, 0.0), 0.0);
        assert!(road(-0.1, 1.0) < 0.75 && road(0.1, 0.0) > 0.75);
        assert_eq!(road(1.0, 0.0), 1.0);
    }

    /// Or a line would show wherever the grain starts again.
    #[test]
    fn the_grain_has_no_border() {
        for step in 0..200u8 {
            let along = f32::from(step) / 200.0;
            for (one, other) in [
                (Vec2::new(0.0, along), Vec2::new(1.0 - 1e-5, along)),
                (Vec2::new(along, 0.0), Vec2::new(along, 1.0 - 1e-5)),
            ] {
                for rule in [stone, crack, |at| stains(at, 1)] {
                    assert!((rule(one) - rule(other)).abs() < 0.02, "{one} and {other}");
                }
            }
        }
    }

    #[test]
    fn stains_are_as_often_light_as_dark() {
        let image = grain();
        let mean = |channel: usize| {
            let texels = bytes(&image)[..GRAIN * GRAIN * 4].iter().skip(channel).step_by(4);
            texels.map(|&byte| f32::from(byte)).sum::<f32>() / (GRAIN * GRAIN) as f32 / 255.0
        };
        // The shader takes both around one half, so the ground keeps its approved colours.
        assert!((mean(0) - 0.5).abs() < 0.04, "stains are {}", mean(0));
        assert!((mean(3) - 0.5).abs() < 0.02, "sand is {}", mean(3));
        let cracked = mean(2);
        assert!((0.02..0.2).contains(&cracked), "cracks cover {cracked}");
    }
}
