//! The triangles of the grass, the weeds and the stones of one square.

use std::f32::consts::{PI, TAU};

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

    /// Pictures of grass that cross each other. The thicker the grass around it, the higher.
    fn tuft(&mut self, foot: Vec3, thick: f32, growth: Growth, rng: &mut fastrand::Rng) {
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
            // Wider than the way to the next one, so that together they cover the ground.
            (Cell::Lawn, 0.12 + 0.14 * thick, 1.5 * growth.apart)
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
        if cell == Cell::Lawn || !is_rich {
            self.pictures(foot, (cell, size), color, 0.15, growth.pictures, rng);
        } else {
            self.cone(foot, (cell, size), color, rng);
        }
    }

    /// One place of the turf. Low and high places are next to each other, as in grass that nobody
    /// cuts.
    fn turf(&mut self, foot: Vec3, thick: f32, growth: Growth, rng: &mut fastrand::Rng) {
        let high = (0.13 + 0.25 * thick) * (0.6 + 0.8 * rng.f32() * rng.f32().sqrt());
        let size = Vec2::new(growth.apart * (0.8 + 0.8 * thick + 0.6 * rng.f32()), high);
        // The sun dries thin grass first.
        let dry = 0.75 * rng.f32() * (0.25 * rng.f32() + 0.75 * (1.0 - thick)).max(0.0);
        let color = LinearRgba::WHITE.mix(&dried(), dry) * (0.8 + 0.4 * rng.f32());
        self.pictures(foot, (Cell::Lawn, size), color, 0.8, growth.pictures, rng);
    }

    /// One place of a lawn: gardeners water it and cut it, so it is green and thick. Its blades differ
    /// in height and in shade, or it would look like a carpet.
    fn lawn(&mut self, foot: Vec3, growth: Growth, rng: &mut fastrand::Rng) {
        let (low, high) = MOWN;
        let tall = rng.f32();
        let size = Vec2::new(growth.apart * (1.1 + 0.6 * rng.f32()), low + (high - low) * tall);
        // Little light reaches the short blades between the tall ones.
        let color = LinearRgba::WHITE * (0.72 + 0.4 * tall + 0.16 * rng.f32());
        self.pictures(foot, (Cell::Lawn, size), color, 0.7, growth.pictures, rng);
    }

    /// Pictures that open outwards from one foot to all sides, so that it is as full from above.
    fn cone(
        &mut self,
        foot: Vec3,
        (cell, size): (Cell, Vec2),
        color: LinearRgba,
        rng: &mut fastrand::Rng,
    ) {
        const PICTURES: u8 = 3;
        let (first, when) = (rng.f32() * TAU, rng.f32());
        for picture in 0..PICTURES {
            let turn = first + (f32::from(picture) + 0.5 * rng.f32()) * TAU / f32::from(PICTURES);
            let (out, aside) =
                (Vec3::new(turn.cos(), 0.0, turn.sin()), Vec3::new(-turn.sin(), 0.0, turn.cos()));
            let aside = aside * size.x / 2.0;
            let tip = foot + (Vec3::Y * 0.85 + out * (0.4 + 0.4 * rng.f32())) * size.y;
            let foot = foot - Vec3::Y * 0.04;
            let mut corner = |at: Vec3, across: f32, up: f32| {
                let sway = [0.16 * size.y * up, when];
                self.corner(at, color * (0.5 + 0.62 * up), cell.place(across, up), sway)
            };
            let [a, b] =
                [corner(foot - aside * 0.35, 0.0, 0.0), corner(foot + aside * 0.35, 1.0, 0.0)];
            let [c, d] = [corner(tip + aside, 1.0, 1.0), corner(tip - aside, 0.0, 1.0)];
            self.triangles.extend([[a, b, c], [a, c, d]]);
        }
    }

    /// Flat pictures around one foot. Their upper edge leans out by up to `leans` times their height.
    fn pictures(
        &mut self,
        foot: Vec3,
        (cell, size): (Cell, Vec2),
        color: LinearRgba,
        leans: f32,
        count: u8,
        rng: &mut fastrand::Rng,
    ) {
        // The lower edge of short grass is ragged, and the ground must not cut it straight.
        let sinks = if cell == Cell::Lawn { 0.005 } else { 0.04 };
        let (first, when) = (rng.f32() * TAU, rng.f32());
        for picture in 0..count {
            let turn = first + PI * f32::from(picture) / f32::from(count);
            let way = Vec3::new(turn.cos(), 0.0, turn.sin());
            let aside = way * size.x / 2.0;
            let over = Vec3::new(-way.z, 0.0, way.x) * size.y * leans * (rng.f32() * 2.0 - 1.0);
            let (low, top) = (foot - Vec3::Y * sinks, foot + Vec3::Y * size.y + over);
            let mut corner = |at: Vec3, across: f32, up: f32| {
                let sway = [0.16 * size.y * up, when];
                self.corner(at, color * (0.5 + 0.62 * up), cell.place(across, up), sway)
            };
            let [a, b] = [corner(low - aside, 0.0, 0.0), corner(low + aside, 1.0, 0.0)];
            let [c, d] = [corner(top + aside, 1.0, 1.0), corner(top - aside, 0.0, 1.0)];
            self.triangles.extend([[a, b, c], [a, c, d]]);
        }
    }

    /// A small pyramid, half in the ground.
    fn stone(&mut self, foot: Vec3, rng: &mut fastrand::Rng) {
        let size = 0.05 + 0.11 * rng.f32() * rng.f32();
        let color = surface_color(Surface::RedEarth)
            .to_linear()
            .mix(&LinearRgba::rgb(0.38, 0.33, 0.28), 0.4 + 0.6 * rng.f32());
        let turn = Quat::from_rotation_y(rng.f32() * std::f32::consts::TAU);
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
