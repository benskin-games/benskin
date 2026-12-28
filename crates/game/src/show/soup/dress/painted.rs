//! The same detail for the light levels: a phone has no triangles left for frames and slats, so the
//! chip paints them on the parts that the file has. `pane.wesl` paints them near the player, and
//! [`Pane::color`] in the picture that the house wears from afar.

use bevy::prelude::*;

use super::{
    Dress, Panes, is_a_streak,
    slab::Slab,
    windows::{self, Found, Opening},
    with_its_stuff,
};
use crate::{
    finish::Stuff,
    soup::{Soup, Triangle},
};

/// The size of a pane comes in steps of so many metres. `pane.wesl` has the same numbers.
const STEP: f32 = 0.05;
/// From one kind to the next. No pane is as wide as that.
const KIND: f32 = 64.0;
/// How far the place goes around the number of the size.
const REACH: f32 = 0.45;

/// What is painted on a face. `pane.wesl` reads the numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Louvres = 0,
    Sliding = 1,
    /// Boards behind a shutter.
    Bare = 2,
    Leaf = 3,
    Doorway = 4,
    Door = 5,
    LouvresWithBars = 6,
    SlidingWithBars = 7,
    BareWithBars = 8,
}

/// A window, a shutter or a door on one face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in super::super) struct Pane {
    kind: Kind,
    middle: Vec3,
    /// From the middle to its right edge, and to its upper one.
    right: Vec3,
    up: Vec3,
}

impl Pane {
    fn new(kind: Kind, it: &Opening) -> Self {
        let (right, up) = (it.wall.right * it.half.x, Vec3::Y * it.half.y);
        Self { kind, middle: it.front, right, up }
    }

    pub(in super::super) fn moved(self, place: Transform) -> Self {
        let turned = |way: Vec3| place.rotation * (place.scale * way);
        let middle = place.transform_point(self.middle);
        Self { middle, right: turned(self.right), up: turned(self.up), ..self }
    }

    /// Where this corner is, from -1 to 1 to the right and up.
    fn share(&self, corner: Vec3) -> Vec2 {
        let way = corner - self.middle;
        let along = |side: Vec3| (way.dot(side) / side.length_squared()).clamp(-1.0, 1.0);
        Vec2::new(along(self.right), along(self.up))
    }

    /// The texture coordinates of this corner. Their whole parts have the kind and the size, and what
    /// is left the place.
    pub(in super::super) fn place(&self, corner: Vec3) -> Vec2 {
        let steps = |side: Vec3| (2.0 * side.length() / STEP).round().clamp(1.0, KIND - 1.0);
        let size = Vec2::new(steps(self.right), steps(self.up));
        size + Vec2::X * KIND * f32::from(self.kind as u8) + REACH * self.share(corner)
    }

    /// The colour here from afar, linear, then how much is glass.
    pub(in super::super) fn color(&self, at: Vec3, own: Vec3) -> (Vec3, f32) {
        const GLASS: Vec3 = Vec3::new(0.35, 0.46, 0.47);
        const WOOD: Vec3 = Vec3::new(0.147, 0.065, 0.031);
        const ALUMINIUM: Vec3 = Vec3::new(0.68, 0.70, 0.69);
        let half = Vec2::new(self.right.length(), self.up.length());
        let place = self.share(at) * half;
        let edge = (half - place.abs()).min_element();
        let has_a_post = half.x > 0.42 && place.x.abs() < 0.03;
        let (frame, inside) = match self.kind {
            Kind::Sliding | Kind::SlidingWithBars => (ALUMINIUM, (GLASS, 1.0)),
            Kind::Louvres | Kind::LouvresWithBars => (WOOD, (GLASS, 1.0)),
            Kind::Bare | Kind::BareWithBars | Kind::Doorway => (WOOD, (own, 0.0)),
            // The shade under each slat.
            Kind::Leaf if edge > 0.055 => return (own * 0.8, 0.0),
            Kind::Leaf | Kind::Door => return (own, 0.0),
        };
        let is_open = self.kind == Kind::Doorway;
        if edge < 0.06 || (has_a_post && !is_open) { (frame, 0.0) } else { inside }
    }
}

