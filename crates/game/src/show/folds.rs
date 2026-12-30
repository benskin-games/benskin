//! The soft shade where things meet: under a table, between two walls, around the feet of someone
//! who stands. Light from the sky hardly reaches such places.
//!
//! The engine has one too, but it cannot smooth the edges of cables and leaves at the same time, and
//! draws the whole street once more for it. This one reads how far away everything is from what the
//! camera of the player drew anyway. So it costs the graphics chip some work and the processor none.
//! The medium and high tiers of a computer show it. Medium looks into fewer directions, and less far
//! away.

use bevy::{
    asset::{embedded_asset, load_embedded_asset},
    core_pipeline::{
        Core3d, Core3dSystems,
        core_3d::{main_opaque_pass_3d, main_transparent_pass_3d},
    },
    ecs::schedule::ScheduleCleanupPolicy,
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        render_resource::TextureUsages,
    },
    shader::Shader,
};

use crate::{mirror::Eye, quality::QualityChoice};

mod draw;
mod opaque;

/// The camera of the player, while the shade shows.
#[derive(Component, ExtractComponent, Debug, Clone, Copy, PartialEq, Eq)]
#[extract_app(RenderApp)]
pub(crate) struct Folds {
    /// Whether it saves work for a weaker graphics chip.
    pub(crate) is_quick: bool,
}

/// Darkens the folds of the picture.
pub(crate) struct FoldsPlugin;

impl Plugin for FoldsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, choose);
        // A test has nothing to draw with.
        if !app.world().contains_resource::<AssetServer>() {
            return;
        }
        embedded_asset!(app, "folds.wesl");
        app.add_plugins(ExtractComponentPlugin::<Folds>::default());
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
            .add_systems(
                Core3d,
                // Water, glass and glows lie over the shade.
                draw::darken.after(main_opaque_pass_3d).before(main_transparent_pass_3d),
            );
        paint_in_place_of_the_engine(render);
    }
}

/// Takes the engine's system for opaque things out, and puts ours in its place.
fn paint_in_place_of_the_engine(render: &mut SubApp) {
    let only_the_system = ScheduleCleanupPolicy::RemoveSystemsOnly;
    match render.remove_systems_in_set(Core3d, main_opaque_pass_3d, only_the_system) {
        Ok(_) => {
            render.add_systems(
                Core3d,
                opaque::paint_the_opaque.in_set(Core3dSystems::MainPass).before(draw::darken),
            );
        }
        Err(error) => warn!("the engine keeps its own pass for opaque things: {error}"),
    }
}

/// The path to a shader starts at the file that asks for it, and it lies beside this one.
fn shader(assets: &AssetServer) -> Handle<Shader> {
    load_embedded_asset!(assets, "folds.wesl")
}

fn choose(
    mut commands: Commands,
    choice: Option<Res<QualityChoice>>,
    mut camera: Query<(Entity, &mut Camera3d, Option<&Folds>), Eye>,
) {
    let wanted = choice.and_then(|choice| choice.folds());
    for (entity, mut camera, has) in &mut camera {
        if wanted.as_ref() == has {
            continue;
        }
        let mut usages = TextureUsages::RENDER_ATTACHMENT;
        if let Some(folds) = wanted {
            usages |= TextureUsages::TEXTURE_BINDING;
            commands.entity(entity).insert(folds);
        } else {
            commands.entity(entity).remove::<Folds>();
        }
        camera.depth_texture_usages = usages.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use benskin_sim::quality::{Platform, Quality};

    fn folds(app: &mut App) -> Option<Folds> {
        app.update();
        app.world_mut().query::<&Folds>().iter(app.world()).next().copied()
    }

    #[test]
    fn the_shade_follows_the_level_of_a_computer() {
        let mut app = App::new();
        app.add_plugins(FoldsPlugin);
        app.world_mut().spawn(Camera3d::default());
        assert_eq!(folds(&mut app), None, "nobody has picked a tier");
        for (tier, is_quick) in [(Quality::Medium, true), (Quality::High, false)] {
            app.insert_resource(QualityChoice { tier, platform: Platform::Computer });
            assert_eq!(folds(&mut app), Some(Folds { is_quick }), "{tier:?}");
        }
        app.insert_resource(QualityChoice { tier: Quality::Low, platform: Platform::Computer });
        assert_eq!(folds(&mut app), None, "a weak computer has no time for it");
    }

    #[test]
    fn a_phone_never_pays_for_it() {
        for tier in Quality::ALL {
            let choice = QualityChoice { tier, platform: Platform::Phone };
            assert_eq!(choice.folds(), None, "{tier:?}");
        }
    }
}
