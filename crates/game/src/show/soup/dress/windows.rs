//! The detail of windows, doors and shutters.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    Dress, Panes,
    pieces::{Paint, Pieces, Wall},
    slab::Slab,
};
use crate::finish::Stuff;

const GLASS: Color = Color::srgb_u8(0x9f, 0xb4, 0xb6);
const ALUMINIUM: Color = Color::srgb_u8(0xc9, 0xcc, 0xca);
const OLD_WOOD: Color = Color::srgb_u8(0x6b, 0x48, 0x31);
const IRON: Color = Color::srgb_u8(0x45, 0x40, 0x3d);
const CONCRETE: Color = Color::srgb_u8(0xa9, 0xa1, 0x92);
/// How wide the frame of a window is, and how far it stands out, in metres.
const FRAME: (f32, f32) = (0.06, 0.05);
/// From one slat of glass to the next, and from one slat of a shutter to the next, in metres.
const GLASS_SLAT: f32 = 0.125;
const WOOD_SLAT: f32 = 0.09;
/// Half of the thickness of a bar in a file, at most, in metres.
const BAR: f32 = 0.04;
/// From one bar of a grille to the next, in metres.
const BARS: f32 = 0.15;

/// What an opening is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Window,
    Door,
    /// One leaf of a shutter.
    Leaf,
}

/// A window or a door, seen from the street.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Opening {
    pub(super) kind: Kind,
    pub(super) wall: Wall,
    /// The middle of its front.
    pub(super) front: Vec3,
    /// Half of its width and half of its height, in metres.
    pub(super) half: Vec2,
}

impl Opening {
    pub(super) fn at(&self, right: f32, up: f32, out: f32) -> Vec3 {
        self.front + self.wall.at(right, up, out)
    }
}

/// The thin upright part that faces the street, if this is one.
fn opening(slab: &Slab, middle: Vec3) -> Option<Opening> {
    const THICK: f32 = 0.075;
    if !slab.is_upright() || slab.half[0] > THICK || slab.ways[0].y.abs() > 0.5 {
        return None;
    }
    let way = slab.ways[0];
    let out = way * (slab.middle - middle).dot(way).signum();
    let wall = Wall::new(out);
    let half = Vec2::new(slab.half_along(wall.right), slab.half_along(Vec3::Y));
    let front = slab.middle + out * slab.half[0];
    Some(Opening { kind: Kind::Window, wall, front, half })
}

/// Whether this part is one of the bars that the file has in front of a window. The game puts its own
/// there, which stand clear of the glass.
pub(super) fn is_an_old_bar(slab: &Slab, slabs: &[Slab], middle: Vec3) -> bool {
    slab.half[1] < BAR
        && slabs
            .iter()
            .filter(|it| it.is_dark() && it.half[1] > 0.2)
            .filter_map(|it| opening(it, middle))
            .any(|it| is_a_bar_of(slab, &it))
}

/// Whether this part is one leaf of a shutter that a taller one, open beside it, runs into.
pub(super) fn is_in_the_way(slab: &Slab, slabs: &[Slab], middle: Vec3) -> bool {
    let leaf = |slab: &Slab| opening(slab, middle).filter(|it| is_a_leaf(slab, it));
    let Some(it) = leaf(slab) else { return false };
    slabs.iter().filter_map(leaf).any(|other| {
        let way = other.front - it.front;
        other.half.y > it.half.y + 0.05
            && way.dot(it.wall.out).abs() < 0.1
            && way.dot(it.wall.right).abs() < it.half.x + other.half.x - 0.02
            && way.y.abs() < it.half.y + other.half.y
    })
}

/// Whether this part is a cloth that hangs on a line to dry.
fn is_washing(slab: &Slab, slabs: &[Slab]) -> bool {
    slabs.iter().any(|line| {
        let way = line.middle - slab.middle;
        line.half[1] < 0.02
            && line.half[2] > 0.75
            && line.ways[2].y.abs() < 0.1
            && way.dot(line.ways[2]).abs() < line.half[2]
            && way.reject_from(line.ways[2]).xz().length() < 0.1
            && (slab.top() - line.middle.y).abs() < 0.1
    })
}

