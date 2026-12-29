//! Coloured triangles that many models give and one mesh takes. A model that shows only plain
//! colours needs no texture, so a whole town can share one material.

use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};

use crate::finish::{PLACE, Stuff};

mod part;

use part::{Part, Triangle, rows};

use inner::{DEPTH, Place, go_in, steps_in};

mod coarse;
mod dress;
mod facade;
mod finish;
mod inner;
mod roof;
mod soft;
mod stuff;

pub(crate) use dress::{Dress, Panes};
pub(crate) use facade::{Picture, SIDES, Sides, Spot, textured_sides};
pub(crate) use roof::{Top, weather};

mod lathe;
pub(crate) use lathe::{Ring, Skin, ring};

/// Corners closer than this are the same one, in metres.
const SAME: f32 = 0.0005;
/// Boxes closer than this touch each other, in metres.
const TOUCH: f32 = 0.03;
/// How far inside the edges of a row of parts the one that replaces it ends, in metres, and how far
/// it lies under the lowest of them. So it can stay where the parts show, and nobody sees it.
const INSIDE: f32 = 0.02;
const UNDER: f32 = 0.002;
/// How much of its light a corner loses that sees nothing of the sky.
const DARKEST: f32 = 0.7;
/// What a triangle of a roof adds to the number of its stuff. `finish.wesl` paints moss there.
const ROOF: u8 = 64;

/// What nobody misses in a simpler look.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Spare {
    /// Only its smallest parts.
    Small,
    /// Of something that people built: also the undersides that end lower than `under`, and the
    /// edges narrower than `thin`, in metres. A row of parts that are alike, such as the sheets of a
    /// roof, becomes one of them, as long as the row.
    Edges { thin: f32, under: f32 },
    /// Of a plant: also its roundness. Each part keeps at most eight corners.
    Curves,
}

/// Any number of coloured triangles.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Soup(Vec<Triangle>);

