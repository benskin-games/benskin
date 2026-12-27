//! Gives the paint of the engine the haze of the game, and a cheaper light on the weakest levels.
//!
//! People, bikes and small things wear a `StandardMaterial` of the engine, whose shader cannot be told
//! apart by level: it is one file for all. So this puts `engine_paint.wesl` in its place, and puts it there
//! again when the player picks another level.

use bevy::{prelude::*, shader::ShaderDefVal};

use crate::quality::QualityChoice;

/// Where the engine keeps the shader of a `StandardMaterial`.
const OF_THE_ENGINE: &str = "embedded://bevy_pbr/render/pbr.wesl";

/// Paints every `StandardMaterial` with `engine_paint.wesl`.
pub(crate) struct EnginePaintPlugin;

impl Plugin for EnginePaintPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            repaint.run_if(
                resource_exists::<Assets<Shader>>.and_then(resource_exists::<QualityChoice>),
            ),
        );
    }
}

/// The shader of the engine, and whether ours is in its place: with the cheaper light or without.
#[derive(Default)]
struct Place {
    shader: Option<Handle<Shader>>,
    is_dull: Option<bool>,
}

fn repaint(
    mut place: Local<Place>,
    choice: Res<QualityChoice>,
    assets: Res<AssetServer>,
    mut shaders: ResMut<Assets<Shader>>,
) {
    let is_dull = choice.level().is_light();
    if place.is_dull == Some(is_dull) {
        return;
    }
    let shader = place.shader.get_or_insert_with(|| assets.load(OF_THE_ENGINE)).clone();
    // Until the engine has loaded its own, that one would come over ours.
    if shaders.contains(&shader) {
        // The handle is ours, so there is always a place.
        let _ = shaders.insert(shader.id(), ours(is_dull));
        place.is_dull = Some(is_dull);
    }
}

fn ours(is_dull: bool) -> Shader {
    let mut shader = Shader::from_wesl(include_str!("engine_paint.wesl"), OF_THE_ENGINE);
    if is_dull {
        shader.shader_defs.push(ShaderDefVal::from("DULL"));
    }
    shader
}

#[cfg(test)]
mod tests {
    use benskin_sim::quality::{Platform, Quality};
    use bevy::shader::ShaderLoader;

    use super::*;

    #[test]
    fn our_paint_takes_the_place_of_the_one_of_the_engine_on_every_level() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), EnginePaintPlugin));
        app.init_asset::<Shader>().init_asset_loader::<ShaderLoader>();
        // The file of the engine, as its own plugin brings it.
        let registry = app.world().resource::<bevy::asset::io::embedded::EmbeddedAssetRegistry>();
        let place = std::path::Path::new("bevy_pbr/render/pbr.wesl");
        registry.insert_asset(place.into(), place, b"const OF_THE_ENGINE: f32 = 1.0;".as_slice());
        for (tier, dull) in [(Quality::Low, true), (Quality::High, false), (Quality::Low, true)] {
            app.insert_resource(QualityChoice { tier, platform: Platform::Phone });
            let is_right = |app: &App| {
                let handle = app.world().resource::<AssetServer>().get_handle(OF_THE_ENGINE);
                let shaders = app.world().resource::<Assets<Shader>>();
                handle.and_then(|it| shaders.get(&it)).is_some_and(|it| {
                    it.source.as_str().contains("developed") && it.shader_defs.is_empty() != dull
                })
            };
            let came = (0..500).any(|_| {
                app.update();
                std::thread::sleep(std::time::Duration::from_millis(2));
                is_right(&app)
            });
            assert!(came, "{tier:?} keeps another paint");
        }
    }
}
