//! The triangles of the grass, the weeds and the stones of one square.

use std::f32::consts::TAU;

use benskin_sim::{
    map::Area,
    relief::{Relief, Surface},
    verge::Verge,
};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{Growth, Kind, Square, area_of};
use crate::{
    flora::{Cell, Net, Solid},
    ground_look::{GRASS, surface_color},
    view::SeenGround,
};

/// Below this thickness of the grass, nothing stands on it.
const GROWS_FROM: f32 = 0.25;
/// How many of the places without grass have a stone: one in this many.
const STONES: f32 = 14.0;
/// The lowest and the highest blades of a lawn, in metres.
const MOWN: (f32, f32) = (0.12, 0.27);
/// Where the leaves are dry, their colour goes this much towards that of straw.
const DRIEST: f32 = 0.75;
/// Tufts of a lawn are not made for places that are further apart than this, in metres.
const WIDEST: f32 = 0.6;
/// How wide a tuft of a lawn is that stands alone, as a share of its height.
const ALONE: f32 = 1.5;
/// How deep the foot of a tuft is in the ground, in metres.
const SINKS: f32 = 0.02;
const STRAW: Color = Color::srgb_u8(0x9c, 0x98, 0x4e);

/// The triangles of a square of plants.
#[derive(Default)]
pub(super) struct Plants {
    corners: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
    places: Vec<[f32; 2]>,
    /// How far the wind moves each corner, in metres, and when.
    sway: Vec<[f32; 2]>,
    pub(super) triangles: Vec<[u32; 3]>,
}

impl Plants {
    pub(super) fn grow(
        &mut self,
        relief: &Relief,
        seen: &SeenGround,
        (verge, solid): (&Verge, &Solid),
        ground: &[Area],
        (net, (layer, column, row)): (Net, Square),
        growth: Growth,
    ) {
        let place = u64::from(column.cast_unsigned()) << 32 | u64::from(row.cast_unsigned());
        let seed = place ^ (layer as u64) << 24;
        let mut rng = fastrand::Rng::with_seed(seed);
        let area = area_of(growth, (layer, column, row));
        let (middle_x, middle_z) = area.middle();
        let count = (growth.square / growth.apart) as u16;
        for place in 0..count * count {
            let mut along =
                |step: u16, from: f32| from + (f32::from(step) + rng.f32()) * growth.apart;
            let at = Vec2::new(along(place % count, area.low.0), along(place / count, area.low.1));
            let (x, z) = net.back(at).into();
            if !ground.iter().any(|it| it.contains(x, z)) {
                continue;
            }
            if !solid.has_room(x, z) || verge.is_mown(x, z) {
                continue;
            }
            let thick = verge.grass(x, z);
            let foot = || Vec3::new(at.x - middle_x, seen.height(x, z), at.y - middle_z);
            if thick < GROWS_FROM {
                if growth.kind == Kind::Rich
                    && rng.f32() * STONES < 1.0
                    && is_beside_a_road(relief, x, z)
                {
                    self.stone(foot(), &mut rng);
                }
            } else if verge.tended(x, z) > 0.5 {
                self.lawn(foot(), growth, &mut rng);
            } else if growth.kind == Kind::Turf {
                self.turf(foot(), thick, growth, &mut rng);
            } else if rng.f32() < 0.35 + 0.65 * thick {
                self.tuft(foot(), thick, growth, &mut rng);
            }
        }
    }

    fn corner(&mut self, at: Vec3, color: LinearRgba, place: [f32; 2], sway: [f32; 2]) -> u32 {
        self.corners.push(at);
        self.colors.push(color.with_alpha(1.0).to_f32_array());
        self.places.push(place);
        self.sway.push(sway);
        self.corners.len() as u32 - 1
    }

    /// Pictures of grass that open to all sides. The thicker the grass around it, the higher.
    pub(super) fn tuft(&mut self, foot: Vec3, thick: f32, growth: Growth, rng: &mut fastrand::Rng) {
        let kind = rng.f32();
        let is_rich = growth.kind == Kind::Rich;
        // Its height and its width, in metres.
        let (cell, high, wide) = if kind < 0.07 * thick {
            (Cell::Ears, 0.95, 0.85)
        } else if is_rich && kind > 0.94 {
            (Cell::Flowers, 0.38, 0.5)
        } else if is_rich && kind > 0.86 {
            (Cell::Weed, 0.3, 0.55)
        } else if is_rich && kind > 0.3 {
            (Cell::Lawn, 0.18 + 0.16 * thick, 0.45 + 0.2 * thick)
        } else {
            (Cell::Grass, 0.2 + 0.24 * thick, 0.6 + 0.25 * thick)
        };
        let size = 0.75 + 0.5 * rng.f32();
        // A light level has few tufts, so each one hides more ground.
        let size = Vec2::new(if is_rich { wide } else { wide * 1.35 }, high) * size;
        // The picture of ears and that of flowers have colours of their own.
        let dries = if matches!(cell, Cell::Grass | Cell::Lawn) { DRIEST } else { 0.0 };
        let dry = dries * rng.f32() * rng.f32();
        let color = LinearRgba::WHITE.mix(&dried(), dry) * (0.85 + 0.35 * rng.f32());
        // The low ones lie more, the high ones and the flowers stand.
        let (leans, count) = match cell {
            Cell::Lawn => ((0.35, 0.9), growth.pictures),
            _ if is_rich => ((0.4, 0.8), 3),
            _ => ((0.3, 0.7), growth.pictures),
        };
        self.tufts(foot, (cell, size), color, leans, count, rng);
    }

