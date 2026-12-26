//! The minister: a tilapia that stands in the water up to its suit, which is too small. He is built along his
//! own axes and then leans forward.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::sheets::{Rows, ball, between, sheet, surface, tube};
use crate::{
    soup::Soup,
    view::{BIKE_RED, CHARCOAL, CREAM, RIPE_PLANTAIN},
};

const SCALES: [Color; 3] = [
    Color::srgb_u8(0x8d, 0x9a, 0x8e),
    Color::srgb_u8(0x74, 0x84, 0x7b),
    Color::srgb_u8(0x60, 0x71, 0x69),
];
const FIN: Color = Color::srgb_u8(0xc9, 0x70, 0x5a);
const RAY: Color = Color::srgb_u8(0x8e, 0x44, 0x38);
const LIP: Color = Color::srgb_u8(0xd9, 0x9a, 0x86);
const THROAT: Color = Color::srgb_u8(0x5a, 0x14, 0x18);
const CLOTH: Color = Color::srgb_u8(0x22, 0x33, 0x5f);
const LAPEL: Color = Color::srgb_u8(0x33, 0x4a, 0x85);

/// His body from the tail to the mouth: how far along, then the height of its middle, half its height and
/// half its width.
const BODY: [(f32, [f32; 3]); 7] = [
    (-0.95, [0.0, 0.10, 0.05]),
    (-0.75, [0.0, 0.13, 0.08]),
    (-0.35, [0.0, 0.36, 0.20]),
    (0.15, [0.0, 0.52, 0.25]),
    (0.55, [-0.01, 0.42, 0.26]),
    (0.85, [-0.04, 0.26, 0.20]),
    (1.02, [-0.06, 0.13, 0.13]),
];
/// The suit goes from here to here along him.
const HEM: f32 = -0.42;
const NECK: f32 = 0.40;
const LONG: f32 = NECK - HEM;
/// How far the cloth is from the skin.
const LOOSE: f32 = 0.035;

/// How far his mouth points up, in radians, and how far he turns away: one sees that he is a fish.
const LEANS: f32 = 0.91;
const TURNS: f32 = 0.66;
/// His middle is this far above the water at 0. His tail stays under it.
const STANDS: f32 = 0.55;

/// A place on his skin or this far outside it. The angle is 0 at the belly and grows to his left side.
fn on(along: f32, angle: f32, off: f32) -> Vec3 {
    let [middle, high, wide] = between(&BODY, along);
    let (sin, cos) = angle.sin_cos();
    Vec3::new(along, sin * (wide + off), middle - cos * (high + off))
}

/// Turns his own axes, with the mouth along `x` and the back along `z`, to those of the game. He looks at
/// `-z`.
fn stands() -> Transform {
    let (sin, cos) = LEANS.sin_cos();
    let axes = Mat3::from_cols(Vec3::new(0.0, sin, -cos), Vec3::NEG_X, Vec3::new(0.0, cos, sin));
    Transform::from_xyz(0.0, STANDS, 0.0)
        .with_rotation(Quat::from_rotation_y(TURNS) * Quat::from_mat3(&axes))
}

/// Where his mouth is, and which way it opens: along `x` of its own mesh.
pub(super) fn mouth_place() -> Transform {
    let at = Transform::from_xyz(1.03, 0.0, -0.065).with_rotation(Quat::from_rotation_y(0.12));
    stands() * at
}

/// So many shares from 0 to 1, with both ends.
fn shares(steps: u8) -> impl Iterator<Item = f32> + Clone {
    (0..=steps).map(move |step| f32::from(step) / f32::from(steps))
}

/// How far the suit is open on each side of the belly, in radians, from the hem at 0 to the neck at 1.
fn gap(share: f32) -> f32 {
    let neck = ((share - 0.42) / 0.58).max(0.0).powf(1.1);
    0.10 + 0.62 * neck + 0.45 * (0.2 - share).max(0.0) / 0.2
}

/// The hem stands off a little.
fn flare(share: f32) -> f32 {
    0.05 * (1.0 - share).powi(3)
}