fn is_a_leaf(slab: &Slab, it: &Opening) -> bool {
    let (width, height) = (2.0 * it.half.x, 2.0 * it.half.y);
    !slab.is_dark()
        && !slab.is_grey()
        && (0.24..0.75).contains(&width)
        && (0.8..2.4).contains(&height)
}

/// Dresses each window, door and shutter, and says where the windows and the doors are.
pub(super) fn add(
    new: &mut Pieces,
    slabs: &[Slab],
    middle: Vec3,
    panes: Panes,
    dress: Dress,
) -> Vec<Opening> {
    let mut openings = Vec::new();
    for slab in slabs {
        let Some((what, mut it)) = found(slab, slabs, middle) else { continue };
        match what {
            Found::Doorway => {
                it.kind = Kind::Door;
                add_door_frame(new, &it);
                if slab.foot() < 1.0
                    && let Some(colors) = dress.curtain
                {
                    add_curtain(new, &it, colors);
                } else if panes == Panes::Sliding {
                    add_panes(new, &it, panes);
                }
            }
            Found::Window => {
                add_window(new, &it, panes);
                if dress.has_grilles || has_bars(&it, slabs) {
                    add_grille(new, &it);
                }
                if dress.is_masonry {
                    add_hood(new, &it);
                }
            }
            Found::Leaf => {
                it.kind = Kind::Leaf;
                add_slats(new, &it, slab);
            }
            Found::Door => {
                it.kind = Kind::Door;
                add_door_frame(new, &it);
                add_handle(new, &it);
            }
        }
        openings.push(it);
    }
    openings
}

/// What a part of a house turns out to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Found {
    /// A dark one: open, or closed with glass.
    Doorway,
    Window,
    /// One leaf of a shutter.
    Leaf,
    /// A painted one.
    Door,
}

/// What this part closes or opens, if it does.
pub(super) fn found(slab: &Slab, slabs: &[Slab], middle: Vec3) -> Option<(Found, Opening)> {
    let it = opening(slab, middle)?;
    let (width, height) = (2.0 * it.half.x, 2.0 * it.half.y);
    let is_tall = height > 1.8;
    let what = if slab.is_dark() {
        if (0.7..1.7).contains(&width) && is_tall && height < 2.8 {
            Found::Doorway
        } else if (0.4..2.6).contains(&width) && (0.4..1.8).contains(&height) {
            Found::Window
        } else {
            return None;
        }
    } else if is_a_leaf(slab, &it) && !is_washing(slab, slabs) {
        Found::Leaf
    } else if (0.78..1.6).contains(&width) && is_tall && height < 2.7 {
        Found::Door
    } else {
        return None;
    };
    Some((what, it))
}

/// Whether the file of the house has bars in front of this window.
pub(super) fn has_bars(window: &Opening, slabs: &[Slab]) -> bool {
    slabs.iter().any(|it| is_a_bar_of(it, window))
}

/// Whether this part is one of the bars in front of a window.
fn is_a_bar_of(slab: &Slab, window: &Opening) -> bool {
    let way = slab.middle - window.front;
    let is_thin = slab.half[1] < BAR;
    is_thin
        && way.dot(window.wall.out).abs() < 0.15
        && way.dot(window.wall.right).abs() < window.half.x
        && way.y.abs() < window.half.y
}

fn frame_of(panes: Panes) -> Paint {
    match panes {
        Panes::Sliding => Paint::new(ALUMINIUM, Stuff::Plain),
        Panes::Louvres | Panes::Bare => Paint::new(OLD_WOOD, Stuff::Wood),
    }
}

fn add_window(new: &mut Pieces, it: &Opening, panes: Panes) {
    let (frame, half, (wide, out)) = (frame_of(panes), it.half, FRAME);
    for side in [-1.0, 1.0] {
        let post = Vec3::new(wide, 2.0 * (half.y + wide), out);
        new.on_a_wall(it.wall, it.at(side * (half.x + wide / 2.0), 0.0, 0.0), post, frame);
        let rail = Vec3::new(2.0 * half.x, wide, out);
        new.on_a_wall(it.wall, it.at(0.0, side * (half.y + wide / 2.0), 0.0), rail, frame);
    }
    let sill = Vec3::new(2.0 * half.x + 0.26, 0.07, 0.13);
    let concrete = Paint::new(CONCRETE, Stuff::Concrete);
    new.on_a_wall(it.wall, it.at(0.0, -half.y - wide - 0.035, -0.02), sill, concrete);
    add_panes(new, it, panes);
}