    /// One place of the turf. Low and high places are next to each other, as in grass that nobody
    /// cuts.
    pub(super) fn turf(&mut self, foot: Vec3, thick: f32, growth: Growth, rng: &mut fastrand::Rng) {
        let high = (0.13 + 0.25 * thick) * (0.6 + 0.8 * rng.f32() * rng.f32().sqrt());
        let wide = growth.apart * (1.0 + 0.8 * thick + 0.6 * rng.f32());
        // A short tuft is a small one, or it would be a strip on the bare earth at the edge.
        let size = Vec2::new(wide.min(2.4 * high), high);
        // The sun dries thin grass first.
        let dry = 0.75 * rng.f32() * (0.25 * rng.f32() + 0.75 * (1.0 - thick)).max(0.0);
        let color = LinearRgba::WHITE.mix(&dried(), dry) * (0.8 + 0.4 * rng.f32());
        self.tufts(foot, (Cell::Lawn, size), color, (0.3, 0.85), growth.pictures, rng);
    }

    /// One place of a lawn: gardeners water it and cut it, so it is green and thick. Its blades differ
    /// in height and in shade, or it would look like a carpet.
    pub(super) fn lawn(&mut self, foot: Vec3, growth: Growth, rng: &mut fastrand::Rng) {
        let (low, high) = MOWN;
        let tall = rng.f32();
        // On a light level the next one is far away: a tuft that reaches it would be a long line.
        let wide = growth.apart.min(WIDEST) * (1.4 + 0.6 * rng.f32());
        let high = low + (high - low) * tall;
        // One that stands alone is as wide as high, or a rider would see a dark line on the green.
        let is_alone = growth.kind == Kind::Plain;
        let size = Vec2::new(if is_alone { wide.min(ALONE * high) } else { wide }, high);
        // Little light reaches the short blades between the tall ones.
        let shade = if is_alone { 1.0 } else { 0.72 + 0.4 * tall };
        let color = LinearRgba::WHITE * (shade + 0.16 * rng.f32());
        self.tufts(foot, (Cell::Lawn, size), color, (0.3, 0.8), growth.pictures, rng);
    }

    /// Tufts that lean out to all sides, each from a foot of its own. No two of them cross, so that nobody
    /// sees a cross from above.
    fn tufts(
        &mut self,
        middle: Vec3,
        (cell, size): (Cell, Vec2),
        color: LinearRgba,
        (upright, flat): (f32, f32),
        count: u8,
        rng: &mut fastrand::Rng,
    ) {
        let (first, when) = (rng.f32() * TAU, rng.f32());
        for number in 0..count {
            let turn = first + (f32::from(number) + 0.6 * rng.f32()) * TAU / f32::from(count);
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let aside = Vec3::new(-out.z, 0.0, out.x) * size.x;
            let foot = middle + out * size.x * 0.12 * rng.f32() + aside * 0.4 * (rng.f32() - 0.5);
            let leans = upright + (flat - upright) * rng.f32();
            let tip = foot
                + (Vec3::Y * (1.0 - 0.3 * leans) + out * leans) * size.y * (0.8 + 0.4 * rng.f32());
            let foot = foot - Vec3::Y * SINKS;
            let mut corner = |at: Vec3, across: f32, up: f32| {
                let sway = [0.16 * size.y * up, when];
                let at = at + aside * (across - 0.5);
                self.corner(at, color * (0.5 + 0.62 * up), cell.place(across, up), sway)
            };
            let [a, b] = [corner(foot, 0.0, 0.0), corner(foot, 1.0, 0.0)];
            let [c, d] = [corner(tip, 1.0, 1.0), corner(tip, 0.0, 1.0)];
            self.triangles.extend([[a, b, c], [a, c, d]]);
        }
    }

    /// A small pyramid, half in the ground.
    fn stone(&mut self, foot: Vec3, rng: &mut fastrand::Rng) {
        let size = 0.05 + 0.11 * rng.f32() * rng.f32();
        let color = surface_color(Surface::RedEarth)
            .to_linear()
            .mix(&LinearRgba::rgb(0.38, 0.33, 0.28), 0.4 + 0.6 * rng.f32());
        let turn = Quat::from_rotation_y(rng.f32() * TAU);
        let top = foot + turn * Vec3::new(0.2, 0.75, 0.1) * size;
        let base = [(1.0, 0.0), (0.0, 0.8), (-1.1, 0.0), (0.0, -0.9)]
            .map(|(x, z)| foot + turn * Vec3::new(x, -0.1, z) * size);
        for (side, shade) in [(0, 1.05), (1, 0.8), (2, 0.6), (3, 0.9)] {
            // The picture of pale bark is not white.
            let color = color * shade * 1.7;
            let corners =
                [(base[side], 0.0, 0.0), (base[(side + 1) % 4], 1.0, 0.0), (top, 0.5, 1.0)];
            let corners = corners.map(|(at, across, up)| {
                self.corner(at, color, Cell::PaleBark.place(across, up), [0.0; 2])
            });
            self.triangles.push(corners);
        }
    }

    pub(super) fn mesh(self) -> Option<Mesh> {
        if self.triangles.is_empty() {
            return None;
        }
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; self.corners.len()])
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.places)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.sway)
            .with_inserted_indices(Indices::U32(self.triangles.into_flattened()));
        Some(mesh)
    }
}

/// What turns the picture of green grass into dry grass, when it is multiplied with it.
fn dried() -> LinearRgba {
    let (straw, green) = (STRAW.to_linear(), GRASS.to_linear());
    LinearRgba::rgb(straw.red / green.red, straw.green / green.green, straw.blue / green.blue)
}

/// Whether stones that wheels threw aside lie here.
fn is_beside_a_road(relief: &Relief, x: f32, z: f32) -> bool {
    let cover = relief.cover(x, z);
    cover.asphalt < 0.0 && (4.6..7.0).contains(&cover.across)
}
