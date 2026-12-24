//! Coloured triangles that many models give and one mesh takes. A model that shows only plain
//! colours needs no texture, so a whole town can share one material.

use std::collections::{HashMap, HashSet};

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};

use crate::finish::{PLACE, Stuff};

mod finish;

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

/// A face counts as an underside when it looks down at least this much: 1 is straight down.
const DOWN: f32 = 0.9;
/// The narrow sides of a part have less than this share of its largest face.
const NARROW: f32 = 0.25;

/// How much of its light a corner loses that sees nothing of the sky.
const DARKEST: f32 = 0.7;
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

/// One triangle of one colour.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Triangle {
    corners: [Vec3; 3],
    normals: [Vec3; 3],
    /// Linear red, green, blue and opacity.
    color: [f32; 4],
    /// The share of the light around that reaches each corner, from 0 to 1.
    light: [f32; 3],
    /// What it is made of, and which way its ribs or its grain run.
    stuff: Stuff,
    along: Vec3,
}

impl Triangle {
    fn new(corners: [Vec3; 3], normals: [Vec3; 3], color: [f32; 4]) -> Self {
        Self { corners, normals, color, light: [1.0; 3], stuff: Stuff::Plain, along: Vec3::Y }
    }

    fn cross(&self) -> Vec3 {
        let [a, b, c] = self.corners;
        (b - a).cross(c - a) / 2.0
    }

