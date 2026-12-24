//! Rain, dust and clouds that move over the player.

use bevy::{
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
};

use super::{Air, LATERITE_DUST, StreetLight};
use crate::{
    clouds::{FAIR, STORM},
    daylight::SKY_DAY,
    mirror::{Eye, not_mirrored},
    quality::QualityChoice,
    showers::Shower,
    view::CREAM,
    wet::{FadesNear, InTheAir},
};

// The approved colours, from `style/palette.toml` in the `benskin-assets` repository.
const ASPHALT: Color = Color::srgb_u8(0x4a, 0x4a, 0x4f);
/// A smaller change of the water is not seen, and costs an upload.
const SMALLEST_CHANGE: f32 = 0.004;
/// How fast the clouds turn around the player, in radians per second.
const DRIFT: f32 = 0.004;
const RAIN: Shower = Shower {
    // Each tier changes it.
    count: 50,
    tile: Vec3::new(8.0, 5.0, 8.0),
    layers: 2,
    length: 0.7,
    width: 0.02,
    velocity: Vec3::new(1.5, -13.0, 0.0),
};
/// Dust that the wind blows low across the street before the rain.
const DUST: Shower = Shower {
    count: 12,
    tile: Vec3::new(12.0, 2.5, 12.0),
    layers: 1,
    length: 0.7,
    width: 0.03,
    velocity: Vec3::new(8.0, 0.0, 1.0),
};
/// Nobody sees anything weaker than this, so it is not drawn.
const TOO_FAINT: f32 = 0.02;

/// A shower around the camera, its colour by day, and how strong it is in the air.
#[derive(Component)]
pub(super) struct Falling {
    shower: &'static Shower,
    color: Color,
    strength: fn(&Air) -> f32,
}

/// The shower whose drops each tier counts.
#[derive(Component)]
pub(super) struct Rain;

/// Clouds around the camera, their colour, and how well they show in the air.
#[derive(Component)]
pub(super) struct Drifting {
    color: Color,
    strength: fn(&Air) -> f32,
}

pub(super) fn spawn_showers(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<InTheAir>>,
) {
    let rain = Falling { shower: &RAIN, color: SKY_DAY, strength: |air| 0.45 * air.rain };
    let dust = Falling { shower: &DUST, color: LATERITE_DUST, strength: |air| 0.7 * air.wind };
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
            MeshMaterial3d(materials.add(InTheAir { base, extension: FadesNear {} })),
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

/// `CloudsViewPlugin` gives them their shapes.
pub(super) fn spawn_clouds(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // One kind goes back into the sky before the other comes out: both at once would cost the
    // triangles of 30 clouds more.
    let fair = Drifting { color: CREAM, strength: |air| air.fair - air.storm };
    let storm = Drifting { color: ASPHALT, strength: |air| air.storm - air.fair };
    for (name, clouds, drifting) in [("Fair clouds", FAIR, fair), ("Dark clouds", STORM, storm)] {
        let material = StandardMaterial {
            perceptual_roughness: 1.0,
            // The clouds are further away than the haze lets anything show.
            fog_enabled: false,
            ..default()
        };
        commands.spawn((
            Name::new(name),
            clouds,
            MeshMaterial3d(materials.add(material)),
            NotShadowCaster,
            NotShadowReceiver,
            Visibility::Hidden,
            drifting,
        ));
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
        place.translation = falling.shower.place(middle, time.elapsed_secs());
        if let Some(mut material) = materials.get_mut(&material.0) {
            // Nothing lights these thin lines, so they take the light of the street from here.
            let color = falling.color.to_linear().to_vec3() * light.level();
            material.base.base_color = LinearRgba::from_vec3(color).with_alpha(strength).into();
        }
    }
}

/// Clouds come out of the colour of the sky, and go back into it.
pub(super) fn move_clouds(
    time: Res<Time>,
    air: Res<Air>,
    light: Res<StreetLight>,
    camera: Single<&Transform, (Eye, Without<Drifting>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut clouds: Query<(
        &Drifting,
        &MeshMaterial3d<StandardMaterial>,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    for (drifting, material, mut place, mut visibility) in &mut clouds {
        let strength = (drifting.strength)(&air);
        let shown = if strength < TOO_FAINT { Visibility::Hidden } else { Visibility::Inherited };
        visibility.set_if_neq(shown);
        place.translation = camera.translation;
        place.rotate_y(DRIFT * time.delta_secs());
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.base_color = (drifting.color.to_linear() * strength).with_alpha(1.0).into();
            material.emissive = light.sky * (1.0 - strength);
        }
    }
}
