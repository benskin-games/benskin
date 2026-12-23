//! Coloured triangles that many models give and one mesh takes. A model that shows only plain
//! colours needs no texture, so a whole town can share one material.

use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};

/// Corners closer than this are the same one, in metres.
const SAME: f32 = 0.0005;
/// Boxes closer than this touch each other, in metres.
const TOUCH: f32 = 0.03;
/// How much larger one of two parts of one row may be than the other.
const ALIKE: f32 = 1.3;
/// How far inside the edges of a row of parts the one that replaces it ends, in metres, and how far
/// it lies under the lowest of them. So it can stay where the parts show, and nobody sees it.
const INSIDE: f32 = 0.02;
const UNDER: f32 = 0.002;
/// How much of a level face counts beside an upright one: a rider looks at walls, not at floors.
const LEVEL_COUNTS: f32 = 0.35;
/// How much more a part that stands on the ground counts: without its legs, a table floats.
const LEGS_COUNT: f32 = 3.0;
/// A part that starts lower than this stands on the ground, in metres.
const ON_THE_GROUND: f32 = 0.05;

/// One triangle of one colour.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Triangle {
    corners: [Vec3; 3],
    normals: [Vec3; 3],
    /// Linear red, green, blue and opacity.
    color: [f32; 4],
}

impl Triangle {
    fn cross(&self) -> Vec3 {
        let [a, b, c] = self.corners;
        (b - a).cross(c - a) / 2.0
    }
}

/// Any number of coloured triangles.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Soup(Vec<Triangle>);

/// A closed part of a model, such as one board.
struct Part {
    triangles: Vec<Triangle>,
    low: Vec3,
    high: Vec3,
    /// How much of it a rider sees, in square metres.
    seen: f32,
    /// Which way it slopes: the two sides of a roof differ.
    lean: Vec3,
}

impl Part {
    fn new(triangles: Vec<Triangle>) -> Self {
        let corners = || triangles.iter().flat_map(|it| it.corners);
        let (low, high) =
            (corners().fold(Vec3::MAX, Vec3::min), corners().fold(Vec3::MIN, Vec3::max));
        let seen = triangles
            .iter()
            .map(|it| it.cross())
            .map(|cross| Vec2::new(cross.xz().length(), LEVEL_COUNTS * cross.y).length());
        let lean = triangles.iter().map(|it| {
            let (cross, normal) = (it.cross(), it.cross().normalize_or_zero());
            cross * Vec3::new(normal.y, normal.z, normal.x)
        });
        Self { seen: seen.sum(), lean: lean.sum(), triangles, low, high }
    }

    fn size(&self) -> Vec3 {
        self.high - self.low
    }

    /// How soon it goes when something is seen from further: the lowest first.
    fn weight(&self) -> f32 {
        if self.low.y < ON_THE_GROUND { LEGS_COUNT * self.seen } else { self.seen }
    }

    fn middle(&self) -> Vec3 {
        self.low.midpoint(self.high)
    }

    fn volume(&self) -> f32 {
        self.size().element_product()
    }

    fn is_beside(&self, other: &Self) -> bool {
        let is_alike = |one: f32, other: f32| one <= other * ALIKE && other <= one * ALIKE;
        self.triangles.len() == other.triangles.len()
            && is_alike(self.seen, other.seen)
            && is_alike(self.volume(), other.volume())
            && self.lean.distance(other.lean) < (ALIKE - 1.0) * self.seen
            && (self.low - TOUCH).cmple(other.high).all()
            && (self.high + TOUCH).cmpge(other.low).all()
    }
}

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
            Triangle {
                corners: at.map(|at| Vec3::from(corners[at])),
                normals: at.map(|at| Vec3::from(normals[at])),
                color: color_at(middle),
            }
        });
        Some(Self(triangles.collect()))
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
            triangles.extend([[a, b, c], [a, c, d]].map(|corners| Triangle {
                corners,
                normals: [normal; 3],
                color,
            }));
        }
        Self(triangles)
    }

    /// Adds another one, moved to `place`.
    pub(crate) fn add(&mut self, other: &Self, place: Transform) {
        self.0.extend(other.0.iter().map(|it| Triangle {
            corners: it.corners.map(|corner| place.transform_point(corner)),
            normals: it.normals.map(|normal| place.rotation * normal),
            color: it.color,
        }));
    }

    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    /// How it looks from far: its largest parts, up to this many triangles. A row of parts that are
    /// alike, such as the sheets of a roof, becomes one of them, as long as the row, if `in_rows`.
    pub(crate) fn simpler(&self, most: usize, in_rows: bool) -> Self {
        if self.len() <= most {
            return self.clone();
        }
        let mut parts = self.parts();
        if in_rows {
            parts = rows(parts);
        }
        parts.sort_by(|one, other| other.weight().total_cmp(&one.weight()));
        let mut left = most;
        let mut kept = Vec::new();
        for part in parts {
            if part.triangles.len() <= left {
                left -= part.triangles.len();
                kept.extend(part.triangles);
            }
        }
        Self(kept)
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

    /// The mesh, with its colours in its corners.
    pub(crate) fn mesh(&self) -> Mesh {
        type Corner = ([u32; 3], [u32; 3], [u32; 4]);
        let mut known: HashMap<Corner, u32> = HashMap::new();
        let (mut corners, mut normals, mut colors, mut order) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for triangle in &self.0 {
            for (corner, normal) in triangle.corners.iter().zip(&triangle.normals) {
                let (corner, normal, color) =
                    (corner.to_array(), normal.to_array(), triangle.color);
                let key =
                    (corner.map(f32::to_bits), normal.map(f32::to_bits), color.map(f32::to_bits));
                order.push(*known.entry(key).or_insert_with(|| {
                    corners.push(corner);
                    normals.push(normal);
                    colors.push(color);
                    corners.len() as u32 - 1
                }));
            }
        }
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_indices(Indices::U32(order))
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    }
}

