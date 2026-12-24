//! The water of a puddle: how it moves, what it mirrors and how muddy it is.

use bevy::{
    asset::{embedded_asset, embedded_path},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use crate::wet::embedded;

/// How rough the water is, from 0 for a mirror to 1. A mirror would show each lamp as one bright
/// dot.
const ROUGHNESS: f32 = 0.16;
/// Deep water on red earth. Mud makes it lighter near the shore.
const DEEP: Color = Color::linear_rgb(0.06, 0.085, 0.1);
/// The water is drawn before all else that one can see through, so that splashes and drops show in
/// front of it.
const DRAWN_FIRST: f32 = -500.0;

/// The material of a puddle.
pub(crate) type Pool = ExtendedMaterial<StandardMaterial, Ripples>;

/// The surface on top of the water. `water.wesl` draws it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub(crate) struct Ripples {
    #[uniform(100)]
    pub(crate) surface: Surface,
}

/// The browser needs the size of a uniform to be a multiple of 16 bytes: here, four numbers.
#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Surface {
    /// How hard it rains, from 0 to 1.
    pub(crate) rain: f32,
    /// How strong the wind is, from 0 to 1.
    pub(crate) wind: f32,
    /// 1 for finer waves, and clouds and houses in the water. 0 for a weak chip.
    pub(crate) fine: f32,
    pub(crate) unused: f32,
}

impl MaterialExtension for Ripples {
    fn fragment_shader() -> ShaderRef {
        embedded(embedded_path!("water.wesl"))
    }
}

/// Still water.
pub(crate) fn pool() -> Pool {
    let base = StandardMaterial {
        base_color: DEEP,
        perceptual_roughness: ROUGHNESS,
        alpha_mode: AlphaMode::Blend,
        depth_bias: DRAWN_FIRST,
        ..default()
    };
    Pool { base, extension: Ripples::default() }
}

/// Draws the water of the puddles.
pub(crate) struct WaterPlugin;

impl Plugin for WaterPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            embedded_asset!(app, "water.wesl");
            app.add_plugins(MaterialPlugin::<Pool>::default());
        } else {
            app.init_resource::<Assets<Pool>>();
        }
    }
}
