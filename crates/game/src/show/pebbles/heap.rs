//! The triangles of the stones of one square.

use benskin_sim::relief::Relief;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{Earth, SQUARE, Soil, Square, TAU, area_of};
use crate::{
    flora::{Cell, Net},
    soil_look,
    view::SeenGround,
};

/// From one place for a stone to the next, in metres.
const APART: f32 = 0.34;
/// How many corners a stone has around it.
const SIDES: u32 = 7;
/// The triangles of one stone: a cap, and a band between two rings.
#[cfg(test)]
pub(super) const OF_A_STONE: usize = 3 * SIDES as usize;
/// The picture of pale bark, which gives a stone its grain, is not white.
const NOT_WHITE: f32 = 2.4;
/// Thicker grass than this hides every stone.
const HIDDEN_FROM: f32 = 0.45;
const MOSS: LinearRgba = LinearRgba::rgb(0.06, 0.105, 0.022);

/// The colours of the stones that lie in a kind of earth. The first ones are the most common.
fn colors(soil: Soil) -> [Color; 5] {
    let rgb = Color::srgb_u8;
    let (quartz, basalt) = (rgb(0xd8, 0xd0, 0xc2), rgb(0x47, 0x46, 0x48));
    let (rust, ochre) = (rgb(0x8a, 0x43, 0x2c), rgb(0xb8, 0x86, 0x4e));
    let (grey, shell) = (rgb(0x8f, 0x8a, 0x83), rgb(0xea, 0xdf, 0xcd));
    match soil {
        Soil::Laterite => [rust, ochre, grey, quartz, basalt],
        Soil::RedClay => [grey, rust, quartz, ochre, basalt],
        Soil::ValleyClay => [grey, ochre, rust, quartz, basalt],
        Soil::CoastSand | Soil::PaleSand => [shell, ochre, quartz, grey, basalt],
        Soil::Volcanic => [basalt, rgb(0x5d, 0x57, 0x54), rust, grey, quartz],
        Soil::BlackEarth => [basalt, grey, rgb(0x5d, 0x57, 0x54), rust, quartz],
        Soil::CrackedClay => [quartz, grey, ochre, rust, basalt],
    }
}

/// From 0 to 1, and slow, at a place of the country: stones lie together in some places and not in others.
fn gathers(x: f32, z: f32) -> f32 {
    let one = (x * 0.61 + 1.7 * (z * 0.23).sin()).sin() * (z * 0.53 + 1.3 * (x * 0.31).cos()).sin();
    let two = (x * 1.9 + z * 0.7).sin() * (z * 1.6 - x * 0.9).cos();
    (0.5 + 0.38 * one + 0.2 * two).clamp(0.0, 1.0)
}

/// The triangles of a square of stones.
#[derive(Default)]
pub(super) struct Heap {
    corners: Vec<Vec3>,
    normals: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
    places: Vec<[f32; 2]>,
    pub(super) triangles: Vec<[u32; 3]>,
}

impl Heap {
    pub(super) fn lay(
        &mut self,
        relief: &Relief,
        seen: &SeenGround,
        earth: &Earth,
        (net, (column, row)): (Net, Square),
    ) {
        let place = u64::from(column.cast_unsigned()) << 32 | u64::from(row.cast_unsigned());
        let mut rng = fastrand::Rng::with_seed(place ^ 0x0570_21e5);
        let area = area_of((column, row));
        let (middle_x, middle_z) = area.middle();
        let count = (SQUARE / APART) as u16;
        for place in 0..count * count {
            let mut along = |step: u16, from: f32| from + (f32::from(step) + rng.f32()) * APART;
            let at = Vec2::new(along(place % count, area.low.0), along(place / count, area.low.1));
            let (x, z) = net.back(at).into();
            let (dice, large) = (rng.f32(), rng.f32());
            let soil = the_soil(earth, x, z, rng.f32());
            let look = soil_look::look(soil);
            let cover = relief.cover(x, z);
            // Wheels throw them aside.
            let on_the_way = if cover.across < 4.2 { 0.12 } else { 1.0 };
            let gathered = gathers(at.x, at.y).powf(1.6);
            let share = (0.12 + 0.9 * look.loose.w.max(0.7 * look.firm.w)) * gathered * on_the_way;
            if dice > share || cover.asphalt > -0.1 {
                continue;
            }
            let is_free = earth.ground.iter().any(|it| it.contains(x, z))
                && earth.solid.has_room(x, z)
                && !earth.verge.is_mown(x, z)
                && earth.verge.grass(x, z) < HIDDEN_FROM;
            if !is_free {
                continue;
            }
            let fist = look.firm.w * on_the_way;
            // Half their width, in metres. Few are large.
            let size = 0.018
                + 0.03 * large * large
                + if rng.f32() < 0.25 * fist { 0.05 * rng.f32() } else { 0.0 };
            let foot = Vec3::new(at.x - middle_x, seen.height(x, z), at.y - middle_z);
            // Moss needs clay that stays damp, and nobody who steps on it.
            let damp =
                (1.0 - look.stone.w) * (1.0 - gathers(at.x * 0.4 + 9.0, at.y * 0.4)) * on_the_way;
            let moss = if size > 0.03 { ((damp - 0.35) * 2.5).clamp(0.0, 0.85) } else { 0.0 };
            self.stone(foot, size, (colors(soil), moss), &mut rng);
        }
    }

