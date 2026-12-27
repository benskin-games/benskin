//! The light that comes back up from the ground.
//!
//! In a real street, a wall in the shade is not dark: the bright ground in front of it lights it.
//! This light reaches walls, faces and the underside of roofs. It hardly touches the ground itself,
//! so it takes nothing from the light and dark sides that show a pothole.

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::{
        render_resource::{
            Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
        },
        renderer::RenderAdapter,
    },
};

use crate::{
    daylight::Daylight,
    mirror::AllCameras,
    sky::{LATERITE_DUST, StreetLight},
};

mod copying;
mod shiny;
mod street;

pub(crate) use street::{LooksAround, MirrorsTheStreet, is_the_player};

use copying::Paint;
use shiny::{Around, Spots};
use street::is_possible;

/// Share of the light on the ground that comes back to a surface that faces straight down. A wall
/// gets half of it.
const COMES_BACK: f32 = 0.6;

/// How much the pale walls and the dust in the air whiten the colour of the ground, from 0 to 1.
const PALER: f32 = 0.6;

/// Width of each side of the cube that holds the light, in pixels. The light changes slowly.
const SIDE: u32 = 8;

/// The light from the ground, before the hour sets its strength.
#[derive(Resource)]
pub(crate) struct Bounce {
    light: Handle<Image>,
    /// What smooth things mirror, and the picture of it.
    around: Around,
    spots: Spots,
    mirrored: Handle<Image>,
}

/// How bright the ground makes a surface that faces along `normal`, as a share of the brightness
/// of the ground.
#[cfg(test)]
pub(crate) fn share(normal: Vec3) -> f32 {
    COMES_BACK * (1.0 - normal.y) / 2.0
}

/// A game without a screen holds no images, and needs no light.
pub(crate) fn make(
    mut commands: Commands,
    images: Option<ResMut<Assets<Image>>>,
    (street, chip): (Res<StreetLight>, Option<Res<RenderAdapter>>),
) {
    let Some(mut images) = images else { return };
    let (around, spots) = (Around::of(&street), Spots::new());
    let picture = shiny::picture(around.paint(&spots), is_possible(chip.as_deref()));
    let (light, mirrored) = (images.add(cube()), images.add(picture));
    commands.insert_resource(Bounce { light, around, spots, mirrored });
}

/// Gives the light to all cameras, which light all that they see with it, so a wall is as bright in
/// the water as above it. Keeps the light as strong as the ground is bright.
pub(crate) fn light_from_below(
    mut commands: Commands,
    bounce: Option<ResMut<Bounce>>,
    mut paint: ResMut<Paint>,
    street: Res<StreetLight>,
    mut cameras: Query<(Entity, Option<&mut EnvironmentMapLight>), AllCameras>,
) {
    let Some(mut bounce) = bounce else { return };
    let around = Around::of(&street);
    if !around.is_near(&bounce.around) {
        bounce.around = around;
        paint.renew(around.paint(&bounce.spots));
    }
    let intensity = COMES_BACK * Daylight::in_candelas(street.brightness());
    for (camera, light) in &mut cameras {
        if let Some(mut light) = light {
            light.intensity = intensity;
        } else {
            commands.entity(camera).insert(EnvironmentMapLight {
                diffuse_map: bounce.light.clone(),
                specular_map: bounce.mirrored.clone(),
                intensity,
                ..default()
            });
        }
    }
}

/// The light of the ground from a direction that points this far up.
pub(crate) fn below(up: f32) -> Vec3 {
    LATERITE_DUST.mix(&Color::WHITE, PALER).to_linear().to_vec3() * (1.0 - up) / 2.0
}

/// The light from each direction, brightest straight down and black straight up.
fn cube() -> Image {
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
            below(y).extend(1.0).to_array().map(|part| (part * 255.0).round() as u8)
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
