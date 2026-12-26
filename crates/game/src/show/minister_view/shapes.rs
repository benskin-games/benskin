//! The shapes of a fishing rod and of who holds it. The rod looks towards `-z`.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::{
    figure::{body as over_rings, plain, someone},
    soup::Soup,
    view::{BIKE_RED, CREAM},
};

const BAMBOO: Color = Color::srgb_u8(0xb5, 0x95, 0x55);
/// What the one who fishes wears, until his model is there.
const SHIRT: Color = Color::srgb_u8(0x4d, 0x6b, 0x78);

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
    fn the_rod_reaches_far_and_costs_little() {
        let rod = rod();
        let bounds = rod.get_aabb().unwrap();
        assert!(bounds.min().z < -3.0 && bounds.max().y > 2.0, "{bounds:?}");
        assert!(triangles(&rod) < 150);
    }
}
