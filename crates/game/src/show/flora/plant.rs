//! The triangles of one plant: stems, single leaves, and twigs that are flat pictures.

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use fastrand::Rng;

use super::{portrait::Frame, sheet::Cell, span::Span};

/// How far a tip moves in the wind, in metres, for each metre that a leaf stands away from its stem.
const LEAF_BENDS: f32 = 0.10;
/// How far a trunk moves for each metre of its height. It grows with the square of the height.
const TRUNK_BENDS: f32 = 0.0011;

/// A plant while it grows.
#[derive(Debug, Default)]
pub(super) struct Plant {
    corners: Vec<Vec3>,
    normals: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
    places: Vec<[f32; 2]>,
    /// How far the wind moves each corner, in metres, and when, from 0 to 1.
    sway: Vec<[f32; 2]>,
    order: Vec<u32>,
}

/// How a leaf or a twig looks.
#[derive(Debug, Clone, Copy)]
pub(super) struct Paint {
    pub(super) cell: Cell,
    /// What the colours of the picture are multiplied with.
    pub(super) color: Vec3,
}

/// A leaf that is one long strip.
#[derive(Debug, Clone, Copy)]
pub(super) struct Strip {
    pub(super) paint: Paint,
    /// Its width, in metres.
    pub(super) wide: f32,
    /// How high its edges stand over its middle, as a share of half its width. Nothing for a flat
    /// one, which takes half of the triangles.
    pub(super) fold: Option<f32>,
}

/// A corner of a triangle, as a picture of the plant needs it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Corner {
    pub(super) at: Vec3,
    /// Its place in the sheet of leaves.
    pub(super) place: Vec2,
    /// What the colours of the sheet are multiplied with, linear.
    pub(super) color: Vec3,
}

/// How the trunk moves up here.
fn bends(height: f32) -> f32 {
    TRUNK_BENDS * height * height
}

impl Plant {
    pub(super) fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    /// Adds a copy of another plant, turned and as many times as large.
    pub(super) fn copy(&mut self, other: &Self, foot: Vec3, turn: Quat, size: f32) {
        let first = self.corners.len() as u32;
        self.corners.extend(other.corners.iter().map(|&at| foot + turn * at * size));
        self.normals.extend(other.normals.iter().map(|&normal| turn * normal));
        self.colors.extend(&other.colors);
        self.places.extend(&other.places);
        self.sway.extend(&other.sway);
        self.order.extend(other.order.iter().map(|corner| first + corner));
    }

    pub(super) fn corners(&self) -> usize {
        self.corners.len()
    }

    /// Says between which distances everything from this corner on shows.
    pub(super) fn shows(&mut self, first: usize, span: Span) {
        self.colors[first..].iter_mut().for_each(|color| color[3] = span.code());
    }

    pub(super) fn triangles(&self) -> usize {
        self.order.len() / 3
    }

    fn corner(
        &mut self,
        at: Vec3,
        normal: Vec3,
        color: Vec3,
        place: [f32; 2],
        sway: [f32; 2],
    ) -> u32 {
        self.corners.push(at);
        self.normals.push(normal.normalize_or(Vec3::Y));
        let linear = LinearRgba::from(Srgba::rgb(color.x, color.y, color.z));
        self.colors.push(linear.with_alpha(1.0).to_f32_array());
        self.places.push(place);
        self.sway.push(sway);
        self.corners.len() as u32 - 1
    }