    fn corner(&mut self, at: Vec3, normal: Vec3, color: LinearRgba, place: [f32; 2]) -> u32 {
        self.corners.push(at);
        self.normals.push(normal.normalize());
        self.colors.push((color * NOT_WHITE).with_alpha(1.0).to_f32_array());
        self.places.push(place);
        self.corners.len() as u32 - 1
    }

    /// A round lump with uneven sides, partly in the earth. No two are alike.
    fn stone(
        &mut self,
        foot: Vec3,
        size: f32,
        (colors, moss): ([Color; 5], f32),
        rng: &mut fastrand::Rng,
    ) {
        let kind = (rng.f32().powf(1.35) * 5.0) as usize;
        let color = colors[kind.min(4)].to_linear() * (0.75 + 0.45 * rng.f32());
        let high = size * (0.55 + 0.5 * rng.f32());
        let (turn, long) = (rng.f32() * TAU, 1.0 + 0.6 * rng.f32());
        let lie = Quat::from_rotation_y(turn);
        let green = |up: f32| color.mix(&MOSS, moss * up);
        let lean = Vec3::new(rng.f32() - 0.5, 0.0, rng.f32() - 0.5) * size * 0.4;
        let top = self.corner(
            foot + lie * (lean + Vec3::Y * high),
            Vec3::Y,
            green(1.0),
            Cell::PaleBark.place(0.5, 0.5),
        );
        let first = top + 1;
        for side in 0..SIDES {
            let angle = (side as f32 + 0.5 * rng.f32()) / SIDES as f32 * TAU;
            let bulge = 0.82 + 0.36 * rng.f32();
            let out = Vec3::new(angle.cos() * long, 0.0, angle.sin()) * bulge;
            let across = side as f32 / SIDES as f32;
            let shoulder =
                lean * 0.7 + out * size * 0.68 + Vec3::Y * high * (0.68 + 0.2 * rng.f32());
            let up = lie * (out + Vec3::Y * 0.9);
            self.corner(foot + lie * shoulder, up, green(0.7), Cell::PaleBark.place(across, 0.7));
            // Little light reaches the foot of a stone.
            let below = lie * (out + Vec3::Y * 0.12);
            let edge = foot + lie * (out * size - Vec3::Y * 0.2 * high);
            self.corner(edge, below, color * 0.7, Cell::PaleBark.place(across, 0.1));
        }
        for side in 0..SIDES {
            let next = (side + 1) % SIDES;
            let [a, b] = [first + 2 * side, first + 2 * next];
            self.triangles.extend([[top, b, a], [a, b, a + 1], [b, b + 1, a + 1]]);
        }
    }

    pub(super) fn mesh(self) -> Option<Mesh> {
        if self.triangles.is_empty() {
            return None;
        }
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            // The wind never moves them.
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![[0.0_f32; 2]; self.corners.len()])
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.places)
            .with_inserted_indices(Indices::U32(self.triangles.into_flattened()));
        Some(mesh)
    }
}

/// One of the kinds of earth that mix at a place. `dice` goes from 0 to 1.
fn the_soil(earth: &Earth, x: f32, z: f32, dice: f32) -> Soil {
    let kinds = earth.soils.kinds();
    let mut left = dice;
    let mixed = kinds.iter().zip(earth.soils.shares(x, z));
    let found = mixed
        .map(|(soil, share)| {
            left -= share;
            (soil, left)
        })
        .find(|it| it.1 <= 0.0);
    found.map_or(kinds[0], |it| *it.0)
}