impl Soup {
    /// The triangles of a mesh whose texture shows one plain colour on each of them. `color_at` reads
    /// the texture.
    pub(crate) fn read(mesh: &Mesh, color_at: impl Fn(Vec2) -> [f32; 4]) -> Option<Self> {
        let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
        let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)?.as_float3()?;
        let Some(VertexAttributeValues::Float32x2(places)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            return None;
        };
        let order: Vec<usize> = mesh.indices()?.iter().collect();
        let (corners_of_all, _) = order.as_chunks::<3>();
        let triangles = corners_of_all.iter().map(|at| {
            let middle = at.iter().map(|&at| Vec2::from(places[at])).sum::<Vec2>() / 3.0;
            Triangle::new(
                at.map(|at| Vec3::from(corners[at])),
                at.map(|at| Vec3::from(normals[at])),
                color_at(middle),
            )
        });
        Some(Self(triangles.collect()))
    }

    /// These triangles, each with its colour and without any roundness.
    pub(crate) fn flat(triangles: impl IntoIterator<Item = ([Vec3; 3], [f32; 4])>) -> Self {
        let triangles = triangles.into_iter().map(|(corners, color)| {
            let [a, b, c] = corners;
            let normal = (b - a).cross(c - a).normalize_or_zero();
            Triangle::new(corners, [normal; 3], color)
        });
        Self(triangles.collect())
    }

    /// A plain box around `middle`.
    pub(crate) fn boxed(middle: Vec3, size: Vec3, color: [f32; 4]) -> Self {
        let mut triangles = Vec::with_capacity(12);
        for normal in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().flat_map(|it| [it, -it]) {
            let side = normal.any_orthogonal_vector();
            let up = normal.cross(side);
            let corner = |x: f32, y: f32| middle + (normal + x * side + y * up) * size / 2.0;
            let (a, b, c, d) =
                (corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0));
            let two = [[a, b, c], [a, c, d]];
            triangles.extend(two.map(|corners| Triangle::new(corners, [normal; 3], color)));
        }
        Self(triangles)
    }

    /// Adds another one, moved to `place`.
    pub(crate) fn add(&mut self, other: &Self, place: Transform) {
        self.0.extend(other.0.iter().map(|it| Triangle {
            corners: it.corners.map(|corner| place.transform_point(corner)),
            normals: it.normals.map(|normal| place.rotation * normal),
            along: place.rotation * it.along,
            pane: it.pane.map(|pane| pane.moved(place)),
            ..*it
        }));
    }

    /// The same for a whole model that stands at `place`: rust and dirt stay where its own mesh has them.
    pub(crate) fn stand(&mut self, model: &Self, place: Transform) {
        let old = self.len();
        self.add(model, place);
        for triangle in &mut self.0[old..] {
            triangle.origin = place.translation;
        }
    }

    /// The same shape, whose parts in one of these paints are of iron. Its cloth, tyres and boards stay
    /// what they are.
    pub(crate) fn of_iron(&self, paints: &[Srgba]) -> Self {
        let is_iron =
            |it: &Triangle| paints.iter().any(|paint| stuff::is_paint(it.color, (*paint).into()));
        let triangles = self.0.iter().map(|it| {
            let stuff = if is_iron(it) { Stuff::Iron } else { it.stuff };
            Triangle { stuff, ..*it }
        });
        Self(triangles.collect())
    }

    /// The colour of its first part.
    pub(crate) fn color(&self) -> [f32; 4] {
        self.0.first().map_or([1.0; 4], |it| it.color)
    }

    /// The middle of the box around it.
    pub(crate) fn middle(&self) -> Vec3 {
        let corners = || self.0.iter().flat_map(|it| it.corners);
        let low = corners().reduce(Vec3::min).unwrap_or_default();
        low.midpoint(corners().reduce(Vec3::max).unwrap_or_default())
    }

    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    /// How it looks from far: its largest parts, up to this many triangles, without what nobody
    /// misses.
    pub(crate) fn simpler(&self, most: usize, spare: Spare) -> Self {
        self.simpler_at(most, spare, Place::Same)
    }

    fn simpler_at(&self, most: usize, spare: Spare, place: Place) -> Self {
        let mut parts = self.parts();
        if matches!(spare, Spare::Edges { .. }) && self.len() > most {
            parts = rows(parts);
        }
        for part in &mut parts {
            // A round post becomes a square one: without it, what it carries would float.
            let is_built = matches!(spare, Spare::Edges { .. });
            let becomes_a_box = is_built && part.triangles.len() > most && part.is_boxy();
            if becomes_a_box {
                part.spare(Spare::Curves);
            }
            // Only a whole part shows how thick it is. What it weighs stays the same, so the far look
            // keeps the same parts wherever it stands.
            let steps = match place {
                Place::Same => HashMap::new(),
                // A box around something round sticks out of it.
                Place::Inside if becomes_a_box => steps_in(part, 2.25 * DEPTH),
                Place::Inside => steps_in(part, DEPTH),
            };
            part.spare(spare);
            go_in(&mut part.triangles, &steps);
        }
        parts.sort_by(|one, other| other.weight().total_cmp(&one.weight()));
        let mut left = most;
        let (mut kept, others): (Vec<_>, Vec<_>) = parts.into_iter().partition(|part| {
            let has_room = part.triangles.len() <= left;
            left -= if has_room { part.triangles.len() } else { 0 };
            has_room
        });
        // Without its floor, a house would float.
        for floor in others.iter().filter(|it| it.is_a_floor()) {
            kept.iter_mut().filter(|it| it.is_on(floor)).for_each(Part::stand_on_the_ground);
        }
        Self(kept.into_iter().flat_map(|part| part.triangles).collect())
    }

    /// The parts that share no corner with each other.
    fn parts(&self) -> Vec<Part> {
        let mut names: HashMap<IVec3, usize> = HashMap::new();
        // For each corner, another one of the same part. The first of a part names itself.
        let mut next: Vec<usize> = Vec::new();
        let first = |next: &mut Vec<usize>, mut at: usize| {
            while next[at] != at {
                next[at] = next[next[at]];
                at = next[at];
            }
            at
        };
        let mut part_of = Vec::with_capacity(self.len());
        for triangle in &self.0 {
            let [a, b, c] = triangle.corners.map(|corner| {
                let new = next.len();
                let name = *names.entry((corner / SAME).round().as_ivec3()).or_insert(new);
                if name == new {
                    next.push(new);
                }
                first(&mut next, name)
            });
            next[b] = a;
            let c = first(&mut next, c);
            next[c] = a;
            part_of.push(a);
        }
        // In the order of the model, so that two starts of the game look the same.
        let mut places: HashMap<usize, usize> = HashMap::new();
        let mut parts: Vec<Vec<Triangle>> = Vec::new();
        for (triangle, part) in self.0.iter().zip(part_of) {
            let place = *places.entry(first(&mut next, part)).or_insert(parts.len());
            if place == parts.len() {
                parts.push(Vec::new());
            }
            parts[place].push(*triangle);
        }
        parts.into_iter().map(Part::new).collect()
    }

    /// The light that comes through cloth from a bulb under it: every part above `lowest`, a hair
    /// outside its place, in its own colour and brighter close to the bulb.
    pub(crate) fn shining(&self, bulb: Vec3, lowest: f32) -> Mesh {
        /// At this distance from the bulb, the cloth gets half of the light, in metres.
        const HALF_THE_LIGHT: f32 = 0.55;
        const OUTSIDE: f32 = 0.008;
        let cloth = self.0.iter().filter(|it| it.corners.iter().all(|corner| corner.y > lowest));
        let (mut corners, mut normals, mut colors) = (Vec::new(), Vec::new(), Vec::new());
        for triangle in cloth {
            let [red, green, blue, _] = triangle.color;
            for (&corner, &normal) in triangle.corners.iter().zip(&triangle.normals) {
                let light = 1.0 / (1.0 + (corner.distance(bulb) / HALF_THE_LIGHT).powi(2));
                // Away from the bulb, or towards it on the side of the cloth that faces it. Two
                // panels then still meet at their seam.
                let away = (corner - bulb).normalize_or_zero();
                corners.push(corner + away * OUTSIDE.copysign(normal.dot(away)));
                normals.push(normal);
                colors.push([red * light, green * light, blue * light, 1.0]);
            }
        }
        let order = (0..corners.len() as u32).collect();
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
            .with_inserted_indices(Indices::U32(order))
    }

    /// The mesh. The colours are in its corners. Their opacity says what each triangle is made of,
    /// and the texture coordinates are its place on the surface: `finish.wesl` reads both. Its corners
    /// leave RAM once the graphics chip has them.
    pub(crate) fn mesh(&self) -> Mesh {
        self.mesh_with_faces().with_removed_attribute(Mesh::ATTRIBUTE_UV_1)
    }

    /// The same mesh, with the place of each corner on the sheet of `facades.rs`, or -1 for none.
    pub(crate) fn mesh_with_faces(&self) -> Mesh {
        type Corner = ([u32; 3], [u32; 3], [u32; 4], [u32; 2], [u32; 2]);
        let mut known: HashMap<Corner, u32> = HashMap::new();
        let (mut corners, mut normals, mut colors, mut places, mut faces, mut order) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for triangle in &self.0 {
            let made_of = f32::from(triangle.stuff as u8 + if triangle.is_roof { ROOF } else { 0 });
            let across = triangle.along.cross(triangle.cross().normalize_or_zero());
            let face = triangle.face.unwrap_or([Vec2::NEG_ONE; 3]).map(|it| it.to_array());
            for (((corner, normal), light), face) in
                triangle.corners.iter().zip(&triangle.normals).zip(triangle.light).zip(face)
            {
                let inside = corner - triangle.origin;
                let place = triangle.pane.map_or_else(
                    || Vec2::new(inside.dot(across), inside.dot(triangle.along)),
                    |pane| pane.place(*corner),
                );
                let place = place.to_array();
                let shade = 1.0 - DARKEST * (1.0 - light);
                let [red, green, blue, _] = triangle.color.map(|it| it * shade);
                let color = [red, green, blue, made_of];
                let (corner, normal) = (corner.to_array(), normal.to_array());
                let key = (
                    corner.map(f32::to_bits),
                    normal.map(f32::to_bits),
                    color.map(f32::to_bits),
                    place.map(f32::to_bits),
                    face.map(f32::to_bits),
                );
                order.push(*known.entry(key).or_insert_with(|| {
                    corners.push(corner);
                    normals.push(normal);
                    colors.push(color);
                    places.push(place);
                    faces.push(face);
                    corners.len() as u32 - 1
                }));
            }
        }
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_indices(Indices::U32(order))
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
            .with_inserted_attribute(PLACE, places)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, faces)
    }
}