    /// The distance between its longest side and the corner opposite.
    fn width(&self) -> f32 {
        let [a, b, c] = self.corners;
        let longest = a.distance(b).max(b.distance(c)).max(c.distance(a));
        2.0 * self.cross().length() / longest.max(SAME)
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

    /// Leaves out the triangles that nobody misses.
    fn spare(&mut self, what: Spare) {
        match what {
            Spare::Small => {}
            Spare::Edges { thin, under } => {
                let area = |it: &Triangle| it.cross().length();
                let largest = self.triangles.iter().map(area).fold(0.0, f32::max);
                self.triangles.retain(|it| {
                    let is_edge = it.width() < thin && area(it) < NARROW * largest;
                    let is_under = it.corners.iter().all(|corner| corner.y < under)
                        && it.cross().normalize_or_zero().y < -DOWN;
                    !is_edge && !is_under
                });
            }
            Spare::Curves => self.triangles = self.without_curves(),
        }
    }

    /// Whether it is nearly a box, such as a post: it has a corner in each eighth of its box.
    fn is_boxy(&self) -> bool {
        let middle = self.middle();
        let corners = self.triangles.iter().flat_map(|it| it.corners);
        let eighths: HashSet<u32> = corners.map(|it| it.cmpgt(middle).bitmask()).collect();
        eighths.len() == 8
    }

    /// Its triangles once all corners in the same eighth of its box are one: the one nearest to the
    /// corner of the box.
    fn without_curves(&self) -> Vec<Triangle> {
        let (middle, size) = (self.middle(), self.size().max(Vec3::splat(SAME)));
        let eighth = |corner: Vec3| corner.cmpgt(middle).bitmask();
        let outwards = |corner: Vec3| ((corner - middle) / size).abs().element_sum();
        let mut outermost: HashMap<u32, Vec3> = HashMap::new();
        for corner in self.triangles.iter().flat_map(|it| it.corners) {
            let kept = outermost.entry(eighth(corner)).or_insert(corner);
            if outwards(corner) > outwards(*kept) {
                *kept = corner;
            }
        }
        let mut known: HashSet<[u32; 3]> = HashSet::new();
        let mut kept = Vec::new();
        for triangle in &self.triangles {
            let mut names = triangle.corners.map(eighth);
            let corners = names.map(|name| outermost[&name]);
            // The same triangle always starts at its smallest name.
            let first = (0..3).min_by_key(|&at| names[at]).unwrap_or(0);
            names.rotate_left(first);
            let flat = Triangle { corners, ..*triangle };
            let normal = flat.cross().normalize_or_zero();
            if normal != Vec3::ZERO && known.insert(names) {
                kept.push(Triangle { normals: [normal; 3], ..flat });
            }
        }
        kept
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
            ..*it
        }));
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
        let mut parts = self.parts();
        if matches!(spare, Spare::Edges { .. }) && self.len() > most {
            parts = rows(parts);
        }
        for part in &mut parts {
            // A round post becomes a square one: without it, what it carries would float.
            let is_built = matches!(spare, Spare::Edges { .. });
            if is_built && part.triangles.len() > most && part.is_boxy() {
                part.spare(Spare::Curves);
            }
            part.spare(spare);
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
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
            .with_inserted_indices(Indices::U32(order))
    }

    /// The mesh. The colours are in its corners. Their opacity says what each triangle is made of,
    /// and the texture coordinates are its place on the surface: `finish.wesl` reads both.
    pub(crate) fn mesh(&self) -> Mesh {
        type Corner = ([u32; 3], [u32; 3], [u32; 4], [u32; 2]);
        let mut known: HashMap<Corner, u32> = HashMap::new();
        let (mut corners, mut normals, mut colors, mut places, mut order) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for triangle in &self.0 {
            let across = triangle.along.cross(triangle.cross().normalize_or_zero());
            for ((corner, normal), light) in
                triangle.corners.iter().zip(&triangle.normals).zip(triangle.light)
            {
                let place = Vec2::new(corner.dot(across), corner.dot(triangle.along)).to_array();
                let shade = 1.0 - DARKEST * (1.0 - light);
                let [red, green, blue, _] = triangle.color.map(|it| it * shade);
                let color = [red, green, blue, f32::from(triangle.stuff as u8)];
                let (corner, normal) = (corner.to_array(), normal.to_array());
                let key = (
                    corner.map(f32::to_bits),
                    normal.map(f32::to_bits),
                    color.map(f32::to_bits),
                    place.map(f32::to_bits),
                );
                order.push(*known.entry(key).or_insert_with(|| {
                    corners.push(corner);
                    normals.push(normal);
                    colors.push(color);
                    places.push(place);
                    corners.len() as u32 - 1
                }));
            }
        }
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_indices(Indices::U32(order))
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
            .with_inserted_attribute(PLACE, places)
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
    const ALL_EDGES: Spare = Spare::Edges { thin: 0.0, under: f32::MAX };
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
        let far = house.simpler(20, ALL_EDGES);
        assert_eq!(far.len(), 20, "two boxes without their undersides");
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
            for spare in [Spare::Small, ALL_EDGES, Spare::Curves] {
                assert!(house.simpler(most, spare).len() <= most);
            }
        }
        assert_eq!(house.simpler(house.len(), Spare::Small).len(), house.len());
    }

    #[test]
    fn a_thin_board_keeps_its_two_large_sides_and_a_thin_post_keeps_its_sides() {
        let thin = Spare::Edges { thin: 0.2, under: 0.0 };
        let board = Soup::boxed(Vec3::Y, Vec3::new(2.0, 1.0, 0.1), WHITE).simpler(12, thin);
        assert_eq!(board.len(), 4);
        assert!(board.0.iter().all(|it| it.normals[0].z.abs() > 0.99));
        let post = Soup::boxed(Vec3::Y, Vec3::new(0.1, 2.0, 0.1), WHITE).simpler(12, thin);
        assert_eq!(post.len(), 8);
        assert!(post.0.iter().all(|it| it.normals[0].y.abs() < 0.01));
    }

    #[test]
    fn a_round_post_becomes_a_square_one_when_it_has_too_many_triangles() {
        let post = Soup::read(&Cylinder::new(0.1, 6.0).mesh().resolution(12).build(), |_| WHITE);
        let far = post.unwrap().simpler(12, Spare::Edges { thin: 0.25, under: f32::MAX });
        assert!((8..=12).contains(&far.len()), "{}", far.len());
        let top = far.0.iter().flat_map(|it| it.corners).fold(0.0, |top: f32, it| top.max(it.y));
        assert!((top - 3.0).abs() < 1e-3);
    }

    #[test]
    fn a_round_crown_becomes_as_large_with_at_most_twelve_triangles() {
        let ball = Sphere::new(2.0).mesh().ico(2).unwrap();
        let round = Soup::read(&ball, |_| WHITE).unwrap();
        let far = round.simpler(12, Spare::Curves);
        assert!((8..=12).contains(&far.len()), "{}", far.len());
        for triangle in &far.0 {
            assert!(triangle.corners.iter().all(|it| (it.length() - 2.0).abs() < 1e-3));
            let middle = triangle.corners.iter().sum::<Vec3>() / 3.0;
            assert!(middle.dot(triangle.normals[0]) > 0.0, "it looks outwards");
        }
    }

    #[test]
    fn a_mesh_keeps_every_triangle_and_shares_its_corners() {
        let mesh = wall_with_a_roof_of_sheets().mesh();
        assert_eq!(mesh.indices().map(Indices::len), Some(9 * 36));
        assert_eq!(mesh.count_vertices(), 9 * 24);
    }

    #[test]
    fn cloth_shines_most_right_above_its_bulb() {
        let green = [0.1, 0.5, 0.1, 1.0];
        let mut parasol = Soup::boxed(Vec3::Y * 2.2, Vec3::new(2.4, 0.1, 2.4), green);
        parasol.add(
            &Soup::boxed(Vec3::Y * 0.85, Vec3::new(0.1, 1.7, 0.1), green),
            Transform::IDENTITY,
        );
        let bulb = Vec3::new(0.9, 1.7, 0.9);
        let mesh = parasol.shining(bulb, 1.8);
        assert_eq!(mesh.indices().unwrap().len(), 36, "the pole shines too");
        let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            unreachable!()
        };
        let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let mut seen: Vec<_> =
            corners.iter().map(|&at| Vec3::from(at).distance(bulb)).zip(colors).collect();
        seen.sort_by(|one, other| one.0.total_cmp(&other.0));
        let (nearest, farthest) = (seen[0].1, seen[seen.len() - 1].1);
        assert!(nearest[1] > 3.0 * farthest[1], "{nearest:?} and {farthest:?}");
        assert!(nearest[1] > nearest[0], "it keeps its colour");
    }
}
