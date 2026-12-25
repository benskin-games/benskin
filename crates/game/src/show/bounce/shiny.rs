//! What smooth things mirror: the sky, the street around, and the ground. New paint, chrome and
//! window glass show it, each in its own way. Earth, wood and cloth do not.
//!
//! The picture has a sharp copy for smooth things and softer ones for rougher things. It costs a
//! frame nothing, because every material looks into such a picture anyway.

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureUsages, TextureViewDescriptor,
        TextureViewDimension,
    },
};

use super::{COMES_BACK, below};
use crate::{
    daylight::STREET_LAMP,
    sky::{LATERITE_DUST, StreetLight},
};

/// Width of each side of the sharpest copy, in pixels. Each softer copy has half of it.
pub(super) const SIDE: u32 = 64;
pub(super) const COPIES: u32 = SIDE.ilog2() + 1;
/// Four numbers of 16 bits for each pixel, so that a lamp can be much brighter than a wall.
pub(super) const FORMAT: TextureFormat = TextureFormat::Rgba16Float;
pub(super) const PIXEL: u32 = 8;
const RENDER_WORLD: RenderAssetUsages = RenderAssetUsages::RENDER_WORLD;
/// How much of the street each copy still shows. What is rough gets only the light of the ground.
const SHOWS: [f32; COPIES as usize] = [1.0, 1.0, 0.75, 0.25, 0.0, 0.0, 0.0];
/// How soft the edges are in the sharpest copy, as a share of the way from the horizon to the top.
const SOFT: f32 = 0.025;
/// So many houses stand around.
const HOUSES: f32 = 19.0;
/// How high they reach above the horizon, on that way.
const ROOFS: (f32, f32) = (0.06, 0.32);
/// How bright their walls are, beside white ground.
const WALLS: f32 = 0.3;
/// So many lamps stand around at night, each this wide and this bright on the screen.
const LAMPS: u32 = 9;
const LAMP_WIDE: f32 = 0.05;
const LAMP: f32 = 3.0;
/// Smaller changes of the light change nothing that anyone sees.
const SEEN: f32 = 0.02;

/// What the picture shows, from the top to the bottom, as shares of the light from the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Around {
    top: Vec3,
    horizon: Vec3,
    walls: Vec3,
    earth: Vec3,
    lamps: Vec3,
}

impl Around {
    pub(super) fn of(street: &StreetLight) -> Self {
        // The light from the ground sets the strength of the whole picture.
        let ground = ground(street);
        Self {
            top: street.sky.to_vec3() / ground,
            horizon: street.horizon.to_vec3() / ground,
            walls: street.level() * WALLS / ground,
            earth: street.level() * LATERITE_DUST.to_linear().to_vec3() / ground,
            lamps: STREET_LAMP.to_linear().to_vec3() * (LAMP * street.lamps / ground),
        }
    }

    pub(super) fn is_near(&self, other: &Self) -> bool {
        let near =
            |one: Vec3, other: Vec3| one.distance(other) <= SEEN * one.length().max(other.length());
        near(self.top, other.top)
            && near(self.horizon, other.horizon)
            && near(self.walls, other.walls)
            && near(self.earth, other.earth)
            && near(self.lamps, other.lamps)
    }

    /// The light that one pixel shows.
    fn light(&self, spot: &Spot) -> Vec3 {
        let sky = self.horizon.lerp(self.top, spot.rise);
        let walls = self.walls * spot.wall;
        let above = walls.lerp(sky, spot.is_sky) + self.lamps * spot.lamps;
        below(spot.up).lerp(self.earth.lerp(above, spot.is_above), spot.shows)
    }

    /// Every pixel, as the graphics chip reads it.
    pub(super) fn paint(&self, spots: &Spots) -> Vec<u8> {
        let numbers = spots.0.iter().flat_map(|spot| self.light(spot).extend(1.0).to_array());
        numbers.flat_map(|number| half(number).to_le_bytes()).collect()
    }
}

/// How bright the ground makes what faces straight down. All light in the picture is a share of it.
pub(super) fn ground(street: &StreetLight) -> f32 {
    (COMES_BACK * street.brightness()).max(1e-4)
}

/// What one pixel of the picture shows. It never changes, only the light does.
struct Spot {
    /// How far up it looks, from -1 to 1.
    up: f32,
    /// How far it is on the way from the horizon to the top.
    rise: f32,
    is_sky: f32,
    /// How bright the wall of the house here is.
    wall: f32,
    is_above: f32,
    /// How much of a lamp is in it.
    lamps: f32,
    /// How much of the street it shows. The rest is light from the ground.
    shows: f32,
}

impl Spot {
    fn new(way: Vec3, copy: u32) -> Self {
        let soft = SOFT * (1 << copy) as f32;
        let (roof, wall) = house(way);
        Self {
            up: way.y,
            rise: way.y.max(0.0).sqrt(),
            is_sky: step(way.y - roof, soft),
            wall,
            is_above: step(way.y, soft),
            lamps: lamps(way, copy),
            shows: SHOWS[copy as usize],
        }
    }
}

/// All pixels: the sides are +x, -x, +y, -y, +z, -z, and each holds all its copies, from the
/// sharpest one.
pub(super) struct Spots(Vec<Spot>);

impl Spots {
    pub(super) fn new() -> Self {
        let spots = (0..6).flat_map(|side| {
            (0..COPIES).flat_map(move |copy| {
                let wide = SIDE >> copy;
                (0..wide * wide).map(move |at| {
                    let place = |step: u32| (step as f32 + 0.5) / wide as f32 * 2.0 - 1.0;
                    Spot::new(direction(side, place(at % wide), place(at / wide)), copy)
                })
            })
        });
        Self(spots.collect())
    }
}