    /// A stem along these places, each with its radius. Its bark runs up and down in turns.
    pub(super) fn stem(&mut self, path: &[(Vec3, f32)], sides: u8, paint: Paint) {
        let mut before: Option<Vec<u32>> = None;
        for (step, &(at, radius)) in path.iter().enumerate() {
            let next = path.get(step + 1).map_or(at, |it| it.0);
            let last = if step > 0 { path[step - 1].0 } else { at };
            let way = (next - last).normalize_or(Vec3::Y);
            let side = way.cross(Vec3::Z).try_normalize().unwrap_or(Vec3::X);
            let front = side.cross(way);
            let up = if step % 2 == 0 { 0.0 } else { 1.0 };
            let ring: Vec<u32> = (0..=sides)
                .map(|number| {
                    let around = f32::from(number) / f32::from(sides);
                    let turn = Vec2::from_angle(around * TAU);
                    let out = side * turn.x + front * turn.y;
                    let shade = if step == 0 && at.y < 0.1 { 0.72 } else { 1.0 };
                    let place = paint.cell.place(around, up);
                    self.corner(
                        at + out * radius,
                        out,
                        paint.color * shade,
                        place,
                        [bends(at.y), 0.0],
                    )
                })
                .collect();
            if let Some(before) = before {
                for (low, high) in before.windows(2).zip(ring.windows(2)) {
                    self.order.extend([low[0], high[0], low[1], low[1], high[0], high[1]]);
                }
            }
            before = Some(ring);
        }
    }

    /// A flat picture that grows from `foot` to `tip`. The light falls on it as on `normals`: one for
    /// its foot and one for its tip.
    pub(super) fn twig(
        &mut self,
        (foot, tip): (Vec3, Vec3),
        aside: Vec3,
        normals: [Vec3; 2],
        paint: Paint,
        shades: [f32; 2],
        rng: &mut Rng,
    ) {
        self.broad_twig((foot, tip), aside.normalize_or(Vec3::X), normals, paint, shades, rng);
    }

    /// The same, as many times as wide as its picture as `aside` is long.
    pub(super) fn broad_twig(
        &mut self,
        (foot, tip): (Vec3, Vec3),
        aside: Vec3,
        normals: [Vec3; 2],
        paint: Paint,
        shades: [f32; 2],
        rng: &mut Rng,
    ) {
        let up = tip - foot;
        let half = aside * up.length() / paint.cell.height() / 2.0;
        let when = rng.f32();
        let moves = [bends(foot.y), bends(tip.y) + up.length() * LEAF_BENDS];
        let mut corner = |at: Vec3, across: f32, high: usize| {
            let place = paint.cell.place(across, high as f32);
            let out = half * (across - 0.5) * 0.6;
            let normal = normals[high] + out;
            self.corner(at, normal, paint.color * shades[high], place, [moves[high], when])
        };
        let [a, b] = [corner(foot - half, 0.0, 0), corner(foot + half, 1.0, 0)];
        let [c, d] = [corner(tip + half, 1.0, 1), corner(tip - half, 0.0, 1)];
        self.order.extend([a, b, c, a, c, d]);
    }

    /// A picture of grass like a piece of a cone: narrow at its foot, and as wide as it is long at its
    /// tip. It bends outwards along these places.
    pub(super) fn fan(&mut self, path: &[Vec3], aside: Vec3, paint: Paint, rng: &mut Rng) {
        const NARROW: f32 = 0.3;
        let when = rng.f32();
        let long: f32 = path.windows(2).map(|it| it[0].distance(it[1])).sum();
        let (mut before, mut gone): (Option<[u32; 2]>, f32) = (None, 0.0);
        for (step, &at) in path.iter().enumerate() {
            if step > 0 {
                gone += at.distance(path[step - 1]);
            }
            let along = gone / long;
            let half = aside * long / 2.0 * (NARROW + (1.0 - NARROW) * along);
            let sways = along * long * LEAF_BENDS;
            let color = paint.color * (0.45 + 0.6 * along);
            let row = [(-1.0, 0.0), (1.0, 1.0)].map(|(side, across)| {
                let place = paint.cell.place(across, along);
                let normal = Vec3::Y + half * side * 0.6;
                self.corner(at + half * side, normal, color, place, [sways, when])
            });
            if let Some([a, b]) = before {
                self.order.extend([a, b, row[1], a, row[1], row[0]]);
            }
            before = Some(row);
        }
    }