/// Cloth around him, open at the belly.
fn around(from: f32, to: f32, steps: (u8, u8), open: impl Fn(f32) -> (f32, f32)) -> Rows {
    let row = |share: f32| {
        let (gap, off) = open(share);
        let angle = move |around: f32| gap + (TAU - 2.0 * gap) * around;
        shares(steps.1).map(|it| on(from + (to - from) * share, angle(it), off)).collect()
    };
    shares(steps.0).map(row).collect()
}

fn skin() -> Soup {
    const SIDES: u8 = 20;
    let row = |share: f32| {
        let along = -0.95 + 1.97 * share;
        let angle = |side: u8| TAU * f32::from(side) / f32::from(SIDES);
        (0..SIDES).map(|side| on(along, angle(side), 0.0)).collect()
    };
    let rows: Rows = shares(26).map(row).collect();
    // Scales of three greys in no visible order, and a pale belly.
    surface(&rows, true, |row, side| {
        let is_belly = !(3..17).contains(&side);
        let tone = (row * 7 + side * 5 + row * side) % 3;
        if is_belly && tone > 0 { SCALES[0] } else { SCALES[tone] }
    })
}

fn suit() -> Soup {
    let mut all = sheet(
        &around(HEM, NECK, (10, 18), |share| (gap(share), LOOSE + flare(share))),
        0.022,
        CLOTH,
    );
    let collar = around(NECK, NECK + 0.10 * LONG, (3, 14), |share| {
        (0.10 + 0.25 * (1.0 - share), 0.03 + 0.02 * (1.0 - share))
    });
    all.join(sheet(&collar, 0.022, CREAM));
    // The shirt shows only where the suit is open, and under the collar.
    let shirt = |share: f32| {
        let along = HEM + 0.02 + (LONG * 1.05) * share;
        shares(8).map(|it| on(along, 2.2 * it - 1.1, 0.016)).collect()
    };
    all.join(sheet(&shares(10).map(shirt).collect(), 0.006, CREAM));
    all.join(tie());
    for side in [-1.0, 1.0] {
        all.join(lapel(side));
    }
    for share in [0.40, 0.25] {
        let [_, _, wide] = between(&BODY, HEM + LONG * share);
        let at = on(HEM + LONG * share, gap(share) + 0.09 / wide, LOOSE + 0.03 + flare(share));
        put(&mut all, &ball(Vec3::splat(0.032), 8, RIPE_PLANTAIN), at);
    }
    all
}

fn tie() -> Soup {
    let row = |share: f32| {
        let along = NECK + (0.05 - 0.80 * share) * LONG;
        let half = if share < 1.0 { 0.035 + 0.086 * share } else { 0.004 };
        let half = half / between(&BODY, along)[2];
        let bulge = (PI * share).sin();
        let place = |(angle, off)| on(along, angle, off);
        [(-half, 0.038 + 0.02 * bulge), (0.0, 0.054 + 0.03 * bulge), (half, 0.038 + 0.02 * bulge)]
            .map(place)
            .into_iter()
            .rev()
            .collect()
    };
    let mut tie = sheet(&shares(9).map(row).collect(), 0.014, BIKE_RED);
    let knot = ball(Vec3::new(0.055, 0.06, 0.045), 10, BIKE_RED);
    put(&mut tie, &knot, on(NECK + 0.06 * LONG, 0.0, 0.055));
    tie
}

/// The lapel on this side: -1 or 1.
fn lapel(side: f32) -> Soup {
    let row = |share: f32| {
        let down = 1.0 - 0.62 * share;
        let along = HEM + LONG * down;
        // Widest near the top, with a notch, and a point at the button.
        let wide = 0.02 + 0.40 * (PI * (0.12 + 0.88 * share)).sin().max(0.0).powf(0.8);
        let edge = gap(down);
        let row = [
            on(along, side * (edge - 0.02), LOOSE + 0.03),
            on(along + 0.02 * LONG, side * (edge + wide * 0.5), LOOSE + 0.05),
            on(along + 0.035 * LONG, side * (edge + wide), LOOSE + 0.034),
        ];
        // Rows go from the neck down here, so the points go the other way round.
        if side > 0.0 { row.into_iter().rev().collect() } else { row.to_vec() }
    };
    sheet(&shares(10).map(row).collect(), 0.012, LAPEL)
}

