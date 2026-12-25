//! The picture that every cloud is made of. The processor paints it once, at the start.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

/// Width and height, in pixels. It is a power of two, so that each smaller copy halves it.
const SIDE: usize = 256;

/// The picture repeats without a seam. In each pixel: round clouds in red, their fine edges in
/// green, thin streaks in blue, and wide patches in alpha.
///
/// In red and alpha, each value covers the same share of the picture. A cloud that starts at a value
/// of 0.7 so covers 30% of the sky.
pub(super) fn picture() -> Image {
    let parts = [level(round), level(torn), level(streaks), level(patches)];
    let mut pixels: Vec<[f32; 4]> =
        (0..SIDE * SIDE).map(|at| std::array::from_fn(|part| parts[part][at])).collect();
    let mut data = Vec::new();
    let mut side = SIDE;
    let mut copies = 0;
    loop {
        data.extend(pixels.iter().flatten().map(|value| (value * 255.0).round() as u8));
        copies += 1;
        if side == 1 {
            break;
        }
        pixels = halved(&pixels, side);
        side /= 2;
    }
    let size = Extent3d { width: SIDE as u32, height: SIDE as u32, depth_or_array_layers: 1 };
    let mut image = Image::new_uninit(
        size,
        TextureDimension::D2,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = copies;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

fn halved(pixels: &[[f32; 4]], side: usize) -> Vec<[f32; 4]> {
    let half = side / 2;
    let mean = |x: usize, y: usize| {
        let at = |right: usize, down: usize| pixels[(2 * y + down) * side + 2 * x + right];
        std::array::from_fn(|part| {
            (at(0, 0)[part] + at(1, 0)[part] + at(0, 1)[part] + at(1, 1)[part]) / 4.0
        })
    };
    (0..half * half).map(|at| mean(at % half, at / half)).collect()
}

/// One part of the picture, where each value from 0 to 1 is as common as any other.
fn level(paint: fn(Vec2) -> f32) -> Vec<f32> {
    let place = |at: usize| Vec2::new((at % SIDE) as f32, (at / SIDE) as f32) / SIDE as f32;
    let raw: Vec<f32> = (0..SIDE * SIDE).map(|at| paint(place(at))).collect();
    let mut order: Vec<usize> = (0..raw.len()).collect();
    order.sort_unstable_by(|a, b| raw[*a].total_cmp(&raw[*b]));
    let mut even = vec![0.0; raw.len()];
    for (rank, at) in order.into_iter().enumerate() {
        even[at] = rank as f32 / raw.len() as f32;
    }
    even
}

/// Heaps of balls, large and small, that lie together in larger heaps.
fn round(at: Vec2) -> f32 {
    let bent = at + 0.012 * Vec2::new(smooth(at, 16, 1), smooth(at, 16, 2));
    let heaps = 0.6 * smooth(at, 5, 3) + 0.4 * smooth(at, 9, 4);
    let balls = 0.5 * ball(bent, 8, 5) + 0.3 * ball(bent, 17, 6) + 0.2 * ball(bent, 35, 7);
    0.62 * heaps + 0.38 * balls
}

/// Small holes in the edge of a cloud.
fn torn(at: Vec2) -> f32 {
    let holes = 0.55 * ball(at, 12, 8) + 0.3 * ball(at, 25, 9) + 0.15 * ball(at, 51, 10);
    1.0 - holes
}

/// Long hairs of ice, bent by the wind.
fn streaks(at: Vec2) -> f32 {
    let bent = at + 0.07 * Vec2::new(smooth(at, 3, 11), smooth(at, 3, 12));
    let hair = |cells: Vec2, seed| 1.0 - (2.0 * lattice(bent, cells, seed) - 1.0).abs();
    0.5 * hair(Vec2::new(3.0, 14.0), 13)
        + 0.3 * hair(Vec2::new(6.0, 31.0), 14)
        + 0.2 * hair(Vec2::new(11.0, 63.0), 15)
}

fn patches(at: Vec2) -> f32 {
    0.55 * smooth(at, 4, 16) + 0.3 * smooth(at, 9, 17) + 0.15 * smooth(at, 19, 18)
}

/// A number from 0 to 1 for each corner of a grid.
fn dice(x: i32, y: i32, seed: u32) -> f32 {
    let mut mixed = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ seed.wrapping_mul(0xC2B2_AE3D);
    mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x2C1B_3C6D);
    mixed = (mixed ^ (mixed >> 12)).wrapping_mul(0x297A_2D39);
    ((mixed ^ (mixed >> 15)) & 0xFFFF) as f32 / 65_535.0
}

fn smooth(at: Vec2, cells: i32, seed: u32) -> f32 {
    lattice(at, Vec2::splat(cells as f32), seed)
}

/// Soft hills between the numbers of a grid with this many cells along each side.
fn lattice(at: Vec2, cells: Vec2, seed: u32) -> f32 {
    let place = at * cells;
    let cell = place.floor();
    let part = place - cell;
    let ease = part * part * (3.0 - 2.0 * part);
    let corner = |x: f32, y: f32| {
        let wrapped = (cell + Vec2::new(x, y)).rem_euclid(cells);
        dice(wrapped.x as i32, wrapped.y as i32, seed)
    };
    let near = corner(0.0, 0.0).lerp(corner(1.0, 0.0), ease.x);
    let far = corner(0.0, 1.0).lerp(corner(1.0, 1.0), ease.x);
    near.lerp(far, ease.y)
}

/// One ball in each cell: 1 in the middle of a ball, and 0 far from all of them.
fn ball(at: Vec2, cells: i32, seed: u32) -> f32 {
    let place = at * cells as f32;
    let cell = place.floor().as_ivec2();
    let mut nearest = f32::MAX;
    for down in -1..=1 {
        for right in -1..=1 {
            let next = cell + IVec2::new(right, down);
            let wrapped = next.rem_euclid(IVec2::splat(cells));
            let middle =
                Vec2::new(dice(wrapped.x, wrapped.y, seed), dice(wrapped.x, wrapped.y, seed + 100));
            nearest = nearest.min(place.distance_squared(next.as_vec2() + middle));
        }
    }
    1.0 - nearest.sqrt().min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The largest copy of the picture.
    fn pixels() -> Vec<u8> {
        picture().data.unwrap()[..SIDE * SIDE * 4].to_vec()
    }

    #[test]
    fn a_value_covers_the_share_of_the_sky_that_it_says() {
        let pixels = pixels();
        for part in 0..4 {
            let above = pixels.iter().skip(part).step_by(4).filter(|value| **value > 178).count();
            let share = above as f32 / (SIDE * SIDE) as f32;
            assert!((share - 0.3).abs() < 0.01, "part {part}: {share}");
        }
    }

    #[test]
    fn the_picture_repeats_without_a_seam() {
        for paint in [round, torn, streaks, patches] {
            for step in 0..64u8 {
                let along = f32::from(step) / 64.0;
                for (one, other) in [
                    (Vec2::new(0.0, along), Vec2::new(1.0, along)),
                    (Vec2::new(along, 0.0), Vec2::new(along, 1.0)),
                ] {
                    assert!((paint(one) - paint(other)).abs() < 1e-3, "at {one}");
                }
            }
        }
    }

    #[test]
    fn it_has_a_smaller_copy_for_every_distance() {
        let picture = picture();
        let pixels: usize = (0..=8).map(|copy| (SIDE >> copy).pow(2)).sum();
        assert_eq!(picture.texture_descriptor.mip_level_count, 9);
        assert_eq!(picture.data.unwrap().len(), pixels * 4);
    }
}
