//! What people fix to the walls of a house: a meter, a pipe, a dish, coolers, and holes for the air.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    Dress,
    pieces::{Paint, Pieces, Wall},
    slab::Slab,
    windows::{Kind, Opening},
};
use crate::finish::Stuff;

const PLASTIC: Color = Color::srgb_u8(0xdd, 0xdb, 0xd2);
const GREY_PLASTIC: Color = Color::srgb_u8(0x8d, 0x8f, 0x8d);
const CABLE: Color = Color::srgb_u8(0x2b, 0x29, 0x28);
const SHADOW: Color = Color::srgb_u8(0x2a, 0x26, 0x24);
/// The outside of a cooler: its width, its height and its depth, in metres.
const COOLER: Vec3 = Vec3::new(0.78, 0.52, 0.28);
/// A window whose middle is higher than this is upstairs, in metres.
const UPSTAIRS: f32 = 3.8;
/// One window in so many upstairs has a cooler.
const COOLED: usize = 3;

pub(super) fn add(new: &mut Pieces, slabs: &[Slab], openings: &[Opening], dress: Dress) {
    let Some(body) = body(slabs) else { return };
    let front = Wall::new(Vec3::Z);
    let half = body.half_along(Vec3::X);
    let face = body.middle.z + body.half_along(Vec3::Z);
    let on_the_front = |right: f32, up: f32| Vec3::new(body.middle.x + right, up, face);
    // Whether nothing else is there: half of the width to keep free, and from which height to which.
    let is_free = |right: f32, wide: f32, ups: [f32; 2]| {
        openings.iter().filter(|it| it.wall.out.z > 0.9).all(|it| {
            let far = (it.front.x - body.middle.x - right).abs() > it.half.x + wide + 0.1;
            far || it.front.y - it.half.y > ups[1] || it.front.y + it.half.y < ups[0]
        })
    };
    if dress.is_masonry {
        for door in openings.iter().filter(|it| it.kind == Kind::Door && it.wall.out.z > 0.9) {
            if body.top() > door.front.y + door.half.y + 0.55 {
                add_air_holes(new, door);
            }
        }
    }
    if dress.has_current {
        let places = [half - 0.4, -half + 0.45, half - 0.8, -half + 0.9];
        let low = body.foot().max(0.2);
        if let Some(right) = places.into_iter().find(|&at| is_free(at, 0.15, [1.2, 2.4])) {
            add_meter(new, front, on_the_front(right, 1.55), body.top() - 0.05);
        }
        let grey = Paint::new(GREY_PLASTIC, Stuff::Plain);
        for side in [-1.0, 1.0] {
            let height = body.top() - low;
            let at = Vec3::new(body.middle.x + side * (half - 0.07), low + height / 2.0, face);
            new.on_a_wall(front, at, Vec3::new(0.075, height, 0.075), grey);
        }
    }
    if dress.has_coolers {
        let upstairs = openings
            .iter()
            .filter(|it| it.kind == Kind::Window && it.front.y > UPSTAIRS && it.wall.out.z > -0.5);
        for window in upstairs.step_by(COOLED) {
            let up = -window.half.y - 0.2 - COOLER.y / 2.0;
            add_cooler(new, window.wall, window.at(window.half.x * 0.3, up, -0.05));
        }
    }
    if dress.has_dish {
        let side = Wall::new(Vec3::X);
        let at = Vec3::new(body.middle.x + half, body.top() - 0.55, face - 0.5);
        add_dish(new, side, at);
    }
}

/// The largest upright part: the walls.
fn body(slabs: &[Slab]) -> Option<Slab> {
    let room = |it: &Slab| it.half.iter().product::<f32>();
    let is_a_body = |it: &&Slab| {
        it.is_upright() && it.half_along(Vec3::Y) > 1.0 && it.half[0] > 0.8 && it.foot() < 1.6
    };
    slabs.iter().filter(is_a_body).max_by(|one, other| room(one).total_cmp(&room(other))).copied()
}

/// The box of the electricity, and its cable up the wall.
fn add_meter(new: &mut Pieces, wall: Wall, at: Vec3, top: f32) {
    let (grey, dark) = (Paint::new(GREY_PLASTIC, Stuff::Plain), Paint::new(CABLE, Stuff::Plain));
    new.on_a_wall(wall, at, Vec3::new(0.24, 0.36, 0.13), grey);
    new.on_a_wall(wall, at + wall.at(0.0, 0.06, 0.13), Vec3::new(0.15, 0.1, 0.01), dark);
    let height = top - at.y - 0.18;
    if height > 0.1 {
        let up = 0.18 + height / 2.0;
        new.on_a_wall(wall, at + wall.at(0.05, up, 0.0), Vec3::new(0.025, height, 0.025), dark);
    }
}

