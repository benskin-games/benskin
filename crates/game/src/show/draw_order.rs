//! Draws the ground and the distance after everything that stands on them.
//!
//! The ground costs the most to paint: photos of five kinds of earth, water and cracks. Bevy draws what
//! is solid in no particular order, so the graphics chip often painted ground that a house then covered.
//! What is drawn later behind something else costs nearly nothing.

use bevy::{
    core_pipeline::core_3d::Opaque3d,
    platform::collections::HashMap,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        batching::sort_binned_render_phase,
        render_phase::ViewBinnedRenderPhases,
        render_resource::{CachedRenderPipelineId, PipelineCache},
    },
};

/// The shaders of what covers the whole picture, and their turn. All others come first.
const LAST: [(&str, u8); 4] =
    [("leafy.wesl", 1), ("portrait.wesl", 2), ("wet.wesl", 3), ("horizon.wesl", 4)];

/// Draws what is costly and mostly hidden at the end.
pub struct DrawOrderPlugin;

impl Plugin for DrawOrderPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
        render.add_systems(
            Render,
            ground_last
                .in_set(RenderSystems::PhaseSort)
                .after(sort_binned_render_phase::<Opaque3d>)
                .run_if(resource_exists::<ViewBinnedRenderPhases<Opaque3d>>),
        );
    }
}

/// The turn of what this shader paints.
fn turn(shader: &str) -> u8 {
    if crate::probe::without("turns") && (shader.ends_with("leafy.wesl") || shader.ends_with("portrait.wesl")) {
        return 0;
    }
    LAST.into_iter().find(|(name, _)| shader.ends_with(name)).map_or(0, |(_, turn)| turn)
}

fn ground_last(
    mut phases: ResMut<ViewBinnedRenderPhases<Opaque3d>>,
    cache: Res<PipelineCache>,
    mut turns: Local<HashMap<CachedRenderPipelineId, u8>>,
) {
    let mut turn_of = |pipeline: CachedRenderPipelineId| {
        if let Some(&known) = turns.get(&pipeline) {
            return known;
        }
        // Bevy knows what a pipeline paints only once it is ready. Until then it draws nothing.
        if cache.get_render_pipeline(pipeline).is_none() {
            return 0;
        }
        let paints = cache.get_render_pipeline_descriptor(pipeline).fragment.as_ref();
        let shader = paints.and_then(|it| it.shader.path()).map(ToString::to_string);
        let found = shader.map_or(0, |shader| turn(&shader));
        turns.insert(pipeline, found);
        found
    };
    // These sorts keep the order of Bevy among things with the same turn.
    for phase in phases.values_mut() {
        phase.multidrawable_meshes.sort_by_cached_key(|key, _| turn_of(key.pipeline));
        phase.batchable_meshes.sort_by_cached_key(|(key, _), _| turn_of(key.pipeline));
        phase.unbatchable_meshes.sort_by_cached_key(|(key, _), _| turn_of(key.pipeline));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ground_comes_after_the_houses_and_the_hills_come_last() {
        let turns = ["embedded://bevy_pbr/render/pbr.wgsl", "embedded://benskin/show/finish.wesl"];
        assert_eq!(turns.map(turn), [0, 0]);
        let ground = turn("embedded://benskin/show/wet.wesl");
        assert!(0 < ground && ground < turn("embedded://benskin/show/horizon/horizon.wesl"));
    }

    #[test]
    fn the_shaders_that_come_last_are_still_there() {
        let sources = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/show");
        let is_there =
            |name: &str| sources.join(name).exists() || sources.join("horizon").join(name).exists();
        assert!(LAST.iter().all(|(name, _)| is_there(name)));
    }
}