/// The first part of a row, stretched to the end of the last one.
fn joined(row: &[Part]) -> Option<Part> {
    let first = row.first()?;
    let middle = first.middle();
    // The two ends of the row: the part furthest from any, then the one furthest from that.
    let furthest = |from: Vec3| {
        row.iter().max_by(|one, other| {
            one.middle().distance(from).total_cmp(&other.middle().distance(from))
        })
    };
    let start = furthest(middle)?;
    let way = furthest(start.middle())?.middle() - start.middle();
    if row.len() < 3 || way.length() < TOUCH {
        return None;
    }
    let seen: f32 = row.iter().map(|it| it.seen).sum();
    let color = row.iter().fold([0.0; 4], |sum: [f32; 4], part| {
        let own = part.triangles.first().map_or([0.0; 4], |it| it.color);
        std::array::from_fn(|at| sum[at] + own[at] * part.seen / seen)
    });
    let end = start.middle() + way / 2.0;
    let lowest = row.iter().map(|it| it.low.y).fold(f32::MAX, f32::min);
    let (inside, down) = (Vec3::new(INSIDE, 0.0, INSIDE), start.low.y - lowest + UNDER);
    let stretched = start.triangles.iter().map(|it| {
        let corners = it.corners.map(|corner| {
            let is_ahead = (corner - start.middle()).dot(way) > 0.0;
            let corner = if is_ahead { corner + way } else { corner };
            corner - (corner - end).signum() * inside - Vec3::Y * down
        });
        Triangle { corners, color, ..*it }
    });
    Some(Part::new(stretched.collect()))
}

#[cfg(test)]
mod tests;
