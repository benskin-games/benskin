//! How each kind of earth looks: dry, packed and soaked, with its stones and its cracks.
//!
//! `ground.wesl` draws the ground from these numbers, and from a small picture that says how much of
//! each kind lies where. `docs/reference/soils.md` says where the colours come from.

use benskin_sim::{
    relief::Surface,
    soil::{MOST_SOILS, Soil, Soils},
};
use bevy::{image::ImageSamplerDescriptor, prelude::*, render::render_resource::ShaderType};

use crate::ground_look::{byte, image, surface_color};

/// Metres between two texels of the picture that says which earth lies where.
const APART: f32 = 6.0;
/// The light that comes back from the grains of earth in muddy water, whatever their colour.
const MILKY: Vec3 = Vec3::new(0.34, 0.26, 0.17);

/// The look of one kind of earth. `ground.wesl` reads it: the last number of each colour is a share
/// from 0 to 1 of something else.
#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Look {
    /// The colour of loose, dry earth, then how many pebbles lie in it.
    pub(crate) loose: Vec4,
    /// The colour of packed, dry earth, then how many stones as large as a fist lie in it.
    pub(crate) firm: Vec4,
    /// The colour of soaked earth, then how much the dry earth cracks.
    pub(crate) mud: Vec4,
    /// The colour of its stones or spots, then how soft it is: 1 for sand that blows.
    pub(crate) stone: Vec4,
    /// The share of the rain that it drinks, then nothing.
    pub(crate) rain: Vec4,
}

/// A colour with a share in place of its alpha.
fn with(color: Color, share: f32) -> Vec4 {
    color.to_linear().to_vec3().extend(share)
}

/// How a kind of earth looks.
pub(crate) fn look(soil: Soil) -> Look {
    let rgb = Color::srgb_u8;
    let rain = Vec4::X * soil.drinks();
    match soil {
        Soil::Laterite => Look {
            loose: with(surface_color(Surface::Dust), 1.0),
            firm: with(surface_color(Surface::RedEarth), 0.15),
            mud: with(surface_color(Surface::WetEarth), 0.05),
            stone: with(rgb(0x73, 0x35, 0x29), 0.2),
            rain,
        },
        Soil::RedClay => Look {
            loose: with(rgb(0xb3, 0x65, 0x3d), 0.15),
            firm: with(rgb(0x9a, 0x48, 0x32), 0.05),
            mud: with(rgb(0x71, 0x38, 0x20), 0.35),
            stone: with(rgb(0xb7, 0x62, 0x48), 0.1),
            rain,
        },
        Soil::ValleyClay => Look {
            loose: with(rgb(0xa7, 0x90, 0x72), 0.3),
            firm: with(rgb(0x87, 0x77, 0x64), 0.0),
            mud: with(rgb(0x4f, 0x46, 0x3e), 0.6),
            stone: with(rgb(0x8c, 0x51, 0x36), 0.1),
            rain,
        },
        Soil::CoastSand => Look {
            loose: with(rgb(0xac, 0x8f, 0x67), 0.1),
            firm: with(rgb(0x9b, 0x72, 0x36), 0.0),
            mud: with(rgb(0x59, 0x44, 0x2c), 0.0),
            stone: with(rgb(0xd6, 0xc6, 0xaf), 0.8),
            rain,
        },
        Soil::Volcanic => Look {
            loose: with(rgb(0x6e, 0x5d, 0x4b), 0.8),
            firm: with(rgb(0x54, 0x45, 0x35), 1.0),
            mud: with(rgb(0x37, 0x30, 0x29), 0.0),
            stone: with(rgb(0x68, 0x5f, 0x55), 0.1),
            rain,
        },
        Soil::BlackEarth => Look {
            loose: with(rgb(0x3f, 0x3a, 0x36), 0.7),
            firm: with(rgb(0x2c, 0x28, 0x26), 0.6),
            mud: with(rgb(0x17, 0x15, 0x14), 0.0),
            stone: with(rgb(0x4a, 0x46, 0x43), 0.15),
            rain,
        },
        Soil::PaleSand => Look {
            loose: with(rgb(0xc2, 0xaa, 0x8b), 0.05),
            firm: with(rgb(0xa7, 0x90, 0x72), 0.0),
            mud: with(rgb(0x73, 0x5c, 0x41), 0.0),
            stone: with(rgb(0xac, 0x8f, 0x67), 1.0),
            rain,
        },
        Soil::CrackedClay => Look {
            loose: with(rgb(0x9b, 0x92, 0x88), 0.1),
            firm: with(rgb(0x81, 0x78, 0x6f), 0.0),
            mud: with(rgb(0x4f, 0x46, 0x3e), 1.0),
            stone: with(rgb(0xd6, 0xc6, 0xaf), 0.0),
            rain,
        },
    }
}

