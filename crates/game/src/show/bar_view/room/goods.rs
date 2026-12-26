//! What the landlady sells, and what keeps it cold: shelves, bottles, the fridge and the loudspeakers.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::{ASIDE, BACK, COUNTER, DARK_WOOD, FRONT, Parts, TABLES, glass, plain, shines};
use crate::{
    bar_view::{shapes::Shapes, surfaces::Surfaces},
    view::{BIKE_RED, CHARCOAL, CREAM, RIPE_PLANTAIN},
};

const GREEN_GLASS: Color = Color::srgb_u8(0x1f, 0x4a, 0x2a);
const BROWN_GLASS: Color = Color::srgb_u8(0x54, 0x2c, 0x12);

/// A large bottle of beer: the radius and the height of each ring.
const BEER: [(f32, f32); 9] = [
    (0.0, 0.0),
    (0.034, 0.0),
    (0.038, 0.006),
    (0.038, 0.165),
    (0.031, 0.195),
    (0.0155, 0.235),
    (0.0135, 0.285),
    (0.0155, 0.288),
    (0.0, 0.296),
];
/// A bottle of something stronger.
const STRONG: [(f32, f32); 8] = [
    (0.0, 0.0),
    (0.041, 0.0),
    (0.043, 0.008),
    (0.041, 0.15),
    (0.016, 0.185),
    (0.0145, 0.235),
    (0.0175, 0.238),
    (0.0, 0.262),
];

/// The boards of the shelves: on the left wall behind the counter, and on the back wall.
const SHELVES: [f32; 3] = [1.25, 1.62, 1.99];

pub(super) fn bottles(parts: &mut Parts, surfaces: &Surfaces) {
    let mut boards = Shapes::default();
    let [mut green, mut brown, mut clear, mut labels, mut caps] = [0; 5].map(|_| Shapes::default());
    let mut number = 0_u32;
    let mut stand = |at: Vec3| {
        number += 1;
        // Nobody puts bottles in a perfect row.
        let shift = |by: u32| (number.wrapping_mul(by) % 17) as f32 / 17.0 - 0.5;
        let at = at + Vec3::new(shift(7), 0.0, shift(5)) * 0.022;
        let place = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(shift(3)));
        let (glass, profile, label): (_, &[_], _) = match number % 7 {
            0 | 3 => (&mut brown, &BEER, (0.0385, 0.05, 0.125)),
            5 => (&mut clear, &STRONG, (0.0432, 0.03, 0.11)),
            6 => (&mut brown, &STRONG, (0.0432, 0.03, 0.11)),
            _ => (&mut green, &BEER, (0.0385, 0.05, 0.125)),
        };
        glass.turned(place, profile, 14);
        let (wide, from, until) = label;
        labels.turned(
            place,
            &[(wide - 0.003, from), (wide, from), (wide, until), (wide - 0.003, until)],
            14,
        );
        let top = profile[profile.len() - 1].1;
        let cap = place * Transform::from_xyz(0.0, top - 0.014, 0.0);
        caps.turned(cap, &[(0.0, 0.0), (0.0165, 0.0), (0.0155, 0.014), (0.0, 0.016)], 10);
    };
    for up in SHELVES {
        let on_the_left = Vec3::new(-ASIDE + 0.17, up, -1.6);
        boards.cuboid(on_the_left, Vec3::new(0.22, 0.03, 1.7), 0.006);
        for at in 0..13 {
            stand(Vec3::new(-ASIDE + 0.18, up + 0.015, -2.36 + at as f32 * 0.127));
        }
        let on_the_back = Vec3::new(0.05, up, BACK + 0.17);
        boards.cuboid(on_the_back, Vec3::new(2.1, 0.03, 0.22), 0.006);
        for at in 0..16 {
            stand(Vec3::new(-0.92 + at as f32 * 0.129, up + 0.015, BACK + 0.18));
        }
        for x in [-0.96, 1.06] {
            let hold = Vec3::new(x, up - 0.09, BACK + 0.12);
            boards.cuboid(hold, Vec3::new(0.03, 0.16, 0.14), 0.006);
        }
        for z in [-2.4, -0.8] {
            let hold = Vec3::new(-ASIDE + 0.12, up - 0.09, z);
            boards.cuboid(hold, Vec3::new(0.14, 0.16, 0.03), 0.006);
        }
    }
    // On the counter and on the tables.
    for (x, z) in [(-2.55, -0.62), (-2.42, -0.55), (-2.5, -0.45)] {
        stand(Vec3::new(x, COUNTER, z));
    }
    for (table, x, z) in [(0, 0.12, 0.05), (0, -0.16, 0.14), (0, 0.02, -0.17), (1, 0.1, 0.1)] {
        stand(TABLES[table] + Vec3::new(x, TABLE_TOP, z));
    }
    parts.add(boards, 1.1, surfaces.wood(DARK_WOOD));
    parts.add(green, 1.0, glass(GREEN_GLASS));
    parts.add(brown, 1.0, glass(BROWN_GLASS));
    parts.add(clear, 1.0, glass(Color::srgb_u8(0xb8, 0xc4, 0xb4)));
    parts.add(labels, 1.0, plain(RIPE_PLANTAIN, 0.7));
    let tin = StandardMaterial { metallic: 0.6, ..plain(Color::srgb_u8(0xc8, 0xa8, 0x4a), 0.35) };
    parts.add(caps, 1.0, tin);
}