/// Where the pixels of a copy of a side begin, in bytes.
pub(super) fn start_of(side: u32, copy: u32) -> usize {
    let pixels = |copies: u32| (0..copies).map(|copy| (SIDE >> copy).pow(2)).sum::<u32>();
    ((side * pixels(COPIES) + pixels(copy)) * PIXEL) as usize
}

/// The picture with these pixels. The graphics chip draws into it when `is_drawn`.
pub(super) fn picture(pixels: Vec<u8>, is_drawn: bool) -> Image {
    let size = Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 6 };
    let mut image = Image::new_uninit(size, TextureDimension::D2, FORMAT, RENDER_WORLD);
    image.data = Some(pixels);
    image.texture_descriptor.mip_level_count = COPIES;
    if is_drawn {
        image.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT;
    }
    image.texture_view_descriptor =
        Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    image
}

/// How much of a lamp is in this direction. A softer copy spreads the same light further.
fn lamps(way: Vec3, copy: u32) -> f32 {
    let wide = LAMP_WIDE.max(1.5 / (SIDE >> copy) as f32);
    let one = |number: u32| {
        let around = (number as f32 + 0.3 * (number as f32 * 2.4).sin()) / LAMPS as f32 * TAU;
        let up = 0.22 + 0.12 * (number as f32 * 1.7).sin();
        let lamp = Vec3::new(around.cos(), up, around.sin()).normalize();
        1.0 - step(way.distance(lamp) - wide, wide / 2.0)
    };
    (0..LAMPS).map(one).sum::<f32>() * (LAMP_WIDE / wide).powi(2)
}

/// How far up the house in this direction reaches, and how bright its wall is. No two are alike.
fn house(way: Vec3) -> (f32, f32) {
    let number = ((way.z.atan2(way.x) / TAU + 0.5) * HOUSES).floor();
    let (high, bright) = (0.5 + 0.5 * (number * 2.3).sin(), 0.5 + 0.5 * (number * 4.1).sin());
    (ROOFS.0 + (ROOFS.1 - ROOFS.0) * high * high, 0.6 + 0.8 * bright)
}

fn step(above: f32, soft: f32) -> f32 {
    let share = (above / soft / 2.0 + 0.5).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// Where a pixel of a side of a cube looks, from its place on that side: -1 to 1, right and down.
pub(super) fn direction(side: u32, right: f32, down: f32) -> Vec3 {
    let way = match side {
        0 => Vec3::new(1.0, -down, -right),
        1 => Vec3::new(-1.0, -down, right),
        2 => Vec3::new(right, 1.0, down),
        3 => Vec3::new(right, -1.0, -down),
        4 => Vec3::new(right, -down, 1.0),
        _ => Vec3::new(-right, -down, -1.0),
    };
    way.normalize()
}

/// A number from 0 to 65,000 in 16 bits, as graphics chips read it.
fn half(number: f32) -> u16 {
    const SMALLEST: f32 = 6.2e-5;
    if number < SMALLEST {
        return 0;
    }
    ((number.min(65_000.0).to_bits() >> 13) - (112 << 10)) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: Around = Around {
        top: Vec3::Z,
        horizon: Vec3::ONE,
        walls: Vec3::X,
        earth: Vec3::Y,
        lamps: Vec3::ZERO,
    };

    #[test]
    fn smooth_things_mirror_the_sky_and_rough_ones_only_get_light_from_the_ground() {
        assert!(DAY.light(&Spot::new(Vec3::Y, 0)).distance(DAY.top) < 0.01);
        for copy in 4..COPIES {
            for way in [Vec3::Y, Vec3::X, Vec3::NEG_Y] {
                assert_eq!(DAY.light(&Spot::new(way, copy)), below(way.y), "copy {copy}");
            }
        }
    }

    #[test]
    fn a_softer_copy_holds_as_much_light_of_the_lamps() {
        let spots = Spots::new().0;
        let light = |copy: u32| {
            let wide = SIDE >> copy;
            let of_a_side = |side| {
                let start = start_of(side, copy) / PIXEL as usize;
                spots[start..start + (wide * wide) as usize].iter().map(|spot| spot.lamps)
            };
            (0..6).flat_map(of_a_side).sum::<f32>() / (wide * wide) as f32
        };
        let sharp = light(0);
        assert!(sharp > 0.0);
        for copy in 1..4 {
            assert!(
                (light(copy) / sharp - 1.0).abs() < 0.35,
                "copy {copy}: {}",
                light(copy) / sharp
            );
        }
    }

    #[test]
    fn the_sides_meet_without_a_seam() {
        for at in [-0.9, -0.3, 0.0, 0.4, 0.8] {
            assert!(direction(0, -1.0, at).distance(direction(4, 1.0, at)) < 1e-5);
            assert!(direction(1, 1.0, at).distance(direction(4, -1.0, at)) < 1e-5);
            assert!(direction(2, at, 1.0).distance(direction(4, at, -1.0)) < 1e-5);
            assert!(direction(3, at, -1.0).distance(direction(4, at, 1.0)) < 1e-5);
        }
    }

    #[test]
    fn the_picture_holds_every_copy_of_every_side() {
        assert_eq!(DAY.paint(&Spots::new()).len(), start_of(6, 0));
        assert_eq!(start_of(1, 0), start_of(0, COPIES));
    }

    #[test]
    fn numbers_fit_in_sixteen_bits() {
        assert_eq!([0.0, 0.5, 1.0, 2.0].map(half), [0, 0x3800, 0x3c00, 0x4000]);
    }
}