/// Replaces each row of three parts or more that touch and are alike by one part.
fn rows(parts: Vec<Part>) -> Vec<Part> {
    let mut rows: Vec<Vec<Part>> = Vec::new();
    for part in parts {
        let (beside, mut others): (Vec<_>, Vec<_>) =
            rows.into_iter().partition(|row| row.iter().any(|it| it.is_beside(&part)));
        let mut row: Vec<Part> = beside.into_iter().flatten().collect();
        row.push(part);
        others.push(row);
        rows = others;
    }
    rows.into_iter().flat_map(|row| joined(&row).map_or(row, |it| vec![it])).collect()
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
mod tests {
    use super::*;

    const WHITE: [f32; 4] = [1.0; 4];
    const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

    fn wall_with_a_roof_of_sheets() -> Soup {
        let mut house = Soup::boxed(Vec3::Y, Vec3::new(4.0, 2.0, 4.0), WHITE);
        for sheet in 0..8u8 {
            // As in the models, one lies a little higher than the next.
            let up = 2.1 + 0.01 * f32::from(sheet % 2);
            let at = Vec3::new(f32::from(sheet) * 0.5 - 1.75, up, 0.0);
            let color = if sheet % 2 == 0 { WHITE } else { BLACK };
            house.add(
                &Soup::boxed(Vec3::ZERO, Vec3::new(0.5, 0.2, 5.0), color),
                Transform::from_translation(at),
            );
        }
        house
    }

    #[test]
    fn a_box_looks_outwards() {
        for triangle in Soup::boxed(Vec3::ONE, Vec3::new(1.0, 2.0, 3.0), WHITE).0 {
            assert!(triangle.cross().normalize().distance(triangle.normals[0]) < 1e-5);
            let middle = triangle.corners.iter().sum::<Vec3>() / 3.0;
            assert!((middle - Vec3::ONE).dot(triangle.normals[0]) > 0.0);
        }
    }

    #[test]
    fn from_far_the_sheets_of_a_roof_are_one_board_of_their_mean_colour() {
        let house = wall_with_a_roof_of_sheets();
        assert_eq!(house.parts().len(), 9);
        let far = house.simpler(24, true);
        assert_eq!(far.len(), 24);
        let roof = far.0.iter().find(|it| it.color != WHITE).map(|it| it.color);
        assert!(roof.is_some_and(|roof| (roof[0] - 0.5).abs() < 1e-3), "{roof:?}");
        let top = |soup: &Soup| {
            soup.0.iter().flat_map(|it| it.corners).fold(0.0, |top, it| it.y.max(top))
        };
        assert!((0.0..0.05).contains(&(top(&house) - top(&far))), "it lies under the sheets");
    }

    #[test]
    fn a_simpler_look_never_has_more_triangles_than_allowed() {
        let house = wall_with_a_roof_of_sheets();
        for most in [0, 11, 12, 30, 108, 500] {
            assert!(house.simpler(most, true).len() <= most);
        }
        assert_eq!(house.simpler(house.len(), true), house);
    }

    #[test]
    fn a_mesh_keeps_every_triangle_and_shares_its_corners() {
        let mesh = wall_with_a_roof_of_sheets().mesh();
        assert_eq!(mesh.indices().map(Indices::len), Some(9 * 36));
        assert_eq!(mesh.count_vertices(), 9 * 24);
    }
}
