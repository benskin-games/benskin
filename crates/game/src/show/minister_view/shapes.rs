//! The shapes of the minister and of a fishing rod. All of them look towards `-z`.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::{
    figure::{body as over_rings, both, plain, someone},
    soup::Soup,
    view::{BIKE_RED, CHARCOAL, CREAM, RIPE_PLANTAIN},
};

/// The back of a catfish, and its belly.
const BACK: Color = Color::srgb_u8(0x5e, 0x66, 0x55);
const BELLY: Color = Color::srgb_u8(0xc9, 0xbd, 0x95);
const NAVY: Color = Color::srgb_u8(0x1c, 0x2a, 0x4e);
const BAMBOO: Color = Color::srgb_u8(0xb5, 0x95, 0x55);
/// What the one who fishes wears, until his model is there.
const SHIRT: Color = Color::srgb_u8(0x4d, 0x6b, 0x78);

/// Where the lower jaw turns, in metres.
pub(super) const HINGE: Vec3 = Vec3::new(0.0, 0.52, 0.0);
/// How many sides the large parts have.
const SIDES: u8 = 14;

/// Everything here is built towards `-x`, as the shapes of [`crate::figure`].
fn ahead(shape: &Soup) -> Mesh {
    let mut turned = Soup::default();
    turned.add(shape, Transform::from_rotation(Quat::from_rotation_y(-FRAC_PI_2)));
    turned.mesh()
}

fn ball(at: Vec3, radius: f32, color: Color) -> Soup {
    let rings = [-0.98, -0.7, 0.0, 0.7, 0.98_f32];
    let rings = rings.map(|up| {
        let wide = radius * (1.0 - up * up).sqrt();
        (at.x, at.y + radius * up, wide, wide)
    });
    let mut placed = Soup::default();
    placed.add(&over_rings(&rings, 8, color), Transform::from_xyz(0.0, 0.0, at.z));
    placed
}

/// A round frame of glasses, whose glass looks towards `-x`.
fn frame(at: Vec3) -> Soup {
    let round = Torus { minor_radius: 0.008, major_radius: 0.055 };
    let mesh = round.mesh().major_resolution(16).minor_resolution(5).build();
    let gold = RIPE_PLANTAIN.to_linear().to_f32_array();
    let mut placed = Soup::default();
    if let Some(frame) = Soup::read(&mesh, |_| gold) {
        let upright = Quat::from_rotation_z(FRAC_PI_2);
        placed.add(&frame, Transform::from_translation(at).with_rotation(upright));
    }
    placed
}

/// A catfish in a suit, from the hips up, with the water at 0. Its lower jaw is [`jaw`].
pub(super) fn body() -> Mesh {
    let suit = [
        (0.05, -0.60, 0.08, 0.12),
        (0.04, -0.25, 0.15, 0.19),
        (0.02, 0.02, 0.19, 0.23),
        (0.02, 0.18, 0.18, 0.23),
        (0.03, 0.33, 0.14, 0.23),
        (0.04, 0.42, 0.10, 0.16),
        (0.04, 0.47, 0.07, 0.10),
    ];
    let mut all = over_rings(&suit, SIDES, NAVY);
    let shirt = [
        (-0.115, 0.06, 0.055, 0.02),
        (-0.10, 0.20, 0.065, 0.055),
        (-0.07, 0.34, 0.065, 0.085),
        (-0.02, 0.45, 0.075, 0.10),
        (0.02, 0.50, 0.075, 0.105),
    ];
    all.join(over_rings(&shirt, SIDES, CREAM));
    let tie = [
        (-0.182, 0.05, 0.008, 0.006),
        (-0.182, 0.11, 0.014, 0.034),
        (-0.150, 0.33, 0.014, 0.020),
        (-0.130, 0.40, 0.012, 0.016),
        (-0.118, 0.42, 0.024, 0.030),
        (-0.095, 0.47, 0.018, 0.022),
    ];
    all.join(over_rings(&tie, 8, BIKE_RED));
    // One arm on his heart, one that asks.
    let sleeve = [
        (Vec3::new(0.03, 0.36, 0.19), 0.075),
        (Vec3::new(-0.03, 0.17, 0.30), 0.062),
        (Vec3::new(-0.17, 0.21, 0.33), 0.052),
    ];
    all.join(both(sleeve, 8, NAVY));
    let cuff = [
        (Vec3::new(-0.155, 0.205, 0.33), 0.045),
        (Vec3::new(-0.18, 0.215, 0.332), 0.046),
        (Vec3::new(-0.195, 0.222, 0.334), 0.042),
    ];
    all.join(both(cuff, 8, CREAM));
    let fin = [
        (Vec3::new(-0.18, 0.215, 0.332), 0.036),
        (Vec3::new(-0.27, 0.27, 0.36), 0.052),
        (Vec3::new(-0.36, 0.35, 0.39), 0.012),
    ];
    all.join(both(fin, 6, BACK));
    // The pin of someone important.
    all.join(ball(Vec3::new(-0.115, 0.31, 0.135), 0.018, RIPE_PLANTAIN));

    let head = [
        (0.09, 0.42, 0.10, 0.11),
        (0.09, 0.53, 0.12, 0.15),
        (0.03, 0.62, 0.12, 0.215),
        (-0.10, 0.645, 0.105, 0.255),
        (-0.23, 0.62, 0.085, 0.26),
        (-0.34, 0.585, 0.055, 0.225),
        (-0.39, 0.57, 0.025, 0.15),
    ];
    all.join(over_rings(&head, SIDES, BACK));
    let back_fin = [
        (0.16, 0.42, 0.05, 0.02),
        (0.21, 0.52, 0.07, 0.016),
        (0.22, 0.66, 0.05, 0.010),
        (0.24, 0.74, 0.015, 0.005),
    ];
    all.join(over_rings(&back_fin, 6, BACK));
    let long_whisker = [
        (Vec3::new(-0.34, 0.57, 0.13), 0.020),
        (Vec3::new(-0.44, 0.58, 0.26), 0.015),
        (Vec3::new(-0.47, 0.42, 0.36), 0.006),
    ];
    let short_whisker = [
        (Vec3::new(-0.33, 0.64, 0.08), 0.016),
        (Vec3::new(-0.42, 0.72, 0.14), 0.012),
        (Vec3::new(-0.46, 0.82, 0.21), 0.005),
    ];
    all.join(both(long_whisker, 5, BACK));
    all.join(both(short_whisker, 5, BACK));
    for side in [-1.0, 1.0] {
        all.join(ball(Vec3::new(-0.20, 0.725, 0.115 * side), 0.045, CREAM));
        all.join(ball(Vec3::new(-0.236, 0.73, 0.112 * side), 0.020, CHARCOAL));
        all.join(frame(Vec3::new(-0.255, 0.73, 0.112 * side)));
    }
    let bridge = [(-0.255, 0.73, 0.007, 0.055), (-0.255, 0.737, 0.007, 0.055)];
    all.join(over_rings(&bridge, 4, RIPE_PLANTAIN));
    ahead(&all)
}

