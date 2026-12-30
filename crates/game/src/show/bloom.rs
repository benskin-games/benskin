//! The light of bright things spreads over what is beside them, as in the eye and in every lens: a lit window
//! at night, the headlamp on a wet road, the sun on chrome.
//!
//! The engine has one too, but it wants colours brighter than white. The street has none, for each material
//! already makes the colours of a film. So this one takes what comes close to white in the finished picture.
//! It works on one pixel in sixteen and less, and only its last pass covers the whole picture.
//!
//! `glow.rs` draws the halo of each lamp that the game knows. This one adds everything else that shines.

use bevy::{
    asset::{embedded_asset, load_embedded_asset},
    core_pipeline::{Core3d, Core3dSystems},
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
    },
    shader::Shader,
};

use crate::{mirror::Eye, quality::QualityChoice, sky::StreetLight};

mod draw;

/// How strong the light spreads by day and at night. By day the eye is used to bright things.
const BY_DAY: f32 = 0.2;
const AT_NIGHT: f32 = 0.8;

/// The camera of the player, while bright things shine over their edges.
#[derive(Component, ExtractComponent, Debug, Clone, Copy, PartialEq)]
#[extract_app(RenderApp)]
struct Bloom {
    /// How much of the light of bright things lands beside them.
    strength: f32,
}

/// Lets bright things shine over their edges.
pub(crate) struct BloomPlugin;

impl Plugin for BloomPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, choose);
        // A test has nothing to draw with.
        if !app.world().contains_resource::<AssetServer>() {
            return;
        }
        embedded_asset!(app, "bloom.wesl");
        app.add_plugins(ExtractComponentPlugin::<Bloom>::default());
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render
            .add_systems(RenderStartup, draw::prepare_the_pipelines)
            .add_systems(
                Render,
                (
                    draw::choose_the_pipelines.in_set(RenderSystems::Prepare),
                    draw::prepare_the_pictures.in_set(RenderSystems::PrepareResources),
                ),
            )
            .add_systems(Core3d, draw::spread.in_set(Core3dSystems::PostProcess));
    }
}

/// The path to a shader starts at the file that asks for it, and it lies beside this one.
fn shader(assets: &AssetServer) -> Handle<Shader> {
    load_embedded_asset!(assets, "bloom.wesl")
}

fn choose(
    mut commands: Commands,
    choice: Option<Res<QualityChoice>>,
    light: Option<Res<StreetLight>>,
    cameras: Query<(Entity, Option<&Bloom>), Eye>,
) {
    let lamps = light.map_or(0.0, |light| light.lamps);
    let strength = BY_DAY.lerp(AT_NIGHT, lamps);
    let wanted = choice.is_some_and(|choice| choice.blooms()).then_some(Bloom { strength });
    for (camera, has) in &cameras {
        match wanted {
            _ if wanted.as_ref() == has => {}
            Some(bloom) => {
                commands.entity(camera).insert(bloom);
            }
            None => {
                commands.entity(camera).remove::<Bloom>();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use benskin_sim::quality::{Platform, Quality};

    #[test]
    fn only_medium_and_high_on_a_computer_shine() {
        let mut app = App::new();
        app.add_plugins(BloomPlugin);
        app.world_mut().spawn(Camera3d::default());
        for (platform, expected) in [
            (Platform::Computer, [false, true, true]),
            (Platform::BuiltInChip, [false, false, true]),
            (Platform::Phone, [false; 3]),
        ] {
            let shines = Quality::ALL.map(|tier| {
                app.insert_resource(QualityChoice { tier, platform });
                app.update();
                app.world_mut().query::<&Bloom>().iter(app.world()).next().is_some()
            });
            assert_eq!(shines, expected, "{platform:?}");
        }
    }
}