/// The top of the plastic table of the terrace.
const TABLE_TOP: f32 = 0.73;

/// The fridge and the loudspeakers.
pub(super) fn machines(parts: &mut Parts) {
    let fridge = Vec3::new(-1.75, 0.0, BACK + 0.4);
    let mut body = Shapes::default();
    for x in [-0.33, 0.33] {
        body.cuboid(fridge + Vec3::new(x, 0.95, 0.0), Vec3::new(0.05, 1.8, 0.62), 0.018);
    }
    body.cuboid(fridge + Vec3::new(0.0, 0.16, 0.0), Vec3::new(0.7, 0.26, 0.62), 0.02);
    body.cuboid(fridge + Vec3::new(0.0, 1.74, 0.0), Vec3::new(0.72, 0.3, 0.64), 0.025);
    body.cuboid(fridge + Vec3::new(0.0, 0.95, -0.28), Vec3::new(0.68, 1.6, 0.05), 0.01);
    parts.add(body, 1.0, StandardMaterial { reflectance: 0.6, ..plain(BIKE_RED, 0.3) });
    let mut light = Shapes::default();
    light.cuboid(fridge + Vec3::new(0.0, 0.94, -0.245), Vec3::new(0.6, 1.28, 0.01), 0.004);
    parts.add(light, 1.0, shines(Color::srgb_u8(0xc8, 0xe4, 0xf0), 0.8));
    let [mut racks, mut cold, mut names] = [0; 3].map(|_| Shapes::default());
    for up in [0.32, 0.66, 1.0, 1.32] {
        racks.cuboid(fridge + Vec3::new(0.0, up, 0.0), Vec3::new(0.62, 0.012, 0.48), 0.004);
        for x in 0..6 {
            for z in 0..2 {
                let at = fridge
                    + Vec3::new(-0.24 + x as f32 * 0.096, up + 0.006, 0.04 + z as f32 * 0.11);
                let place = Transform::from_translation(at);
                cold.turned(place, &BEER, 12);
                names.turned(
                    place,
                    &[(0.036, 0.05), (0.0385, 0.05), (0.0385, 0.12), (0.036, 0.12)],
                    12,
                );
            }
        }
    }
    parts.add(racks, 1.0, plain(CREAM, 0.4));
    parts.add(cold, 1.0, glass(GREEN_GLASS));
    parts.add(names, 1.0, plain(CREAM, 0.7));
    let mut handle = Shapes::default();
    let grip = fridge + Vec3::new(0.27, 0.0, 0.335);
    handle.bar(grip + Vec3::Y * 0.75, grip + Vec3::Y * 1.2, 0.012);
    parts.add(handle, 1.0, plain(CHARCOAL, 0.4));

    let [mut boxes, mut cones, mut rims] = [0; 3].map(|_| Shapes::default());
    // One pair hangs in the corners, turned to the tables.
    for (at, turn) in [
        (Vec3::new(-ASIDE + 0.32, 2.38, FRONT - 0.34), 2.35),
        (Vec3::new(ASIDE - 0.32, 2.38, FRONT - 0.34), -2.35),
    ] {
        let place = Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_y(turn) * Quat::from_rotation_x(0.25));
        boxes.turned_cuboid(place, Vec3::new(0.42, 0.62, 0.34), 0.02);
        for (up, wide) in [(-0.11, 0.15), (0.19, 0.075)] {
            let front = place
                * Transform::from_xyz(0.0, up, 0.17)
                    .with_rotation(Quat::from_rotation_x(FRAC_PI_2));
            let ring =
                [(wide, 0.0), (wide + 0.012, 0.012), (wide - 0.012, 0.016), (wide - 0.02, 0.002)];
            rims.turned(front, &ring, 24);
            let cone =
                [(wide - 0.015, 0.008), (wide * 0.4, 0.002), (wide * 0.36, 0.012), (0.0, 0.03)];
            cones.turned(front, &cone, 24);
        }
    }
    parts.add(boxes, 1.0, plain(CHARCOAL, 0.8));
    parts.add(cones, 1.0, plain(Color::srgb_u8(0x3a, 0x36, 0x34), 0.6));
    parts.add(
        rims,
        1.0,
        StandardMaterial { metallic: 0.5, ..plain(Color::srgb_u8(0x8a, 0x86, 0x80), 0.35) },
    );
}