/// The looks of the kinds of earth of a map, in the order of the shares in [`spread`].
pub(crate) fn looks(soils: &Soils) -> [Look; MOST_SOILS] {
    let kinds = soils.kinds();
    std::array::from_fn(|at| kinds.get(at).map_or_else(Look::default, |&soil| look(soil)))
}

/// One colour of the kinds of earth that mix here.
fn mixed(soils: &Soils, at: Vec2, color: impl Fn(Look) -> Vec4) -> Vec3 {
    let looks = looks(soils).into_iter().zip(soils.shares(at.x, at.y));
    looks.map(|(look, share)| color(look).truncate() * share).sum()
}

/// The colour of the dust that rises here.
pub(crate) fn dust(soils: &Soils, at: Vec2) -> Color {
    LinearRgba::from_vec3(mixed(soils, at, |look| look.loose)).into()
}

/// The colour of the soaked earth here.
pub(crate) fn mud(soils: &Soils, at: Vec2) -> Vec3 {
    mixed(soils, at, |look| look.mud)
}

/// The colour of muddy water that flies through the air here, on a white day.
pub(crate) fn muddy_water(soils: &Soils, at: Vec2) -> Color {
    LinearRgba::from_vec3(mud(soils, at) + MILKY).into()
}

/// A picture of how much of each kind of earth lies where. It covers the same metres as a cover
/// whose first texel is at `from` and that has `size` texels, one for each metre.
pub(crate) fn spread(soils: &Soils, from: Vec2, size: Vec2) -> Image {
    let texels = (size / APART).ceil().max(Vec2::ONE);
    let mut data = Vec::with_capacity((texels.x * texels.y) as usize * 4);
    for row in 0..texels.y as usize {
        for column in 0..texels.x as usize {
            let part = (Vec2::new(column as f32, row as f32) + 0.5) / texels;
            let place = from - 0.5 + part * size;
            data.extend(soils.shares(place.x, place.y).map(byte));
        }
    }
    let side = (texels.x as usize, texels.y as usize);
    image(side, data, 1, ImageSamplerDescriptor::linear())
}

#[cfg(test)]
mod tests {
    use super::*;
    use benskin_sim::map::Area;

    /// How bright a colour is to the eye.
    fn light(color: Vec4) -> f32 {
        color.truncate().dot(Vec3::new(0.2126, 0.7152, 0.0722))
    }

    #[test]
    fn earth_is_darker_when_packed_and_darkest_when_soaked() {
        for soil in Soil::ALL {
            let look = look(soil);
            assert!(light(look.loose) > light(look.firm), "{soil:?}");
            assert!(light(look.firm) > 1.25 * light(look.mud), "{soil:?}");
        }
    }

    #[test]
    fn each_soil_can_be_told_from_the_others() {
        for (at, &one) in Soil::ALL.iter().enumerate() {
            for &other in &Soil::ALL[at + 1..] {
                let (a, b) = (look(one), look(other));
                let shares =
                    |look: Look| Vec4::new(look.loose.w, look.firm.w, look.mud.w, look.stone.w);
                let color = |look: Look| (look.loose + look.firm).truncate().map(f32::sqrt);
                let apart = color(a).distance(color(b)) + 0.2 * shares(a).distance(shares(b));
                assert!(apart > 0.12, "{one:?} looks like {other:?}: {apart}");
            }
        }
    }

    #[test]
    fn the_picture_says_which_earth_lies_where() {
        let area = |low: f32, high: f32| Area { low: (low, 0.0), high: (high, 120.0) };
        let soils =
            Soils::new([(area(0.0, 60.0), Soil::PaleSand), (area(60.0, 120.0), Soil::Volcanic)]);
        let picture = spread(&soils, Vec2::ZERO, Vec2::splat(121.0));
        let data = picture.data.unwrap();
        let wide = (121.0_f32 / APART).ceil() as usize;
        assert_eq!(data[..4], [255, 0, 0, 0]);
        assert_eq!(data[(wide - 1) * 4..wide * 4], [0, 255, 0, 0]);
        let pale = look(Soil::PaleSand).loose.truncate();
        assert_eq!(dust(&soils, Vec2::ZERO).to_linear().to_vec3(), pale);
        assert_eq!(looks(&soils)[..2], [look(Soil::PaleSand), look(Soil::Volcanic)]);
    }
}