/// A fin from the points of `base` to those of `tips`, with a ray along each of them.
fn fin(base: &[Vec3], tips: &[Vec3]) -> Soup {
    let rows: Rows = base
        .iter()
        .zip(tips)
        .map(|(from, to)| shares(3).map(|share| from.lerp(*to, share)).collect())
        .collect();
    let mut all = sheet(&rows, 0.014, FIN);
    for (from, to) in base.iter().zip(tips) {
        let end = *to + (to - from) * 0.06;
        all.join(tube(&[(*from, 0.017), (from.lerp(*to, 0.6), 0.012), (end, 0.003)], 4, RAY));
    }
    all
}

/// A fin that opens like a hand of cards: where it starts, which way it goes and which way it opens.
/// `round` is how much shorter its edges are than its middle.
fn fan(
    at: Vec3,
    (way, opens): (Vec3, Vec3),
    (long, wide, thick): (f32, f32, f32),
    round: f32,
) -> Soup {
    let (way, opens) = (way.normalize(), opens.reject_from(way).normalize_or(Vec3::Z));
    let steps = shares(6).map(|share| 2.0 * share - 1.0);
    let base: Vec<_> = steps.clone().map(|it| at + opens * it * thick).collect();
    let tip = |it: f32| {
        let (sin, cos) = (it * wide).sin_cos();
        at + (way * cos + opens * sin) * long * (1.0 - round * it * it)
    };
    fin(&base, &steps.map(tip).collect::<Vec<_>>())
}

/// A sleeve from the shoulder to the cuff, and the fin that comes out of it.
fn arm(side: f32) -> Soup {
    let shoulder = on(0.22, side * 1.15, 0.0);
    // One fin asks for something, the other one explains.
    let (elbow, hand, points) = if side < 0.0 {
        (Vec3::new(-0.10, 0.20, -0.10), Vec3::new(-0.02, 0.40, -0.22), Vec3::new(0.3, 0.7, -0.5))
    } else {
        (Vec3::new(-0.10, 0.20, -0.10), Vec3::new(0.06, 0.40, -0.30), Vec3::new(0.7, 0.5, -0.4))
    };
    let to_side = |it: Vec3| it * Vec3::new(1.0, side, 1.0);
    let (elbow, hand) = (shoulder + to_side(elbow), shoulder + to_side(hand));
    let bend = |share: f32| {
        let (one, other) = (shoulder.lerp(elbow, share), elbow.lerp(hand, share));
        (one.lerp(other, share), 0.105 - 0.012 * share)
    };
    let mut all = tube(&shares(6).map(bend).collect::<Vec<_>>(), 10, CLOTH);
    let way = (hand - elbow).normalize();
    all.join(tube(&[(hand - way * 0.01, 0.078), (hand + way * 0.07, 0.08)], 10, CREAM));
    all.join(fan(hand + way * 0.05, (to_side(points), Vec3::X), (0.32, 0.75, 0.045), 0.25));
    all
}

fn eye(side: f32) -> Soup {
    const SIZE: f32 = 0.125;
    let looks = Vec3::new(0.30, side * 0.75, -0.45).normalize();
    let at = on(0.66, side * 2.05, -0.01);
    let mut all = Soup::default();
    let mut add = |soup: &Soup, ahead: f32| {
        let turned = Quat::from_rotation_arc(Vec3::Z, looks);
        all.add(soup, Transform::from_translation(at + looks * ahead * SIZE).with_rotation(turned));
    };
    let flat = |wide: f32, deep: f32| Vec3::new(wide, wide, deep) * SIZE;
    add(&ball(flat(1.0, 1.0), 14, CREAM), 0.0);
    add(&ball(flat(0.66, 0.41), 12, RIPE_PLANTAIN), 0.62);
    add(&ball(flat(0.42, 0.26), 10, CHARCOAL), 0.92);
    all
}

