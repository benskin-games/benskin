//! The parts of a roof that the rain falls on: moss grows there, and other plants on the moss.

use std::collections::HashMap;

use bevy::{
    mesh::{Indices, VertexAttributeValues},
    prelude::*,
};

use super::{ROOF, Soup, Triangle};
use crate::finish::Stuff;

/// A roof is higher than this, in metres: a step or a table is not one.
const HIGH: f32 = 1.9;
/// A face counts as a roof when it looks up at least this much: 1 is straight up.
const UP: f32 = 0.5;
/// The same for a simpler shape, whose sides are steeper than those of the roof it stands in for.
const UP_FROM_FAR: f32 = 0.3;
/// It sees at least this share of the sky, or it is a floor with a roof over it.
const OPEN: f32 = 0.5;
/// How far a face of a simpler shape may be from the real roof, up or down, in metres.
const NEAR_THE_ROOF: f32 = 2.5;
/// Moss grows on such a face when the real roof covers at least this share of it.
const COVERED: f32 = 0.5;
/// The same for a detailed model, whose roof has the ribs and the edges of the real one, in metres.
const NEAR_IN_DETAIL: f32 = 0.6;
/// From one place of a roof to the next, in metres.
pub(crate) const PLACES_EVERY: f32 = 0.3;

/// A place on top of a roof.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Top {
    pub(crate) at: Vec3,
    /// Which way the roof looks there.
    pub(crate) normal: Vec3,
}

impl Triangle {
    /// Whether it has the brown of rust. A painted thing on a roof, such as a red tank, has less green.
    fn is_rusty(&self) -> bool {
        let [red, green, blue, _] = self.color;
        self.stuff == Stuff::Plain
            && (0.35 * red..0.6 * red).contains(&green)
            && (0.45 * green..0.8 * green).contains(&blue)
    }

    fn is_open_roof(&self) -> bool {
        let stays_damp = matches!(
            self.stuff,
            Stuff::Sheet
                | Stuff::RibbedSheet
                | Stuff::Tiles
                | Stuff::Concrete
                | Stuff::Blocks
                | Stuff::Wall
                // A sheet that is all rust is as brown as a board.
                | Stuff::Wood
        );
        (stays_damp || self.is_rusty())
            && self.cross().normalize_or_zero().y > UP
            && self.corners.iter().all(|corner| corner.y > HIGH)
            && self.light.iter().sum::<f32>() > 3.0 * OPEN
    }
}

impl Soup {
    /// The same house, which now knows where moss may grow on it. Its light must be there.
    pub(crate) fn weathered(mut self) -> Self {
        for triangle in &mut self.0 {
            triangle.is_roof = triangle.is_open_roof();
        }
        self
    }

    /// A simpler shape of a house, with moss also on the boxes and the joined sheets that stand in for
    /// its roof. `tops` are the places on the roof of the house itself.
    pub(crate) fn weathered_like(mut self, tops: &[Top]) -> Self {
        for triangle in &mut self.0 {
            let [a, b, c] = triangle.corners;
            let area = (b - a).xz().perp_dot((c - a).xz());
            if triangle.cross().normalize_or_zero().y <= UP_FROM_FAR || area.abs() < 1e-6 {
                continue;
            }
            let is_over = |top: &&Top| {
                let at = top.at.xz() - a.xz();
                let one = at.perp_dot((c - a).xz()) / area;
                let other = (b - a).xz().perp_dot(at) / area;
                let up = a.y + (b.y - a.y) * one + (c.y - a.y) * other;
                one >= 0.0
                    && other >= 0.0
                    && one + other <= 1.0
                    && (top.at.y - up).abs() < NEAR_THE_ROOF
            };
            let covered = tops.iter().filter(is_over).count() as f32 * PLACES_EVERY.powi(2);
            triangle.is_roof |= covered > COVERED * area.abs() / 2.0;
        }
        self
    }

    /// Places all over its roof, wherever nothing stands on it.
    pub(crate) fn tops(&self) -> Vec<Top> {
        let corners = || self.0.iter().filter(|it| it.is_roof).flat_map(|it| it.corners);
        let Some((low, high)) = corners().reduce(Vec3::min).zip(corners().reduce(Vec3::max)) else {
            return Vec::new();
        };
        let step = |at: f32| (at / PLACES_EVERY).ceil() as i32;
        let (first, last) = ((step(low.x), step(low.z)), (step(high.x), step(high.z)));
        let (columns, rows) = (last.0 - first.0, last.1 - first.1);
        let mut found: Vec<Option<(Top, bool)>> = vec![None; (columns * rows).max(0) as usize];
        for triangle in &self.0 {
            let [a, b, c] = triangle.corners;
            let area = (b - a).xz().perp_dot((c - a).xz());
            if area.abs() < 1e-6 {
                continue;
            }
            let (from, to) = (a.min(b).min(c), a.max(b).max(c));
            for row in step(from.z).max(first.1)..step(to.z).min(last.1) {
                for column in step(from.x).max(first.0)..step(to.x).min(last.0) {
                    let at = Vec2::new(column as f32, row as f32) * PLACES_EVERY;
                    let one = (at - a.xz()).perp_dot((c - a).xz()) / area;
                    let other = (b - a).xz().perp_dot(at - a.xz()) / area;
                    if one < 0.0 || other < 0.0 || one + other > 1.0 {
                        continue;
                    }
                    let place = a + (b - a) * one + (c - a) * other;
                    let known = &mut found[((row - first.1) * columns + column - first.0) as usize];
                    if known.is_none_or(|(top, _)| top.at.y < place.y) {
                        let normal = triangle.cross().normalize_or(Vec3::Y);
                        *known = Some((Top { at: place, normal }, triangle.is_roof));
                    }
                }
            }
        }
        found.into_iter().flatten().filter(|it| it.1).map(|it| it.0).collect()
    }
}

