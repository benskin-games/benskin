//! Draws the plants after the houses, and the ground and the distance after everything that stands on
//! them.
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

use crate::flora::SHAPES;

/// The shaders of what is mostly hidden or covers the whole picture, and their turn. All others come
/// first.
const LAST: [(&str, u8); 4] =
    [("leafy.wesl", 2), ("portrait.wesl", 3), ("wet.wesl", 4), ("horizon.wesl", 5)];
/// The shapes of plants whose light comes later: `flora/hidden.rs`.
const BEFORE_THEIR_LIGHT: u8 = 1;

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
    LAST.into_iter().find(|(name, _)| shader.ends_with(name)).map_or(0, |(_, turn)| turn)
}

fn ground_last(
    mut phases: ResMut<ViewBinnedRenderPhases<Opaque3d>>,
    cache: Res<PipelineCache>,
    mut turns: Local<HashMap<CachedRenderPipelineId, u8>>,
    mut said: Local<Option<std::time::Instant>>,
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
        let is_shape = paints.is_some_and(|it| it.shader_defs.contains(&SHAPES.into()));
        let found = if is_shape { BEFORE_THEIR_LIGHT } else { shader.map_or(0, |it| turn(&it)) };
        turns.insert(pipeline, found);
        found
    };
    // These sorts keep the order of Bevy among things with the same turn.
    for phase in phases.values_mut() {
        phase.multidrawable_meshes.sort_by_cached_key(|key, _| turn_of(key.pipeline));
        phase.batchable_meshes.sort_by_cached_key(|(key, _), _| turn_of(key.pipeline));
        phase.unbatchable_meshes.sort_by_cached_key(|(key, _), _| turn_of(key.pipeline));
        if crate::probe::reversed() {
            let mut place = 0;
            phase.multidrawable_meshes.sort_by_cached_key(|key, _| {
                place -= 1;
                (turn_of(key.pipeline), place)
            });
        }
    }
    if said.is_some_and(|it| it.elapsed().as_secs_f32() < 5.0) {
        return;
    }
    *said = Some(std::time::Instant::now());
    let Some(largest) = phases.values().max_by_key(|it| it.multidrawable_meshes.len()) else { return };
    for (place, key) in largest.multidrawable_meshes.keys().enumerate() {
        if cache.get_render_pipeline(key.pipeline).is_none() {
            continue;
        }
        let it = cache.get_render_pipeline_descriptor(key.pipeline);
        let paints = it.fragment.as_ref();
        let shader = paints.and_then(|it| it.shader.path()).map(ToString::to_string).unwrap_or_default();
        let shader = shader.rsplit('/').next().unwrap_or_default().to_owned();
        let defs = paints.map_or(0, |it| it.shader_defs.len());
        let corners: Vec<_> = it.vertex.buffers.iter().map(|it| (it.array_stride, it.attributes.len())).collect();
        info!(
            "ORDER {place} turn {} pipeline {} {shader} defs {defs} corners {corners:?} cull {:?} front {:?} slab {:?} material {:?}",
            turn_of(key.pipeline), key.pipeline.id(), it.primitive.cull_mode, it.primitive.front_face,
            key.slabs.vertex_slab_id, key.material_bind_group_index,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plants_come_after_the_houses_then_the_ground_and_the_hills_come_last() {
        let turns = ["embedded://bevy_pbr/render/pbr.wgsl", "embedded://benskin/show/finish.wesl"];
        assert_eq!(turns.map(turn), [0, 0]);
        let ground = turn("embedded://benskin/show/wet.wesl");
        let plants = ["leafy.wesl", "portrait.wesl"]
            .map(|name| turn(&format!("embedded://benskin/show/flora/{name}")));
        assert!(0 < plants[0] && plants.is_sorted() && plants[1] < ground);
        assert!(ground < turn("embedded://benskin/show/horizon/horizon.wesl"));
    }

    #[test]
    fn the_shaders_that_come_last_are_still_there() {
        let sources = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/show");
        let folders = ["", "flora", "horizon"];
        let is_there =
            |name: &str| folders.iter().any(|folder| sources.join(folder).join(name).exists());
        assert!(LAST.iter().all(|(name, _)| is_there(name)));
    }
}
