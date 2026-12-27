//! Rain and dust that move over the player.

use bevy::{light::NotShadowCaster, prelude::*};

use super::{Air, LATERITE_DUST, StreetLight};
use crate::{
    mirror::{Eye, not_mirrored},
    quality::QualityChoice,
    showers::Shower,
    travel::Stays,
    wet::{FadesNear, InTheAir},
};

/// A smaller change of the water is not seen, and costs an upload.
const SMALLEST_CHANGE: f32 = 0.004;
const RAIN: Shower = Shower {
    // Each tier changes it.
    count: 50,
    tile: Vec3::new(8.0, 5.0, 8.0),
    layers: 2,
    length: 0.8,
    width: 0.014,
    velocity: Vec3::new(2.2, -14.0, 0.0),
};
/// Dust that the wind blows low across the street before the rain.
const DUST: Shower = Shower {
    count: 12,
    tile: Vec3::new(12.0, 2.5, 12.0),
    layers: 1,
    length: 0.3,
    width: 0.014,
    velocity: Vec3::new(8.0, 0.0, 1.0),
};
/// Heavy rain is grey and almost white, not blue.
const DROPS: Color = Color::srgb_u8(0xc3, 0xce, 0xd4);
/// How far the strongest wind leans the rain over, in radians.
const MOST_LEAN: f32 = 0.35;
/// Nobody sees anything weaker than this, so it is not drawn.
const TOO_FAINT: f32 = 0.02;

/// A shower around the camera, its colour by day, and how strong it is in the air.
#[derive(Component)]
#[require(Stays)]
pub(super) struct Falling {
    shower: &'static Shower,
    color: Color,
    strength: fn(&Air) -> f32,
    /// How many of its drops fall, from 0 to 1.
    share: fn(&Air) -> f32,
}

/// The shower whose drops each tier counts.
#[derive(Component)]
pub(super) struct Rain;

pub(super) fn spawn_showers(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<InTheAir>>,
) {
    let rain = Falling {
        shower: &RAIN,
        color: DROPS,
        strength: |air| 0.42 * (3.0 * air.rain).min(1.0),
        share: |air| air.rain,
    };
    let dust = Falling {
        shower: &DUST,
        color: LATERITE_DUST,
        strength: |air| 0.7 * air.wind * (1.0 - (3.0 * air.rain).min(1.0)),
        share: |_| 1.0,
    };
    for (name, falling) in [("Rain", rain), ("Dust", dust)] {
        let base = StandardMaterial {
            base_color: falling.color.with_alpha(0.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        };
        let mut shower = commands.spawn((
            Name::new(name),
            Mesh3d(meshes.add(falling.shower.mesh())),
            MeshMaterial3d(materials.add(InTheAir { base, extension: FadesNear::default() })),
            NotShadowCaster,
            not_mirrored(),
            Visibility::Hidden,
            falling,
        ));
        if name == "Rain" {
            shower.insert(Rain);
        }
    }
}

/// Whether a change of the water is worth a new copy of its material.
pub(super) fn is_seen(now: f32, next: f32) -> bool {
    (now - next).abs() > SMALLEST_CHANGE || (now != next && (next == 0.0 || next == 1.0))
}

/// Gives the rain as many drops as the tier can pay for.
pub(super) fn thicken_the_rain(
    tier: Option<Res<QualityChoice>>,
    mut meshes: ResMut<Assets<Mesh>>,
    rain: Query<&Mesh3d, With<Rain>>,
) {
    let Some(tier) = tier.filter(DetectChanges::is_changed) else { return };
    for mesh in &rain {
        let shower = Shower { count: tier.level().settings().rain, ..RAIN };
        // The handle is ours, so the mesh is always there.
        let _ = meshes.insert(mesh.id(), shower.mesh());
    }
}

pub(super) fn move_showers(
    time: Res<Time>,
    air: Res<Air>,
    light: Res<StreetLight>,
    camera: Single<&Transform, (Eye, Without<Falling>)>,
    mut materials: ResMut<Assets<InTheAir>>,
    mut showers: Query<(&Falling, &MeshMaterial3d<InTheAir>, &mut Transform, &mut Visibility)>,
) {
    for (falling, material, mut place, mut visibility) in &mut showers {
        let strength = (falling.strength)(&air);
        if strength < TOO_FAINT {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        // The camera only sees what is ahead of it.
        let middle = camera.translation + *camera.forward() * falling.shower.tile.x;
        // The wind leans the whole shower over, around the place that the camera sees.
        let lean = Quat::from_rotation_z(MOST_LEAN * air.wind * air.rain);
        let upright = falling.shower.place(middle, time.elapsed_secs());
        place.translation = middle + lean * (upright - middle);
        place.rotation = lean;
        // Nothing lights these thin lines, so they take the light of the street from here.
        let color = falling.color.to_linear().to_vec3() * light.level();
        let next = (LinearRgba::from_vec3(color).with_alpha(strength), (falling.share)(&air));
        if materials.get(&material.0).is_some_and(|now| looks_other(now, next))
            && let Some(mut material) = materials.get_mut(&material.0)
        {
            (material.base.base_color, material.extension.shown.x) = (next.0.into(), next.1);
        }
    }
}

/// Whether a shower of this colour, with this share of its drops, looks other than it does now.
fn looks_other(now: &InTheAir, (color, share): (LinearRgba, f32)) -> bool {
    let shown = now.base.base_color.to_linear().to_f32_array();
    is_seen(now.extension.shown.x, share)
        || shown.into_iter().zip(color.to_f32_array()).any(|(now, next)| is_seen(now, next))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shower_waits_until_someone_would_see_the_change() {
        let grey = LinearRgba::new(0.5, 0.5, 0.5, 0.4);
        let mut now = InTheAir { base: Color::from(grey).into(), extension: FadesNear::default() };
        now.extension.shown.x = 0.6;
        assert!(!looks_other(&now, (grey, 0.6)));
        assert!(!looks_other(&now, (grey.with_alpha(0.401), 0.601)));
        assert!(looks_other(&now, (grey.with_alpha(0.41), 0.6)));
        assert!(looks_other(&now, (grey, 0.61)));
    }
}
