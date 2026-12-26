//! A chip may take no picture as wide as a map with the ground behind its gates. Old phones stop at
//! 2,048 texels.

use bevy::{prelude::*, render::render_resource::TextureFormat};

use crate::work;

/// Bytes of a texel.
const BYTES: usize = 4;

/// Makes each side of the picture as short as this chip needs it. It still shows the same place, with a
/// little more than a metre between two texels. A picture that fits stays as it is.
pub(super) fn fit(image: &mut Image, most: u32) {
    debug_assert_eq!(image.texture_descriptor.format, TextureFormat::Rgba8Unorm);
    let size = image.texture_descriptor.size;
    let (width, height) = (size.width.min(most), size.height.min(most));
    if (width, height) == (size.width, size.height) {
        return;
    }
    let Some(data) = image.data.take() else { return };
    let across = steps(size.width, width);
    let down = steps(size.height, height);
    let row = size.width as usize * BYTES;
    let layers = data.chunks_exact(row * size.height as usize);
    let rows: Vec<_> =
        layers.flat_map(|layer| down.iter().map(move |step| (layer, step))).collect();
    let made = work::on_all_cores(&rows, |(layer, down)| {
        let [upper, lower] = [down.one, down.other].map(|at| &layer[at * row..][..row]);
        let texels = across.iter().flat_map(|step| {
            let texel = |row: &[u8], channel: usize| {
                let [one, other] = [step.one, step.other].map(|at| row[at * BYTES + channel]);
                f32::from(one).lerp(f32::from(other), step.share)
            };
            std::array::from_fn::<_, BYTES, _>(|channel| {
                texel(upper, channel).lerp(texel(lower, channel), down.share).round() as u8
            })
        });
        texels.collect::<Vec<_>>()
    });
    image.data = Some(made.concat());
    (image.texture_descriptor.size.width, image.texture_descriptor.size.height) = (width, height);
}

/// A texel lies between these two of the larger picture, and so far on the way to the second one.
struct Step {
    one: usize,
    other: usize,
    share: f32,
}

/// Where the texels of the smaller side lie on the larger one.
fn steps(from: u32, to: u32) -> Vec<Step> {
    let apart = from as f32 / to as f32;
    let last = from as usize - 1;
    let step = |texel: u32| {
        let at = ((texel as f32 + 0.5) * apart - 0.5).max(0.0);
        let one = (at as usize).min(last);
        Step { one, other: (one + 1).min(last), share: at.fract() }
    };
    (0..to).map(step).collect()
}

#[cfg(test)]
mod tests {
    use bevy::image::ImageSamplerDescriptor;

    use super::*;
    use crate::ground_look::image;

    /// Two layers: the first one rises to the right, the second one down.
    fn slope(width: usize, height: usize) -> Image {
        let texel = |value: usize| [value as u8, 0, 7, 255];
        let first = (0..height).flat_map(|_| (0..width).flat_map(texel));
        let second = (0..height).flat_map(|row| (0..width).flat_map(move |_| texel(row)));
        let data = first.chain(second).collect();
        let mut image = image((width, height), data, 1, ImageSamplerDescriptor::linear());
        image.texture_descriptor.size.depth_or_array_layers = 2;
        image
    }

    #[test]
    fn a_picture_that_fits_stays_as_it_is() {
        let mut image = slope(200, 150);
        fit(&mut image, 200);
        assert_eq!(image.data, slope(200, 150).data);
    }

    #[test]
    fn a_picture_that_is_too_wide_shows_the_same_at_the_same_place() {
        let mut image = slope(240, 150);
        fit(&mut image, 200);
        let size = image.texture_descriptor.size;
        assert_eq!((size.width, size.height, size.depth_or_array_layers), (200, 150, 2));
        let data = image.data.unwrap();
        assert_eq!(data.len(), 200 * 150 * 2 * BYTES);
        let texel = |layer: usize, row: usize, column: usize| {
            &data[((layer * 150 + row) * 200 + column) * BYTES..][..BYTES]
        };
        for column in [0, 50, 100, 199] {
            let there = (column as f32 + 0.5) * 1.2 - 0.5;
            let first = texel(0, 70, column);
            assert!((f32::from(first[0]) - there).abs() <= 0.51, "{first:?} at {there}");
            assert_eq!(first[1..], [0, 7, 255]);
            assert_eq!(texel(1, 70, column), [70, 0, 7, 255]);
        }
    }
}