/// The lower jaw, with [`HINGE`] at the origin.
pub(super) fn jaw() -> Mesh {
    let jaw = [
        (0.03, 0.02, 0.05, 0.15),
        (-0.12, 0.005, 0.055, 0.215),
        (-0.25, 0.005, 0.045, 0.22),
        (-0.34, 0.015, 0.03, 0.18),
        (-0.375, 0.022, 0.012, 0.12),
    ];
    ahead(&over_rings(&jaw, SIDES, BELLY))
}

/// A rod of bamboo in the right hand of someone at the origin, with its line and its red float.
pub(super) fn rod() -> Mesh {
    let hand = Vec3::new(-0.16, 0.86, 0.0);
    let tip = Vec3::new(-3.1, 2.35, 0.0);
    let on = |share: f32, sag: f32| hand.lerp(tip, share) - Vec3::Y * sag;
    let mut rod = Soup::tube(
        &[(on(-0.12, 0.0), 0.017), (on(0.3, 0.0), 0.014), (on(0.7, 0.03), 0.009), (tip, 0.004)],
        6,
        plain(BAMBOO),
    );
    let water = tip.with_y(-0.62);
    rod.join(Soup::tube(&[(water, 0.003), (tip, 0.003)], 3, plain(CREAM)));
    rod.join(ball(water, 0.04, BIKE_RED));
    let mut held = Soup::default();
    held.add(&rod, Transform::from_xyz(0.0, 0.0, -0.27));
    ahead(&held)
}

/// Someone who fishes, until his model is there. He looks towards `z`, as the models do.
pub(super) fn plain_angler() -> Mesh {
    someone(0.0, SHIRT)
}

#[cfg(test)]
mod tests {
    use bevy::camera::primitives::MeshAabb;

    use super::*;

    fn triangles(mesh: &Mesh) -> usize {
        mesh.indices().map_or(mesh.count_vertices(), |it| it.len()) / 3
    }

    #[test]
    fn the_minister_rises_from_the_water_and_looks_ahead() {
        let body = body();
        let bounds = body.get_aabb().unwrap();
        assert!(bounds.min().y < -0.4 && (0.7..0.9).contains(&bounds.max().y), "{bounds:?}");
        // His mouth is ahead of him, further than his back is behind.
        assert!(-bounds.min().z > bounds.max().z, "{bounds:?}");
        let count = triangles(&body) + triangles(&jaw());
        assert!(count < 1_800, "{count}");
    }

    #[test]
    fn the_rod_reaches_far_and_costs_little() {
        let rod = rod();
        let bounds = rod.get_aabb().unwrap();
        assert!(bounds.min().z < -3.0 && bounds.max().y > 2.0, "{bounds:?}");
        assert!(triangles(&rod) < 150);
    }
}