fn put(all: &mut Soup, part: &Soup, at: Vec3) {
    all.add(part, Transform::from_translation(at));
}

/// All of him but his mouth, with the water at 0.
pub(super) fn body() -> Mesh {
    let mut all = skin();
    all.join(suit());
    let tail = Vec3::new(-0.95, 0.0, 0.0);
    all.join(fan(tail, (Vec3::NEG_X, Vec3::Z), (0.48, 0.75, 0.09), -0.30));
    let back: Vec<_> =
        [-0.55, -0.35, -0.15, 0.05, 0.25, 0.42].map(|along| on(along, PI, -0.03)).to_vec();
    let tips = back.iter().zip([0.20, 0.32, 0.36, 0.36, 0.32, 0.20]);
    let tips: Vec<_> = tips.map(|(at, high)| at + Vec3::new(-0.16, 0.0, high + 0.05)).collect();
    all.join(fin(&back, &tips));
    for side in [-1.0, 1.0] {
        all.join(arm(side));
        all.join(eye(side));
    }
    let mut standing = Soup::default();
    standing.add(&all, stands());
    standing.mesh()
}

/// His thick lips around a dark throat. The mouth opens along `x`, at the origin.
pub(super) fn mouth() -> Mesh {
    const RADIUS: f32 = 0.105;
    const THICK: f32 = 0.055;
    let ring = |around: f32| {
        let (sin, cos) = (TAU * around).sin_cos();
        let out = Vec3::new(0.0, cos, sin);
        let lip = |side: u8| {
            let (up, off) = (TAU * f32::from(side) / 8.0).sin_cos();
            out * (RADIUS + THICK * off) + Vec3::X * THICK * 1.1 * up
        };
        (0..8).map(lip).collect()
    };
    let mut all = surface(&shares(18).map(ring).collect(), true, |_, _| LIP);
    put(&mut all, &ball(Vec3::new(0.03, RADIUS, RADIUS), 12, THROAT), Vec3::X * -0.012);
    all.mesh()
}

#[cfg(test)]
mod tests {
    use bevy::camera::primitives::MeshAabb;

    use super::*;

    #[test]
    fn his_tail_stays_in_the_water_and_he_costs_less_than_a_person() {
        let body = body();
        let bounds = body.get_aabb().unwrap();
        assert!((1.1..1.6).contains(&bounds.max().y), "{bounds:?}");
        // Where the fin of his tail starts, and where the suit ends.
        let height = |along: f32| (stands() * Vec3::new(along, 0.0, 0.0)).y;
        assert!(height(-0.95) < -0.15 && height(HEM) > 0.1);
        let triangles = |mesh: &Mesh| mesh.indices().map_or(0, |it| it.len()) / 3;
        let count = triangles(&body) + triangles(&mouth());
        assert!(count < 6_000, "{count}");
    }

    #[test]
    fn his_mouth_is_ahead_of_him_and_high() {
        let place = mouth_place();
        assert!(place.translation.y > 1.0 && place.translation.z < -0.3, "{place:?}");
        // It opens forwards and up.
        let way = place.rotation * Vec3::X;
        assert!(way.y > 0.5 && way.z < -0.2, "{way}");
    }

    /// A surface whose light comes from inside would be black from outside.
    #[test]
    fn every_part_looks_outwards() {
        let ball = tube(&[(Vec3::ZERO, 1.0), (Vec3::X, 1.0)], 8, FIN).mesh();
        let read = |id| ball.attribute(id).unwrap().as_float3().unwrap().to_vec();
        let (at, normals) = (read(Mesh::ATTRIBUTE_POSITION), read(Mesh::ATTRIBUTE_NORMAL));
        for (at, normal) in at.into_iter().zip(normals) {
            let out = (Vec3::from(at) - Vec3::X * 0.5) * Vec3::new(0.0, 1.0, 1.0);
            assert!(out.length() < 0.1 || out.dot(Vec3::from(normal)) > 0.0);
        }
    }
}