    /// A long leaf along these places. `up` is where its upper side looks at its foot.
    pub(super) fn strip(&mut self, path: &[Vec3], up: Vec3, strip: Strip, rng: &mut Rng) {
        let Strip { paint, wide, fold } = strip;
        let when = rng.f32();
        let last = path.len() - 1;
        let long: f32 = path.windows(2).map(|it| it[0].distance(it[1])).sum();
        let (mut before, mut gone): (Option<Vec<u32>>, f32) = (None, 0.0);
        for (step, &at) in path.iter().enumerate() {
            let ahead = path[(step + 1).min(last)] - path[step.saturating_sub(1)];
            let side = ahead.cross(up).normalize_or(Vec3::X);
            let over = side.cross(ahead).normalize_or(Vec3::Y);
            let along = step as f32 / last as f32;
            if step > 0 {
                gone += at.distance(path[step - 1]);
            }
            let move_by = bends(at.y) + (gone / long).powi(2) * long * LEAF_BENDS;
            let shade = 0.68 + 0.4 * along;
            let half = side * wide / 2.0;
            let raised = over * wide / 2.0 * fold.unwrap_or(0.0);
            // An upper side always looks a little to the sky.
            let normal = over + Vec3::Y * 0.6;
            let mut corner = |at: Vec3, normal: Vec3, across: f32| {
                let place = paint.cell.place(across, along);
                self.corner(at, normal, paint.color * shade, place, [move_by, when])
            };
            let mut row = vec![corner(at - half + raised, normal + side * 0.4, 0.0)];
            if fold.is_some() {
                row.push(corner(at, normal, 0.5));
            }
            row.push(corner(at + half + raised, normal - side * 0.4, 1.0));
            if let Some(before) = before {
                for (low, high) in before.windows(2).zip(row.windows(2)) {
                    self.order.extend([low[0], low[1], high[0], low[1], high[1], high[0]]);
                }
            }
            before = Some(row);
        }
    }

    /// Something round, such as a fruit, or the dark inside of a crown.
    pub(super) fn ball(
        &mut self,
        middle: Vec3,
        half: Vec3,
        sides: u8,
        paint: Paint,
        shades: [f32; 2],
    ) {
        let rings = (sides / 2).max(2);
        let mut before: Option<Vec<u32>> = None;
        for ring in 0..=rings {
            let up = f32::from(ring) / f32::from(rings);
            let slope = Vec2::from_angle((up - 0.5) * TAU / 2.0);
            let row: Vec<u32> = (0..=sides)
                .map(|side| {
                    let around = f32::from(side) / f32::from(sides);
                    let turn = Vec2::from_angle(around * TAU) * slope.x;
                    let out = Vec3::new(turn.x, slope.y, turn.y);
                    let shade = shades[0] + (shades[1] - shades[0]) * up;
                    let at = middle + out * half;
                    let place = paint.cell.place((around * 2.0 - 1.0).abs(), up);
                    self.corner(at, out / half, paint.color * shade, place, [bends(at.y), 0.0])
                })
                .collect();
            if let Some(before) = before {
                for (low, high) in before.windows(2).zip(row.windows(2)) {
                    // At the poles, one of the two has no area.
                    if ring > 1 {
                        self.order.extend([low[0], high[0], low[1]]);
                    }
                    if ring < rings {
                        self.order.extend([low[1], high[0], high[1]]);
                    }
                }
            }
            before = Some(row);
        }
    }

    /// A row that someone cuts flat, from the middle of its ground up. `half` is half its length, its
    /// height and half its width.
    pub(super) fn hedge(&mut self, ground: Vec3, half: Vec3, paint: Paint, shades: [f32; 2]) {
        // Round its long way: the ground on one side, the edges of the top, and the other side.
        let round = [(0.0, 1.0), (1.0, 0.8), (1.0, -0.8), (0.0, -1.0)];
        let mut before: Option<[u32; 2]> = None;
        for (number, (up, across)) in round.into_iter().enumerate() {
            let ends = [-1.0, 1.0].map(|along| {
                let at = ground + half * Vec3::new(along, up, across);
                let out = Vec3::new(0.0, 0.3 + up, across).normalize();
                let shade = shades[0] + (shades[1] - shades[0]) * up;
                let place = paint.cell.place((along + 1.0) / 2.0, number as f32 / 3.0);
                self.corner(at, out, paint.color * shade, place, [bends(at.y), 0.0])
            });
            if let Some([low, high]) = before {
                self.order.extend([low, high, ends[1], low, ends[1], ends[0]]);
            }
            before = Some(ends);
        }
    }

