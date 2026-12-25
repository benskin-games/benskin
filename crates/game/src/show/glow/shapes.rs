//! The pictures of the glows, and the squares and lit glasses that show them.
//!
//! Three pictures lie side by side in one texture: a point of light, a halo without a bright middle,
//! and a lit glass.

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::Glass;

/// Width and height of one picture, in pixels.
const SIZE: u32 = 64;
const PICTURES: u32 = 3;
/// How far a lit glass reaches in its picture, from 0 to 1. The rest is empty, so its edge is smooth.
const GLASS_ENDS: f32 = 0.9;
/// How bright the edge of a lit glass is, beside its middle.
const GLASS_EDGE: f32 = 0.6;
/// How many corners the edge of a lit glass has.
const SIDES: u16 = 16;
/// The rings of a lit glass between its middle and its edge: a glass is round to the front.
const RINGS: [f32; 2] = [0.6, 1.0];

/// A glass with corners reaches this far into them, where 1 is a circle and 1.41 a sharp corner.
const ROUNDED: f32 = 1.28;

/// What a square shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Picture {
    Point = 0,
    Halo = 1,
    Glass = 2,
}

/// How bright a point of light is on the way from its middle, at 0, to its edge, at 1.
pub(super) fn point(away: f32) -> f32 {
    // The glass, the light close around it, and the wide haze.
    let sum =
        (-(away / 0.07).powi(2)).exp() + 0.42 * (-away / 0.13).exp() + 0.2 * (-away / 0.4).exp();
    edge(away) * sum.min(1.0)
}

/// The same for the halo of a lamp whose glass shines by itself.
pub(super) fn halo(away: f32) -> f32 {
    edge(away) * (0.36 * (-(away / 0.24).powi(2)).exp() + 0.2 * (-away / 0.4).exp())
}

fn edge(away: f32) -> f32 {
    (1.0 - away * away).max(0.0).powi(2)
}

/// The same for a lit glass: all of it shines.
fn glass(away: f32) -> f32 {
    let inside = away / GLASS_ENDS;
    let ends = ((1.0 - away) / (1.0 - GLASS_ENDS)).clamp(0.0, 1.0);
    ends * (1.0 - (1.0 - GLASS_EDGE) * (inside * inside).min(1.0))
}

pub(super) fn pictures() -> Image {
    let middle = (SIZE as f32 - 1.0) / 2.0;
    let pixels = (0..PICTURES * SIZE * SIZE).flat_map(|pixel| {
        let (x, y) = (pixel % (PICTURES * SIZE), pixel / (PICTURES * SIZE));
        let away = Vec2::new((x % SIZE) as f32, y as f32).distance(Vec2::splat(middle)) / middle;
        let alpha = [point, halo, glass][(x / SIZE) as usize](away);
        [255, 255, 255, (alpha * 255.0).round() as u8]
    });
    let size = Extent3d { width: PICTURES * SIZE, height: SIZE, depth_or_array_layers: 1 };
    let format = TextureFormat::Rgba8UnormSrgb;
    let usage = RenderAssetUsages::RENDER_WORLD;
    Image::new(size, TextureDimension::D2, pixels.collect(), format, usage)
}

/// Everything that shines now, on the way to one mesh.
#[derive(Default)]
pub(super) struct Shapes {
    positions: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
    uvs: Vec<Vec2>,
    indices: Vec<u32>,
}

impl Shapes {
    pub(super) fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// `on` is the place in the picture, from -1 to 1 both ways.
    fn corner(&mut self, at: Vec3, color: LinearRgba, picture: Picture, on: Vec2) {
        self.positions.push(at);
        self.colors.push(color.to_f32_array());
        let across = picture as u32 as f32 + (on.x + 1.0) / 2.0;
        self.uvs.push(Vec2::new(across / PICTURES as f32, (1.0 - on.y) / 2.0));
    }

    /// A square that faces the camera. The alpha of its colour says how strong it is.
    pub(super) fn square(
        &mut self,
        middle: Vec3,
        half: f32,
        camera: &Transform,
        (color, picture): (LinearRgba, Picture),
    ) {
        let first = self.positions.len() as u32;
        for on in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(Vec2::from) {
            let at = middle + (camera.right() * on.x + camera.up() * on.y) * half;
            self.corner(at, color, picture, on);
        }
        self.indices.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    /// A glass that looks towards the `-z` of its lamp.
    pub(super) fn glass(&mut self, lamp: &Transform, glass: Glass, color: LinearRgba) {
        let first = self.positions.len() as u32;
        let sides = u32::from(SIDES);
        self.corner(lamp.translation, color, Picture::Glass, Vec2::ZERO);
        for ring in RINGS {
            for side in 0..SIDES {
                let on = Vec2::from_angle(TAU * f32::from(side) / f32::from(SIDES)) * ring;
                // Pushed out towards the corners of its square.
                let out = if glass.has_corners { ring / on.abs().max_element() } else { 1.0 };
                let at = (on * out.min(ROUNDED) * glass.half / GLASS_ENDS)
                    .extend(glass.bulge * ring * ring);
                self.corner(*lamp * at, color, Picture::Glass, on);
            }
        }
        for side in 0..sides {
            let (one, next) = (first + 1 + side, first + 1 + (side + 1) % sides);
            self.indices.extend([first, one, next]);
            self.indices.extend([one, one + sides, next, next, one + sides, next + sides]);
        }
    }

    pub(super) fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; self.positions.len()])
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}
