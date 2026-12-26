//! How much of the light and the colours of a photo each level can pay for: the shade of the sun, and
//! the colours of film. Both cost the graphics chip a little for each pixel, and a phone draws many.

use benskin_sim::quality::Level;
use bevy::{
    prelude::*,
    render::view::{ColorGrading, ColorGradingGlobal, Tonemapping},
};

use crate::{
    mirror::Eye,
    quality::{self, QualityChoice},
};

/// How the light becomes a colour of the screen: as film does it, deep in the shade and soft where it
/// is bright.
const LIKE_A_PHOTO: Tonemapping = Tonemapping::AcesFitted;
/// Film makes everything darker, so it gets this much more light, in stops.
const MORE_LIGHT: f32 = 0.7;
/// Film also makes colours stronger. The red earth is strong enough.
const PALER: f32 = 0.92;

/// What shows now.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PhotoLight {
    /// Whether houses and trees shade the street: `sun_map.rs`.
    pub(crate) shade: bool,
    /// Whether the picture has the colours of film.
    pub(crate) film: bool,
}

impl PhotoLight {
    fn on(level: Level) -> Self {
        let pays = level >= Level::Medium;
        Self { shade: pays, film: pays }
    }
}

impl Default for PhotoLight {
    fn default() -> Self {
        Self { shade: true, film: true }
    }
}

/// Follows the level.
pub(crate) struct PhotoLightPlugin;

impl Plugin for PhotoLightPlugin {
    fn build(&self, app: &mut App) {
        // Before the shade: `sun_map.rs` reads it in the same frame.
        app.init_resource::<PhotoLight>()
            .add_systems(PreUpdate, follow_the_level)
            .add_systems(Update, develop);
    }
}

/// The colours of the camera, with film or without.
pub(crate) fn developed(film: bool) -> (Tonemapping, ColorGrading) {
    if !film {
        return (Tonemapping::None, ColorGrading::default());
    }
    let global = ColorGradingGlobal { exposure: MORE_LIGHT, post_saturation: PALER, ..default() };
    (LIKE_A_PHOTO, ColorGrading { global, ..default() })
}

fn follow_the_level(choice: Option<Res<QualityChoice>>, mut light: ResMut<PhotoLight>) {
    light.set_if_neq(PhotoLight::on(quality::now(choice)));
}

fn develop(light: Res<PhotoLight>, mut cameras: Query<(&mut Tonemapping, &mut ColorGrading), Eye>) {
    if !light.is_changed() {
        return;
    }
    for (mut film, mut grading) in &mut cameras {
        (*film, *grading) = developed(light.film);
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    #[test]
    fn the_lowest_level_of_a_phone_does_without_and_the_one_of_a_computer_has_both() {
        assert_eq!(PhotoLight::on(Level::Light), PhotoLight { shade: false, film: false });
        assert_eq!(PhotoLight::on(Level::Medium), PhotoLight::default());
    }

    #[test]
    fn a_level_without_film_takes_it_out_of_the_camera() {
        let mut world = World::new();
        world.insert_resource(PhotoLight { shade: false, film: false });
        let camera = world.spawn((Camera3d::default(), developed(true))).id();
        world.run_system_once(develop).unwrap();
        assert_eq!(world.get::<Tonemapping>(camera), Some(&Tonemapping::None));
        let light = world.get::<ColorGrading>(camera).unwrap().global.exposure;
        assert!(light.abs() < f32::EPSILON, "{light}");
    }
}
