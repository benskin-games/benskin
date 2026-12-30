//! Gives the paint of the engine the haze of the game, and a cheaper light on the weakest levels.
//!
//! People, bikes and small things wear a `StandardMaterial` of the engine, whose shader cannot be told
//! apart by level: it is one file for all. So this puts `engine_paint.wesl` in its place, and tells it
//! again when the player picks another level. Water and mud get the cheaper light in the same way.

use bevy::{prelude::*, shader::ShaderDefVal};

use crate::quality::QualityChoice;

/// Where the engine keeps the shader of a `StandardMaterial`.
const OF_THE_ENGINE: &str = "embedded://bevy_pbr/render/pbr.wesl";

/// What else shines: the water of rivers and the sea, mud, and puddles.
const SHINING: [&str; 3] = [
    "embedded://benskin/show/open_water.wesl",
    "embedded://benskin/show/muddy.wesl",
    "embedded://benskin/show/water.wesl",
];

/// Paints every `StandardMaterial` with `engine_paint.wesl`, and gives what shines the right light.
pub(crate) struct EnginePaintPlugin;

impl Plugin for EnginePaintPlugin {
    fn build(&self, app: &mut App) {
        let can_paint =
            resource_exists::<Assets<Shader>>.and_then(resource_exists::<QualityChoice>);
        app.add_systems(Update, repaint.run_if(can_paint));
    }
}

/// A shader, and whether it has the cheaper light now. Nobody told it yet when that is `None`.
struct Paint {
    path: &'static str,
    shader: Handle<Shader>,
    is_dull: Option<bool>,
}

fn repaint(
    mut paints: Local<Vec<Paint>>,
    choice: Res<QualityChoice>,
    assets: Res<AssetServer>,
    mut shaders: ResMut<Assets<Shader>>,
) {
    let is_dull = choice.has_cheaper_light();
    if paints.is_empty() {
        let paths = [OF_THE_ENGINE].into_iter().chain(SHINING);
        let paint = |path| Paint { path, shader: assets.load(path), is_dull: None };
        paints.extend(paths.map(paint));
    }
    for paint in paints.iter_mut().filter(|it| it.is_dull != Some(is_dull)) {
        // Until a file has loaded, it would come over what this writes.
        let Some(mut shader) = shaders.get_mut(&paint.shader) else { continue };
        if paint.path == OF_THE_ENGINE {
            *shader = Shader::from_wesl(include_str!("engine_paint.wesl"), OF_THE_ENGINE);
        }
        let light = is_dull.then(|| ShaderDefVal::from("DULL"));
        shader.shader_defs = light.into_iter().collect();
        paint.is_dull = Some(is_dull);
    }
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
        let puddle = std::path::Path::new("benskin/show/water.wesl");
        registry.insert_asset(puddle.into(), puddle, b"const WATER: f32 = 1.0;".as_slice());
        for (platform, dull) in
            [(Platform::Phone, true), (Platform::Computer, false), (Platform::Phone, true)]
        {
            app.insert_resource(QualityChoice { tier: Quality::High, platform });
            let is_right = |app: &App| {
                let is = |path, own: &str| {
                    let handle = app.world().resource::<AssetServer>().get_handle(path);
                    let shaders = app.world().resource::<Assets<Shader>>();
                    handle.and_then(|it| shaders.get(&it)).is_some_and(|it| {
                        it.source.as_str().contains(own) && it.shader_defs.is_empty() != dull
                    })
                };
                is(OF_THE_ENGINE, "developed") && is(SHINING[2], "WATER")
            };
            let came = (0..500).any(|_| {
                app.update();
                std::thread::sleep(std::time::Duration::from_millis(2));
                is_right(&app)
            });
            assert!(came, "{platform:?} keeps another paint");
        }
    }
}