/// Lets moss grow on the roof of a detailed model, which wears a picture and not the colours of its
/// corners. `tops` are the places on the roof of the plain model of the same house. Gives back those of
/// this one.
pub(crate) fn weather(mesh: &mut Mesh, tops: &[Top]) -> Vec<Top> {
    let cell = |at: Vec3| (at.xz() / PLACES_EVERY).round().as_ivec2();
    let known: HashMap<IVec2, f32> = tops.iter().map(|top| (cell(top.at), top.at.y)).collect();
    let is_near_the_roof = |at: &Vec3| {
        let around = [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];
        let mut heights = around.iter().filter_map(|it| known.get(&(cell(*at) + it)));
        heights.any(|up| (up - at.y).abs() < NEAR_IN_DETAIL)
    };
    let Ok(triangles) = mesh.triangles() else { return Vec::new() };
    let mut soup = Soup::flat(triangles.map(|it| (it.vertices, [1.0; 4])));
    for triangle in &mut soup.0 {
        // The light copy has long triangles, and something may stand on the middle of one.
        let middle = triangle.corners.iter().sum::<Vec3>() / 3.0;
        let places = triangle.corners.map(|corner| corner.midpoint(middle));
        let near = places.iter().filter(|it| is_near_the_roof(it)).count();
        triangle.is_roof = near > 1 && triangle.cross().normalize_or_zero().y > UP;
    }
    mark(mesh, &soup);
    soup.tops()
}

/// Writes in the corners of a mesh which triangles are a roof. A corner between a roof and a wall
/// becomes two, or the shader would mix them.
fn mark(mesh: &mut Mesh, soup: &Soup) {
    let count = mesh.count_vertices();
    let Some(mut order) = mesh.indices().map(|it| it.iter().collect::<Vec<usize>>()) else {
        return;
    };
    let mut is_on_a_wall = vec![false; count];
    for (corners, triangle) in order.as_chunks::<3>().0.iter().zip(&soup.0) {
        corners.iter().for_each(|&it| is_on_a_wall[it] |= !triangle.is_roof);
    }
    let mut colors = vec![[1.0, 1.0, 1.0, 0.0]; count];
    let mut twins: HashMap<usize, usize> = HashMap::new();
    let mut copied = Vec::new();
    for (corners, triangle) in order.as_chunks_mut::<3>().0.iter_mut().zip(&soup.0) {
        for corner in corners.iter_mut().filter(|_| triangle.is_roof) {
            if is_on_a_wall[*corner] {
                *corner = *twins.entry(*corner).or_insert_with(|| {
                    copied.push(*corner);
                    colors.push([1.0; 4]);
                    colors.len() - 1
                });
            }
            colors[*corner][3] = f32::from(ROOF);
        }
    }
    for (_, values) in mesh.attributes_mut() {
        match values {
            VertexAttributeValues::Float32x2(all) => double(all, &copied),
            VertexAttributeValues::Float32x3(all) => double(all, &copied),
            VertexAttributeValues::Float32x4(all) => double(all, &copied),
            _ => {}
        }
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(order.into_iter().map(|it| it as u32).collect()));
}

fn double<Value: Copy>(all: &mut Vec<Value>, copied: &[usize]) {
    let twins: Vec<Value> = copied.iter().map(|&it| all[it]).collect();
    all.extend(twins);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::work;

    const TIN: [f32; 4] = [0.4, 0.45, 0.47, 1.0];

    /// A floor, a flat roof over it, and a tank on the roof.
    fn shed() -> Soup {
        let mut shed = Soup::boxed(Vec3::Y * 0.05, Vec3::new(4.0, 0.1, 4.0), TIN);
        let roof = Soup::boxed(Vec3::Y * 3.0, Vec3::new(4.0, 0.1, 4.0), TIN);
        shed.add(&roof, Transform::IDENTITY);
        let red = [0.6, 0.02, 0.02, 1.0];
        shed.add(&Soup::boxed(Vec3::Y * 3.3, Vec3::splat(0.5), red), Transform::IDENTITY);
        work::now(shed.finishing()).weathered()
    }

    #[test]
    fn plants_find_place_only_on_top_of_the_roof() {
        let tops = shed().tops();
        assert!(tops.len() > 100, "{}", tops.len());
        for top in &tops {
            assert!((top.at.y - 3.05).abs() < 1e-3 && top.normal.y > 0.99, "{top:?}");
            assert!(top.at.x.abs().max(top.at.z.abs()) > 0.25, "{top:?} stands in the tank");
        }
    }

    #[test]
    fn the_boxes_of_a_house_have_moss_where_its_roof_is() {
        let floor = Soup::boxed(Vec3::Y * 0.05, Vec3::new(4.0, 0.1, 4.0), TIN);
        let mut boxes = floor.clone();
        boxes.add(&Soup::boxed(Vec3::Y * 1.5, Vec3::splat(3.0), TIN), Transform::IDENTITY);
        let boxes = boxes.weathered_like(&shed().tops());
        let roofs: Vec<_> = boxes.0.iter().filter(|it| it.is_roof).collect();
        assert_eq!(roofs.len(), 2);
        assert!(roofs.iter().all(|it| it.corners.iter().all(|corner| corner.y == 3.0)));
    }

    #[test]
    fn a_house_that_nobody_weathers_has_no_place() {
        assert!(
            work::now(Soup::boxed(Vec3::Y * 3.0, Vec3::ONE, TIN).finishing()).tops().is_empty()
        );
    }
}