/// A row of holes in the wall, with bars of concrete.
fn add_air_holes(new: &mut Pieces, door: &Opening) {
    const HOLES: u16 = 3;
    const SIZE: f32 = 0.2;
    let (dark, bar) = (Paint::new(SHADOW, Stuff::Plain), Paint::new(PLASTIC, Stuff::Concrete));
    let up = door.half.y + 0.33;
    let width = SIZE * f32::from(HOLES);
    new.on_a_wall(door.wall, door.at(0.0, up, 0.0), Vec3::new(width, SIZE, 0.006), dark);
    for hole in 0..=2 * HOLES {
        let right = width * (f32::from(hole) / f32::from(2 * HOLES) - 0.5);
        let wide = if hole % 2 == 0 { 0.045 } else { 0.022 };
        new.on_a_wall(door.wall, door.at(right, up, 0.0), Vec3::new(wide, SIZE, 0.035), bar);
    }
    for row in [-1.0, 0.0, 1.0] {
        let high = if row == 0.0 { 0.022 } else { 0.04 };
        let at = door.at(0.0, up + row * SIZE / 2.0, 0.0);
        new.on_a_wall(door.wall, at, Vec3::new(width + 0.045, high, 0.034), bar);
    }
}

/// A box with a round fan behind a grille.
fn add_cooler(new: &mut Pieces, wall: Wall, at: Vec3) {
    const BLADES: u16 = 16;
    const RADIUS: f32 = 0.2;
    let (white, dark) = (Paint::new(PLASTIC, Stuff::Plain), Paint::new(SHADOW, Stuff::Plain));
    let front = at + wall.out * (COOLER.z + 0.004) - wall.right * 0.12;
    new.on_a_wall(wall, at, COOLER, white);
    let corner = |step: u16| {
        let turn = Vec2::from_angle(f32::from(step) / f32::from(BLADES) * TAU) * RADIUS;
        front + wall.at(turn.x, turn.y, 0.0)
    };
    for step in (0..BLADES).step_by(2) {
        new.face([front, corner(step), corner(step + 1), corner(step + 2)], dark);
    }
    for up in [-0.1, 0.0, 0.1] {
        let size = Vec3::new(2.0 * RADIUS, 0.014, 0.012);
        new.on_a_wall(wall, front + Vec3::Y * up, size, white.times(0.8));
    }
    for side in [-0.28, 0.28] {
        let leg = at + wall.at(side, -COOLER.y / 2.0 - 0.02, 0.0);
        new.on_a_wall(wall, leg, Vec3::new(0.03, 0.04, COOLER.z), dark);
    }
}

/// A dish on an arm, that looks up at a satellite.
fn add_dish(new: &mut Pieces, wall: Wall, at: Vec3) {
    const SIDES: u16 = 18;
    const RADIUS: f32 = 0.3;
    let (white, dark) = (Paint::new(PLASTIC, Stuff::Plain), Paint::new(GREY_PLASTIC, Stuff::Plain));
    new.on_a_wall(wall, at, Vec3::new(0.16, 0.2, 0.02), dark);
    new.on_a_wall(wall, at, Vec3::new(0.04, 0.04, 0.36), dark);
    let look = (Vec3::Y + wall.out * 0.5 + Vec3::Z * 0.8).normalize();
    let (one, other) = look.any_orthonormal_pair();
    let middle = at + wall.out * 0.4;
    let ring = |step: u16, share: f32| {
        let turn = Vec2::from_angle(f32::from(step) / f32::from(SIDES) * TAU) * RADIUS * share;
        middle + one * turn.x + other * turn.y + look * 0.09 * share * share
    };
    for step in (0..SIDES).step_by(2) {
        let (a, b, c) = (ring(step, 1.0), ring(step + 1, 1.0), ring(step + 2, 1.0));
        new.face([middle, a, b, c], white);
        new.face([middle, c, b, a], white.times(0.6));
    }
    let arm = [look * 0.17, one * 0.01, other * 0.01];
    new.board(middle + look * 0.17, arm, Vec3::ZERO, dark);
    new.board(middle + look * 0.34, [look * 0.04, one * 0.03, other * 0.03], Vec3::ZERO, white);
}
