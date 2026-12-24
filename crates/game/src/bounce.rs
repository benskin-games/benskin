//! The light that comes back up from the ground.
//!
//! In a real street, a wall in the shade is not dark: the bright ground in front of it lights it.
//! This light reaches walls, faces and the underside of roofs. It hardly touches the ground itself,
//! so it takes nothing from the light and dark sides that show a pothole.

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
};

use crate::{
    daylight::Daylight,
    mirror::BothCameras,
    sky::{LATERITE_DUST, StreetLight},
};

/// Share of the light on the ground that comes back to a surface that faces straight down. A wall
/// gets half of it.
const COMES_BACK: f32 = 0.6;

/// How much the pale walls and the dust in the air whiten the colour of the ground, from 0 to 1.
const PALER: f32 = 0.6;

/// Width of each side of the cube that holds the light, in pixels. The light changes slowly.
const SIDE: u32 = 8;

/// The light from the ground, before the hour sets its strength.
#[derive(Resource)]
pub(crate) struct Bounce(Handle<Image>);

/// How bright the ground makes a surface that faces along `normal`, as a share of the brightness
/// of the ground.
#[cfg(test)]
pub(crate) fn share(normal: Vec3) -> f32 {
    COMES_BACK * (1.0 - normal.y) / 2.0
}

/// A game without a screen holds no images, and needs no light.
pub(crate) fn make(mut commands: Commands, images: Option<ResMut<Assets<Image>>>) {
    let Some(mut images) = images else { return };
    commands.insert_resource(Bounce(images.add(cube())));
}

/// Gives the light to both cameras, which light all that they see with it, so a wall is as bright in
/// the water as above it. Keeps the light as strong as the ground is bright.
pub(crate) fn light_from_below(
    mut commands: Commands,
    bounce: Option<Res<Bounce>>,
    street: Res<StreetLight>,
    mut cameras: Query<(Entity, Option<&mut EnvironmentMapLight>), BothCameras>,
) {
    let Some(bounce) = bounce else { return };
    let intensity = COMES_BACK * Daylight::in_candelas(street.brightness());
    for (camera, light) in &mut cameras {
        if let Some(mut light) = light {
            light.intensity = intensity;
        } else {
            commands.entity(camera).insert(EnvironmentMapLight {
                diffuse_map: bounce.0.clone(),
                specular_map: bounce.0.clone(),
                intensity,
                ..default()
            });
        }
    }
}

/// The light from each direction, brightest straight down and black straight up.
fn cube() -> Image {
    let color = LATERITE_DUST.mix(&Color::WHITE, PALER).to_linear().to_vec3();
    // The order of the sides is +x, -x, +y, -y, +z, -z, and each starts at its top row.
    let pixels = (0..6).flat_map(|side| {
        (0..SIDE * SIDE).flat_map(move |at| {
            let place = |step: u32| (step as f32 + 0.5) / SIDE as f32 * 2.0 - 1.0;
            let (across, down) = (place(at % SIDE), place(at / SIDE));
            let up = match side {
                2 => 1.0,
                3 => -1.0,
                _ => -down,
            };
            let long = if matches!(side, 2 | 3) { down } else { 1.0 };
            let y = up / Vec3::new(across, up, long).length();
            let light = color * (1.0 - y) / 2.0;
            light.extend(1.0).to_array().map(|part| (part * 255.0).round() as u8)
        })
    });
    let size = Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 6 };
    Image {
        texture_view_descriptor: Some(TextureViewDescriptor {
            dimension: Some(TextureViewDimension::Cube),
            ..default()
        }),
        ..Image::new(
            size,
            TextureDimension::D2,
            pixels.collect(),
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::RENDER_WORLD,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_get_far_more_of_it_than_the_ground() {
        let slope = Vec3::new(0.45, 1.0, 0.0).normalize();
        assert!(share(Vec3::X) > 0.25);
        assert!(share(slope) < 0.03, "{}", share(slope));
        assert!(share(Vec3::NEG_Y) > share(Vec3::X));
    }

    #[test]
    fn it_comes_from_below() {
        let image = cube();
        let data = image.data.unwrap();
        let side = (SIDE * SIDE * 4) as usize;
        let red = |number: usize| {
            let pixels = data[number * side..(number + 1) * side].iter().step_by(4);
            pixels.map(|red| u32::from(*red)).sum::<u32>()
        };
        assert_eq!(data.len(), 6 * side);
        assert!(red(2) < red(0) && red(0) < red(3));
        assert_eq!([red(0), red(0), red(0)], [red(1), red(4), red(5)]);
    }
}
