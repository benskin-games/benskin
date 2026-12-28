//! The soft shade where things meet: under a table, between two walls, around the feet of someone
//! who stands. Light from the sky hardly reaches such places.
//!
//! The engine has one too, but it cannot smooth the edges of cables and leaves at the same time, and
//! draws the whole street once more for it. This one reads how far away everything is from what the
//! camera of the player drew anyway. So it costs the graphics chip some work and the processor none.
//! Only the level for a computer with a graphics card shows it.

use benskin_sim::quality::Level;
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

use crate::{
    mirror::Eye,
    quality::{self, QualityChoice},
};

pub(crate) mod draw;
pub(crate) mod opaque;

/// The camera of the player, while the shade shows.
#[derive(Component, ExtractComponent, Debug, Clone, Copy, Default)]
#[extract_app(RenderApp)]
pub(crate) struct Folds;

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

/// Whether this level shows the shade.
fn shows_on(level: Level) -> bool {
    level.settings().folds && !crate::probe::without("folds")
}

fn choose(
    mut commands: Commands,
    choice: Option<Res<QualityChoice>>,
    mut camera: Query<(Entity, &mut Camera3d, Has<Folds>), Eye>,
) {
    let wanted = shows_on(quality::now(choice));
    for (entity, mut camera, has) in &mut camera {
        if wanted == has {
            continue;
        }
        let mut usages = TextureUsages::RENDER_ATTACHMENT;
        if wanted {
            usages |= TextureUsages::TEXTURE_BINDING;
            commands.entity(entity).insert(Folds);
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

    fn has_folds(app: &mut App) -> bool {
        app.update();
        app.world_mut().query::<Has<Folds>>().iter(app.world()).any(|has| has)
    }

    #[test]
    fn the_shade_comes_and_goes_with_the_highest_level() {
        let mut app = App::new();
        app.add_plugins(FoldsPlugin);
        let on = |tier| QualityChoice { tier, platform: Platform::Computer };
        app.insert_resource(on(Quality::Medium));
        app.world_mut().spawn(Camera3d::default());
        assert!(!has_folds(&mut app));
        app.insert_resource(on(Quality::High));
        assert!(has_folds(&mut app));
        app.insert_resource(on(Quality::Low));
        assert!(!has_folds(&mut app));
    }

    #[test]
    fn a_phone_never_pays_for_it() {
        for tier in Quality::ALL {
            assert!(!shows_on(tier.on(Platform::Phone)), "{tier:?}");
        }
    }
}