/// What closes a window or the door of a balcony, with a post in the middle of a wide one.
fn add_panes(new: &mut Pieces, it: &Opening, panes: Panes) {
    let (frame, half, (wide, out)) = (frame_of(panes), it.half, FRAME);
    let halves: &[f32] = if half.x > 0.42 { &[-1.0, 1.0] } else { &[0.0] };
    if halves.len() == 2 {
        // It stands before the slats.
        let post = Vec3::new(wide * 0.8, 2.0 * half.y, out * 1.1);
        new.on_a_wall(it.wall, it.at(0.0, 0.0, 0.0), post, frame);
    }
    let glass = Paint::new(GLASS, Stuff::Glass);
    let pane = half.x / halves.len() as f32;
    for side in halves {
        let middle = side * pane;
        match panes {
            Panes::Louvres => {
                let slats = (2.0 * half.y / GLASS_SLAT).round().max(2.0) as u16;
                for slat in 0..slats {
                    let foot = 2.0 * half.y * f32::from(slat) / f32::from(slats) - half.y;
                    let (low, high) = (foot + 0.01, foot + GLASS_SLAT * 0.95);
                    let (left, right) = (middle - pane, middle + pane);
                    let corners = [
                        it.at(left, low, 0.045),
                        it.at(right, low, 0.045),
                        it.at(right, high, 0.006),
                        it.at(left, high, 0.006),
                    ];
                    new.face(corners, glass);
                }
            }
            Panes::Sliding => {
                let out = if *side > 0.0 { 0.012 } else { 0.028 };
                let size = Vec3::new(2.0 * pane, 2.0 * half.y, out);
                new.on_a_wall(it.wall, it.at(middle, 0.0, 0.0), size, glass);
            }
            Panes::Bare => {}
        }
    }
}

/// Bars from the top to the bottom, and two across.
fn add_grille(new: &mut Pieces, it: &Opening) {
    const THIN: f32 = 0.014;
    let iron = Paint::new(IRON, Stuff::Iron);
    let bars = (2.0 * it.half.x / BARS).round().max(2.0) as u16;
    for bar in 0..=bars {
        let right = it.half.x * (2.0 * f32::from(bar) / f32::from(bars) - 1.0);
        let size = Vec3::new(THIN, 2.0 * it.half.y + 0.06, THIN);
        new.on_a_wall(it.wall, it.at(right, 0.0, 0.075), size, iron);
    }
    for up in [-0.62, 0.62] {
        let size = Vec3::new(2.0 * it.half.x + 0.06, THIN * 1.6, THIN);
        new.on_a_wall(it.wall, it.at(0.0, up * it.half.y, 0.085), size, iron);
    }
}

/// A slab of concrete that keeps the rain and the sun off a window.
fn add_hood(new: &mut Pieces, it: &Opening) {
    let concrete = Paint::new(CONCRETE, Stuff::Concrete);
    let size = Vec3::new(2.0 * it.half.x + 0.44, 0.07, 0.34);
    new.on_a_wall(it.wall, it.at(0.0, it.half.y + 0.17, -0.02), size, concrete);
}

fn add_door_frame(new: &mut Pieces, it: &Opening) {
    let wood = Paint::new(OLD_WOOD, Stuff::Wood);
    let (half, wide) = (it.half, 0.08);
    for side in [-1.0, 1.0] {
        let post = Vec3::new(wide, 2.0 * half.y + wide, 0.05);
        new.on_a_wall(it.wall, it.at(side * (half.x + wide / 2.0), wide / 2.0, -0.01), post, wood);
    }
    let head = Vec3::new(2.0 * half.x, wide, 0.05);
    new.on_a_wall(it.wall, it.at(0.0, half.y + wide / 2.0, -0.01), head, wood);
    let step = Vec3::new(2.0 * half.x + 0.1, 0.045, 0.16);
    let concrete = Paint::new(CONCRETE, Stuff::Concrete);
    new.on_a_wall(it.wall, it.at(0.0, -half.y + 0.02, -0.02), step, concrete);
}

