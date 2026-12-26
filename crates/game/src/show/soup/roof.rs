//! The parts of a roof that the rain falls on: moss grows there, and other plants on the moss.

use bevy::prelude::*;

use super::{Soup, Triangle};
use crate::finish::Stuff;

/// A roof is higher than this, in metres: a step or a table is not one.
const HIGH: f32 = 1.9;
/// A face counts as a roof when it looks up at least this much: 1 is straight up.
const UP: f32 = 0.5;
/// It sees at least this share of the sky, or it is a floor with a roof over it.
const OPEN: f32 = 0.5;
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
    fn is_open_roof(&self) -> bool {
        let stays_damp = matches!(
            self.stuff,
            Stuff::Sheet
                | Stuff::RibbedSheet
                | Stuff::Tiles
                | Stuff::Concrete
                | Stuff::Blocks
                | Stuff::Wall
        );
        stays_damp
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
    fn a_house_that_nobody_weathers_has_no_place() {
        assert!(
            work::now(Soup::boxed(Vec3::Y * 3.0, Vec3::ONE, TIN).finishing()).tops().is_empty()
        );
    }
}
