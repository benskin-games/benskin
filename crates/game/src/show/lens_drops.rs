//! The drops on the picture while the rain falls on the driver: small ones that stay for a while, and
//! large ones that run down. Under the umbrella the picture is clear.
//!
//! `lens_drops.wesl` bends the finished picture of the camera, and only while drops fall. Phones that
//! draw the least go without.

use bevy::{
    asset::{embedded_asset, embedded_path},
    core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
    prelude::*,
    render::{RenderApp, extract_component::ExtractComponent, render_resource::ShaderType},
    shader::ShaderRef,
};

use crate::{
    bike::Bike, drenched::Drenched, mirror::Eye, photo::takes_pictures, quality::QualityChoice,
    settings_page::Page, wet::embedded,
};

/// The clock of the drops starts again after this many seconds, or it would lose its small steps.
const CLOCK: f32 = 3_600.0;

/// Shows the drops.
pub struct LensDropsPlugin;

impl Plugin for LensDropsPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            embedded_asset!(app, "lens_drops.wesl");
            app.add_plugins(FullscreenMaterialPlugin::<LensDrops>::default());
        }
        app.add_systems(Update, fall);
    }
}

/// The drops on the picture, as the shader reads them.
#[derive(Component, ExtractComponent, ShaderType, Debug, Clone, Copy, Default, PartialEq)]
#[extract_app(RenderApp)]
struct LensDrops {
    /// How many there are, from 0 to 1.
    amount: f32,
    seconds: f32,
    /// How many times wider than high the picture is.
    aspect: f32,
    _padding: f32,
}

impl FullscreenMaterial for LensDrops {
    fn fragment_shader() -> ShaderRef {
        embedded(embedded_path!("lens_drops.wesl"))
    }
}

type Camera = (Entity, &'static Projection, Has<LensDrops>);

/// Gives the camera the drops, and takes them away afterwards, so that they cost nothing.
fn fall(
    mut commands: Commands,
    time: Res<Time>,
    (tier, page): (Option<Res<QualityChoice>>, Option<Res<Page>>),
    driver: Query<&Drenched, With<Bike>>,
    camera: Option<Single<Camera, Eye>>,
) {
    let Some(camera) = camera else { return };
    let (camera, projection, has_drops) = *camera;
    let is_light = tier.is_none_or(|tier| tier.level().is_light());
    let amount = driver.iter().next().map_or(0.0, |driver| driver.ducks());
    let aspect = match projection {
        Projection::Perspective(lens) if amount > 0.0 && !is_light && !takes_pictures(page) => {
            lens.aspect_ratio
        }
        _ => {
            if has_drops {
                commands.entity(camera).remove::<LensDrops>();
            }
            return;
        }
    };
    let seconds = time.elapsed_secs_wrapped() % CLOCK;
    commands.entity(camera).insert(LensDrops { amount, seconds, aspect, ..default() });
}
