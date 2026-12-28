//! Squeezes a picture to an eighth of its size on the graphics card, in the format BC1 that every card of a
//! computer reads. Each block of 4 by 4 texels keeps two colours and mixes the others from them.

use bevy::{prelude::*, render::render_resource::TextureFormat};

use crate::work::pause;

/// Only pictures with at least so many texels along each side are squeezed. A smaller one costs little, and shows
/// its texels from closer by. The copies of `afar.rs` never show theirs, and there are many: all are squeezed.
pub(super) const LARGE: u32 = 4_096;
/// Bytes of one texel before.
const TEXEL: usize = 4;
/// Texels along each side of a block.
const SIDE: usize = 4;

/// The same picture with its smaller copies, squeezed. One in another format stays as it is.
pub(super) async fn squeezed(mut image: Image) -> Image {
    if image.texture_descriptor.format != TextureFormat::Rgba8UnormSrgb {
        return image;
    }
    let Some(all) = image.data.take() else { return image };
    let (mut width, mut height) = (image.width() as usize, image.height() as usize);
    let mut small = Vec::with_capacity(all.len() / 8 + 64);
    let mut from = 0;
    for _ in 0..image.texture_descriptor.mip_level_count {
        let texels = &all[from..from + width * height * TEXEL];
        for row in (0..height).step_by(SIDE) {
            pause().await;
            for column in (0..width).step_by(SIDE) {
                small.extend(block(|x, y| {
                    // A copy may be smaller than a block.
                    let at = (row + y).min(height - 1) * width + (column + x).min(width - 1);
                    std::array::from_fn(|channel| f32::from(texels[at * TEXEL + channel]))
                }));
            }
        }
        from += texels.len();
        (width, height) = ((width / 2).max(1), (height / 2).max(1));
    }
    image.data = Some(small);
    image.texture_descriptor.format = TextureFormat::Bc1RgbaUnormSrgb;
    image
}

/// One block: its two colours, then two bits for each texel.
fn block(texel: impl Fn(usize, usize) -> [f32; 3]) -> [u8; 8] {
    let texels: [Vec3; SIDE * SIDE] = std::array::from_fn(|it| texel(it % SIDE, it / SIDE).into());
    let mean = texels.iter().sum::<Vec3>() / texels.len() as f32;
    let along = longest_way(&texels, mean);
    let places = texels.map(|it| (it - mean).dot(along));
    let (low, high) =
        places.iter().fold((0.0_f32, 0.0_f32), |(low, high), &it| (low.min(it), high.max(it)));
    // The outermost texels move a little inwards, so that the mixed ones are closer to most of them.
    let inset = (high - low) / 16.0;
    let ends = [high - inset, low + inset].map(|it| packed(mean + along * it));
    // The first number must be the larger one: otherwise the block has a colour less.
    let (first, second) = (ends[0].max(ends[1]), ends[0].min(ends[1]));
    let mut bits = 0_u32;
    if first != second {
        let (one, other) = (unpacked(first), unpacked(second));
        let mixed = [one, other, one.lerp(other, 1.0 / 3.0), one.lerp(other, 2.0 / 3.0)];
        for (number, texel) in texels.iter().enumerate() {
            let away = mixed.map(|it| it.distance_squared(*texel));
            let nearest = (1..4).fold(0, |best, it| if away[it] < away[best] { it } else { best });
            bits |= (nearest as u32) << (2 * number);
        }
    }
    let [a, b] = first.to_le_bytes();
    let [c, d] = second.to_le_bytes();
    let [e, f, g, h] = bits.to_le_bytes();
    [a, b, c, d, e, f, g, h]
}

/// The way along which the colours of a block differ most.
fn longest_way(texels: &[Vec3], mean: Vec3) -> Vec3 {
    let spread = texels.iter().fold(Mat3::ZERO, |all, texel| {
        let it = *texel - mean;
        all + Mat3::from_cols(it * it.x, it * it.y, it * it.z)
    });
    // A few turns are enough: the light of a texel changes much more than its hue.
    let mut way = Vec3::ONE;
    for _ in 0..4 {
        way = (spread * way).try_normalize().unwrap_or(way);
    }
    way.normalize()
}

/// A colour in 16 bits: 5 of red, 6 of green and 5 of blue.
fn packed(colour: Vec3) -> u16 {
    let part = |it: f32, most: f32| (it.clamp(0.0, 255.0) / 255.0 * most).round() as u16;
    (part(colour.x, 31.0) << 11) | (part(colour.y, 63.0) << 5) | part(colour.z, 31.0)
}

fn unpacked(colour: u16) -> Vec3 {
    let part = |down: u16, most: u16| f32::from((colour >> down) & most) / f32::from(most) * 255.0;
    Vec3::new(part(11, 31), part(5, 63), part(0, 31))
}

#[cfg(test)]
mod tests {
    use bevy::{
        asset::RenderAssetUsages,
        render::render_resource::{Extent3d, TextureDimension},
    };

    use super::{super::mipmaps::with_smaller_copies, *};
    use crate::work::now;

    /// The colours that the graphics card shows for a block.
    fn read(block: [u8; 8]) -> Vec<Vec3> {
        let end = |at: usize| unpacked(u16::from_le_bytes([block[at], block[at + 1]]));
        let (one, other) = (end(0), end(2));
        let mixed = [one, other, one.lerp(other, 1.0 / 3.0), one.lerp(other, 2.0 / 3.0)];
        let bits = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
        (0..16).map(|it| mixed[(bits >> (2 * it)) as usize & 3]).collect()
    }

    #[test]
    fn a_squeezed_block_keeps_its_colours() {
        let rust = |x: usize, y: usize| {
            let light = 0.4 + 0.035 * (x + 4 * y) as f32;
            [180.0 * light, 96.0 * light, 60.0 * light]
        };
        // The darkest and the lightest texel are 112 apart. So the four colours of a block are up to 33 apart, and
        // a texel is 17 from the nearest. The 16 bits of a colour round off up to 4 more.
        let farthest = 17.0 + 4.0;
        for (number, shown) in read(block(rust)).into_iter().enumerate() {
            let right = Vec3::from(rust(number % 4, number / 4));
            assert!(shown.distance(right) < farthest, "{shown} instead of {right}");
        }
    }

    #[test]
    fn a_block_of_one_colour_shows_it() {
        for shown in read(block(|_, _| [120.0, 60.0, 30.0])) {
            assert!(shown.distance(Vec3::new(120.0, 60.0, 30.0)) < 8.0, "{shown}");
        }
    }

    #[test]
    fn a_picture_takes_an_eighth_of_its_size() {
        let size = Extent3d { width: 64, height: 64, depth_or_array_layers: 1 };
        let texel = [90, 50, 20, 255];
        let picture = Image::new_fill(
            size,
            TextureDimension::D2,
            &texel,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        let small = now(squeezed(now(with_smaller_copies(picture))));
        assert_eq!(small.texture_descriptor.format, TextureFormat::Bc1RgbaUnormSrgb);
        assert_eq!(small.texture_descriptor.mip_level_count, 7);
        // Copies smaller than a block still take a whole one.
        let blocks = 16 * 16 + 8 * 8 + 4 * 4 + 2 * 2 + 3;
        assert_eq!(small.data.unwrap().len(), blocks * 8);
    }
}