/// A plate with a handle, and three hinges on the other side.
fn add_handle(new: &mut Pieces, it: &Opening) {
    let metal = Paint::new(ALUMINIUM, Stuff::Plain);
    let side = it.half.x - 0.09;
    new.on_a_wall(it.wall, it.at(side, -0.05, 0.0), Vec3::new(0.05, 0.2, 0.012), metal);
    new.on_a_wall(it.wall, it.at(side - 0.04, -0.02, 0.03), Vec3::new(0.13, 0.022, 0.022), metal);
    for up in [-0.72, 0.0, 0.72] {
        let at = it.at(-it.half.x + 0.01, up * it.half.y, 0.0);
        new.on_a_wall(it.wall, at, Vec3::new(0.035, 0.11, 0.02), metal.times(0.5));
    }
}

/// Slats that lean outwards, on one leaf of a shutter.
fn add_slats(new: &mut Pieces, it: &Opening, leaf: &Slab) {
    const EDGE: f32 = 0.055;
    const OUT: f32 = 0.028;
    let paint = Paint { color: leaf.color, stuff: Stuff::Wood };
    let wide = it.half.x - EDGE;
    let slats = ((2.0 * (it.half.y - EDGE)) / WOOD_SLAT).floor().max(1.0) as u16;
    for slat in 0..slats {
        let share = |slat: u16| f32::from(slat) / f32::from(slats) * 2.0 - 1.0;
        let up = |slat: u16| share(slat) * (it.half.y - EDGE);
        let (low, high) = (up(slat), up(slat + 1));
        // The slat above throws its shadow on the top of this one.
        let (lit, out) = (low.lerp(high, 0.68), OUT.lerp(0.003, 0.68));
        let foot = [it.at(-wide, low, OUT), it.at(wide, low, OUT)];
        let fold = [it.at(-wide, lit, out), it.at(wide, lit, out)];
        let head = [it.at(-wide, high, 0.003), it.at(wide, high, 0.003)];
        new.face([foot[0], foot[1], fold[1], fold[0]], paint);
        new.face([fold[0], fold[1], head[1], head[0]], paint.times(0.42));
        let back = [it.at(-wide, low, 0.0), it.at(wide, low, 0.0)];
        new.face([back[0], back[1], foot[1], foot[0]], paint.times(0.25));
    }
    // Under a hinge, the leaf is thicker.
    for (right, up, size) in [
        (it.half.x - EDGE / 2.0, 0.0, Vec3::new(EDGE, 2.0 * it.half.y, OUT)),
        (-it.half.x + EDGE / 2.0, 0.0, Vec3::new(EDGE, 2.0 * it.half.y, OUT)),
        (0.0, it.half.y - EDGE / 2.0, Vec3::new(2.0 * wide, EDGE, OUT)),
        (0.0, -it.half.y + EDGE / 2.0, Vec3::new(2.0 * wide, EDGE, OUT)),
    ] {
        new.on_a_wall(it.wall, it.at(right, up, 0.0), size, paint.times(1.06));
    }
}

/// A cloth with folds, drawn to one side of an open door.
fn add_curtain(new: &mut Pieces, it: &Opening, colors: [Color; 2]) {
    const FOLDS: u16 = 5;
    const STEPS: u16 = 4;
    const DEEP: f32 = 0.028;
    let (left, width) = (-it.half.x + 0.02, it.half.x * 1.5);
    let steps = FOLDS * STEPS;
    let turn = |step: u16| f32::from(step) / f32::from(STEPS) * TAU;
    let steep = DEEP * TAU * f32::from(FOLDS) / width;
    let light = |step: u16| {
        (it.wall.out + it.wall.right * steep * turn(step).sin()).normalize_or(it.wall.out)
    };
    // From its top to its hem, with a band of the other colour near the hem.
    let ups = [it.half.y - 0.03, -it.half.y * 0.45, -it.half.y * 0.62, -it.half.y + 0.16];
    for (band, up) in ups.windows(2).enumerate() {
        let paint = Paint::new(colors[band % 2], Stuff::Plain);
        for step in 0..steps {
            let at = |step: u16, up: f32| {
                let right = left + width * f32::from(step) / f32::from(steps);
                it.at(right, up, 0.035 + DEEP * turn(step).cos())
            };
            let next = step + 1;
            new.bent_face(
                [at(step, up[1]), at(next, up[1]), at(next, up[0]), at(step, up[0])],
                [light(step), light(next), light(next), light(step)],
                paint,
            );
        }
    }
}
