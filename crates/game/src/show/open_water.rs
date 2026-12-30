//! The water of the rivers and of the sea: its material. `banks_view.rs` gives it its shape, and
//! `water.rs` the weather, the waves around the player and the mirror.

use bevy::{
    asset::{embedded_asset, embedded_path},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::{ShaderRef, load_shader_library},
};

use crate::{
    eddies::{Eddies, EddiesPlugin},
    water::{DRAWN_FIRST, Ripples, Surface},
    wet::{Gloss, embedded},
};

/// How rough the water is, from 0 for a mirror to 1.
const ROUGHNESS: f32 = 0.16;

/// The material of a river and of the sea.
pub(crate) type OpenWater = ExtendedMaterial<StandardMaterial, Flows>;

/// The surface of open water. `open_water.wesl` draws it. It needs the same things as a puddle.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default, PartialEq)]
pub(crate) struct Flows {
    #[uniform(100)]
    surface: Surface,
    #[uniform(100)]
    gloss: Gloss,
    /// What stands in the water near the camera. It shares the buffer of the rest: OpenGL on a
    /// phone allows 11 in one shader, and the engine takes ten.
    #[uniform(100)]
    pub(crate) eddies: Eddies,
    #[texture(101)]
    #[sampler(102)]
    mirror: Option<Handle<Image>>,
    #[texture(103)]
    #[sampler(104)]
    waves: Option<Handle<Image>>,
}

impl MaterialExtension for Flows {
    fn vertex_shader() -> ShaderRef {
        Self::fragment_shader()
    }

    fn fragment_shader() -> ShaderRef {
        embedded(embedded_path!("open_water.wesl"))
    }
}

impl Flows {
    /// The same river in this weather, with these waves.
    pub(crate) fn with(&self, Ripples { surface, gloss, mirror, waves }: Ripples) -> Self {
        Self { surface, gloss, mirror, waves, ..self.clone() }
    }
}

/// How all open water looks.
#[derive(Resource)]
pub(crate) struct Rivers(pub(crate) Handle<OpenWater>);

impl FromWorld for Rivers {
    fn from_world(world: &mut World) -> Self {
        let base = StandardMaterial {
            perceptual_roughness: ROUGHNESS,
            alpha_mode: AlphaMode::Blend,
            depth_bias: DRAWN_FIRST,
            ..default()
        };
        let water = OpenWater { base, extension: Flows::default() };
        Self(world.resource_mut::<Assets<OpenWater>>().add(water))
    }
}

/// Draws the water of the rivers and of the sea.
pub(crate) struct OpenWaterPlugin;

impl Plugin for OpenWaterPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            // The test of the settings page loads assets, but it has no shaders.
            if app.world().contains_resource::<Assets<Shader>>() {
                load_shader_library!(app, "adrift.wesl");
                load_shader_library!(app, "eddies.wesl");
                load_shader_library!(app, "still_water.wesl");
            }
            embedded_asset!(app, "open_water.wesl");
            app.add_plugins(MaterialPlugin::<OpenWater>::default());
        } else {
            app.init_resource::<Assets<OpenWater>>();
        }
        app.init_resource::<Rivers>().add_plugins(EddiesPlugin);
    }
}

#[cfg(test)]
mod tests {
    /// With a second one, a phone that draws with OpenGL ends the game when it comes near a river.
    #[test]
    fn the_shader_has_one_buffer_of_its_own() {
        let shader = include_str!("open_water.wesl");
        assert_eq!(shader.matches("var<uniform>").count(), 1);
    }
}