    /// A plant as its pictures show it. Two of them stand here, across each other. `portrait.wesl` turns
    /// both to the camera, and the one shows where the other one does not: together they show the two
    /// pictures from the sides next to that of the camera.
    ///
    /// Their normals say how the plant is turned. The first number of their colours is the width of a
    /// picture in the album, and the second one tells the two apart. The second texture coordinates
    /// say how far a corner is from the foot, across and up.
    pub(super) fn portrait(&mut self, frame: Frame, foot: Vec3, turn: Quat, size: f32) {
        let [left, top, bottom, wide] = frame.place();
        for (number, along) in [(0.0, Vec3::X), (1.0, Vec3::Z)] {
            let first = self.corners.len() as u32;
            for (side, up, down) in [
                (-1.0, frame.low, bottom),
                (1.0, frame.low, bottom),
                (1.0, frame.high, top),
                (-1.0, frame.high, top),
            ] {
                let (across, up) = (side * frame.wide * size, up * size);
                self.corners.push(foot + along * across + Vec3::Y * up);
                self.normals.push(turn * Vec3::X);
                self.colors.push([wide, number, 0.0, 1.0]);
                self.places.push([left, down]);
                self.sway.push([across, up]);
            }
            self.order.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
        }
    }

    /// Its triangles, for a picture of it.
    pub(super) fn corners_of_faces(&self) -> impl Iterator<Item = [Corner; 3]> {
        let (faces, _) = self.order.as_chunks::<3>();
        let corner = |at: u32| {
            let at = at as usize;
            let color = Vec4::from(self.colors[at]).truncate();
            Corner { at: self.corners[at], place: self.places[at].into(), color }
        };
        faces.iter().map(move |face| face.map(corner))
    }

    /// Something as round as on a potter's wheel: `outline` goes from below to its top, each place with
    /// how far it is from the middle and how high, in lengths of `size`.
    pub(super) fn round(
        &mut self,
        middle: Vec3,
        size: f32,
        outline: &[(f32, f32)],
        sides: u8,
        paint: Paint,
    ) {
        let last = outline.len() - 1;
        let mut before: Option<Vec<u32>> = None;
        for (step, &(wide, high)) in outline.iter().enumerate() {
            let (low, next) = (outline[step.saturating_sub(1)], outline[(step + 1).min(last)]);
            let slope = Vec2::new(next.1 - low.1, low.0 - next.0).normalize_or(Vec2::Y);
            // What looks down gets no light from the sky.
            let shade = if slope.y < 0.0 { 0.6 } else { 0.85 + 0.25 * slope.y };
            let along = step as f32 / last as f32;
            let row: Vec<u32> = (0..=sides)
                .map(|side| {
                    let around = f32::from(side) / f32::from(sides);
                    let turn = Vec2::from_angle(around * TAU);
                    let at = middle + Vec3::new(turn.x * wide, high, turn.y * wide) * size;
                    let normal = Vec3::new(turn.x * slope.x, slope.y, turn.y * slope.x);
                    let place = paint.cell.place((around * 2.0 - 1.0).abs(), 0.1 + 0.9 * along);
                    self.corner(at, normal, paint.color * shade, place, [bends(at.y), 0.0])
                })
                .collect();
            if let Some(before) = before {
                for (low, high) in before.windows(2).zip(row.windows(2)) {
                    self.order.extend([low[0], high[0], low[1]]);
                    // At the top, the other one has no area.
                    if step < last {
                        self.order.extend([low[1], high[0], high[1]]);
                    }
                }
            }
            before = Some(row);
        }
    }

    /// The corners of its triangles.
    pub(super) fn faces(&self) -> Vec<[Vec3; 3]> {
        let (faces, _) = self.order.as_chunks::<3>();
        faces.iter().map(|it| it.map(|at| self.corners[at as usize])).collect()
    }

    pub(super) fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_indices(Indices::U32(self.order))
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.places)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.sway)
    }
}