impl Soup {
    /// The same house for a light level, with never more triangles than its file has.
    pub(crate) fn painted(&self, dress: Dress) -> Self {
        let parts = self.parts();
        let slabs: Vec<Option<Slab>> = parts.iter().map(Slab::of).collect();
        let middle = self.middle();
        let boxes: Vec<Slab> = slabs.iter().flatten().copied().collect();
        let mut kept: Vec<Triangle> = Vec::with_capacity(self.len());
        for (part, slab) in parts.iter().zip(&slabs) {
            if is_a_streak(part) {
                continue;
            }
            let Some(slab) = slab else {
                kept.extend(&part.triangles);
                continue;
            };
            let Some(panes) = dress.panes else {
                kept.extend(with_its_stuff(part, slab, &slabs, dress));
                continue;
            };
            // The pane has its bars.
            if windows::is_an_old_bar(slab, &boxes, middle)
                || windows::is_in_the_way(slab, &boxes, middle)
            {
                continue;
            }
            let all = with_its_stuff(part, slab, &slabs, dress);
            let Some((found, it)) = windows::found(slab, &boxes, middle) else {
                kept.extend(all);
                continue;
            };
            let has_bars = dress.has_grilles || windows::has_bars(&it, &boxes);
            let pane = Pane::new(kind_of(found, panes, has_bars), &it);
            kept.extend(all.into_iter().map(|face| {
                let is_front = face.cross().normalize_or_zero().dot(it.wall.out) > 0.9;
                if is_front {
                    Triangle { stuff: Stuff::Pane, pane: Some(pane), ..face }
                } else {
                    face
                }
            }));
        }
        Self(kept)
    }
}

fn kind_of(found: Found, panes: Panes, has_bars: bool) -> Kind {
    match (found, panes) {
        (Found::Leaf, _) => Kind::Leaf,
        (Found::Door, _) => Kind::Door,
        (Found::Doorway, Panes::Sliding) => Kind::Sliding,
        (Found::Doorway, _) => Kind::Doorway,
        (Found::Window, Panes::Louvres) if has_bars => Kind::LouvresWithBars,
        (Found::Window, Panes::Louvres) => Kind::Louvres,
        (Found::Window, Panes::Sliding) if has_bars => Kind::SlidingWithBars,
        (Found::Window, Panes::Sliding) => Kind::Sliding,
        (Found::Window, Panes::Bare) if has_bars => Kind::BareWithBars,
        (Found::Window, Panes::Bare) => Kind::Bare,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: [f32; 4] = [0.8, 0.8, 0.8, 1.0];
    const DARK: [f32; 4] = [0.01, 0.01, 0.01, 1.0];

    fn house() -> Soup {
        let mut house = Soup::boxed(Vec3::Y * 1.5, Vec3::new(6.0, 3.0, 5.0), WHITE);
        let window = Soup::boxed(Vec3::new(1.0, 1.6, 2.52), Vec3::new(1.2, 1.0, 0.04), DARK);
        house.add(&window, Transform::IDENTITY);
        house
    }

    const HOME: Dress = Dress { panes: Some(Panes::Sliding), ..Dress::ROOF };

    #[test]
    fn a_painted_window_costs_no_triangle() {
        let (plain, painted) = (house(), house().painted(HOME));
        assert_eq!(painted.len(), plain.len());
        assert_eq!(painted.0.iter().filter(|it| it.pane.is_some()).count(), 2);
    }

    #[test]
    fn the_numbers_say_how_large_a_window_is_wherever_the_house_stands() {
        let turned = Transform::from_xyz(40.0, 2.0, -9.0).with_rotation(Quat::from_rotation_y(1.2));
        let mut street = Soup::default();
        street.add(&house().painted(HOME), turned);
        let faces = street.0.iter().filter_map(|it| Some((it.pane?, it.corners)));
        let places: Vec<Vec2> =
            faces.flat_map(|(pane, corners)| corners.map(|it| pane.place(it))).collect();
        let size = Vec2::new(24.0 + KIND, 20.0);
        assert_eq!(places.len(), 6);
        assert!(places.iter().all(|it| it.round() == size), "{places:?}");
        assert!(places.iter().all(|it| ((it - size).abs() - REACH).abs().max_element() < 1e-3));
    }

    #[test]
    fn a_window_has_a_frame_around_its_glass_from_afar_too() {
        let painted = house().painted(HOME);
        let pane = painted.0.iter().find_map(|it| it.pane).unwrap();
        let glass =
            |right: f32, up: f32| pane.color(Vec3::new(1.0 + right, 1.6 + up, 2.54), Vec3::ZERO).1;
        assert!(glass(0.3, 0.0) > 0.5 && glass(0.58, 0.0) < 0.5 && glass(0.0, 0.0) < 0.5);
    }
}
