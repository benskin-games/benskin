//! Counts what the renderer sends to the graphics chip.

use std::{
    any::TypeId,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
};

use bevy::{
    camera::visibility::VisibleEntities,
    core_pipeline::{
        core_3d::{AlphaMask3d, Opaque3d, Transparent3d},
        prepass::{AlphaMask3dPrepass, Opaque3dPrepass},
    },
    pbr::{MeshUniform, Shadow, Transmissive3d},
    prelude::*,
    render::{
        Extract, ExtractSchedule, Render, RenderApp, RenderSystems,
        batching::gpu_preprocessing::IndirectParametersBuffers,
        mesh::{RenderMesh, RenderMeshBufferInfo},
        render_asset::RenderAssets,
        render_phase::{
            BinnedPhaseItem, SortedPhaseItem, ViewBinnedRenderPhases, ViewSortedRenderPhases,
        },
        render_resource::{GpuArrayBuffer, PipelineCache, PrimitiveTopology},
        renderer::RenderDevice,
    },
};

/// What the render world drew last, for the main world to read.
#[derive(Resource, Clone, Default)]
pub struct Drawn(Arc<Counters>);

#[derive(Default)]
struct Counters {
    triangles: AtomicU32,
    draw_calls: AtomicU32,
    waits_for_shaders: AtomicBool,
}

impl Drawn {
    /// Triangles in view. Shadow maps are not counted.
    #[must_use]
    pub fn triangles(&self) -> f64 {
        self.0.triangles.load(Ordering::Relaxed).into()
    }

    /// Draw calls of every mesh pass, shadows included.
    #[must_use]
    pub fn draw_calls(&self) -> f64 {
        self.0.draw_calls.load(Ordering::Relaxed).into()
    }

    /// Whether something is drawn, and nothing still waits for its shader.
    pub(crate) fn is_complete(&self) -> bool {
        self.draw_calls() > 0.0 && !self.0.waits_for_shaders.load(Ordering::Relaxed)
    }
}

/// Starts counting, when the app has a renderer.
pub fn count_what_is_drawn(app: &mut App) {
    let drawn = Drawn::default();
    let Some(render_app) = app.get_sub_app_mut(RenderApp) else { return };
    render_app
        .insert_resource(drawn.clone())
        .add_systems(ExtractSchedule, count_triangles)
        .add_systems(Render, count_draw_calls.in_set(RenderSystems::Cleanup));
    app.insert_resource(drawn);
}

/// Triangles of every mesh inside the view of an active camera. Shadow maps are not counted.
fn count_triangles(
    drawn: Res<Drawn>,
    cameras: Extract<Query<(&Camera, &VisibleEntities), With<Camera3d>>>,
    bodies: Extract<Query<&Mesh3d>>,
    meshes: Res<RenderAssets<RenderMesh>>,
    whole: Extract<Query<(Entity, &Mesh3d)>>,
    names: Extract<Query<&Name>>,
    parents: Extract<Query<&ChildOf>>,
    (places, eyes): (
        Extract<Query<&GlobalTransform>>,
        Extract<Query<(&Camera, &GlobalTransform), With<Camera3d>>>,
    ),
) {
    let triangles = cameras
        .iter()
        .filter(|(camera, _)| camera.is_active)
        .flat_map(|(_, visible)| bodies.iter_many(visible.get(TypeId::of::<Mesh3d>())))
        .filter_map(|body| meshes.get(&body.ok()?.0))
        .map(triangles_of)
        .sum();
    drawn.0.triangles.store(triangles, Ordering::Relaxed);
    let most = std::env::var("BENSKIN_SEEN").ok().and_then(|it| it.parse::<u32>().ok());
    if most.is_some_and(|most| triangles > most) {
        let mut all = std::collections::HashMap::<String, (u32, u32, Vec<u32>)>::new();
        let eye = eyes.iter().find(|it| it.0.is_active).map_or(Vec3::ZERO, |it| it.1.translation());
        for (_, visible) in cameras.iter().filter(|(camera, _)| camera.is_active) {
            for (entity, mesh) in whole.iter_many(visible.get(TypeId::of::<Mesh3d>())).flatten() {
                let Some(mesh) = meshes.get(&mesh.0) else { continue };
                let up = std::iter::once(entity).chain(parents.iter_ancestors(entity));
                let name: Vec<&str> =
                    up.filter_map(|it| names.get(it).ok()).map(Name::as_str).collect();
                let place = all.entry(name.join("<")).or_default();
                place.0 += triangles_of(mesh);
                place.1 += 1;
                place.2.push(
                    places.get(entity).map_or(0.0, |it| it.translation().distance(eye)) as u32
                );
            }
        }
        let mut all: Vec<_> = all.into_iter().collect();
        all.sort_by_key(|it| std::cmp::Reverse(it.1.0));
        let list: Vec<String> = all
            .iter()
            .take(90)
            .map(|(name, (tri, n, far))| format!("{name}={tri}/{n}@{far:?}"))
            .collect();
        println!("SEEN {triangles} {eye:?} {}", list.join(" | "));
    }
}

fn triangles_of(mesh: &RenderMesh) -> u32 {
    let corners = match mesh.buffer_info {
        RenderMeshBufferInfo::Indexed { count, .. } => count,
        RenderMeshBufferInfo::NonIndexed => mesh.vertex_count,
    };
    triangles_in(mesh.primitive_topology(), corners)
}

fn triangles_in(topology: PrimitiveTopology, corners: u32) -> u32 {
    match topology {
        PrimitiveTopology::TriangleList => corners / 3,
        PrimitiveTopology::TriangleStrip => corners.saturating_sub(2),
        PrimitiveTopology::PointList
        | PrimitiveTopology::LineList
        | PrimitiveTopology::LineStrip => 0,
    }
}

type Binned<'w, Item> = Option<Res<'w, ViewBinnedRenderPhases<Item>>>;
type Sorted<'w, Item> = Option<Res<'w, ViewSortedRenderPhases<Item>>>;

/// Draw calls of every mesh pass, shadows included.
///
/// A multi-draw counts as every draw in it, because the graphics chip still does each one. So
/// the number means the same where the platform has no multi-draw, such as in a browser.
fn count_draw_calls(
    drawn: Res<Drawn>,
    device: Res<RenderDevice>,
    pipelines: Res<PipelineCache>,
    indirect: Option<Res<IndirectParametersBuffers>>,
    before: (Binned<Opaque3dPrepass>, Binned<AlphaMask3dPrepass>, Binned<Shadow>),
    solid: (Binned<Opaque3d>, Binned<AlphaMask3d>),
    see_through: (Sorted<Transmissive3d>, Sorted<Transparent3d>),
) {
    // Without storage buffers, as in WebGL2, one call holds a limited number of bodies.
    let most_per_call = GpuArrayBuffer::<MeshUniform>::batch_size(&device.limits())
        .map_or(usize::MAX, |most| most as usize);
    let indirect = indirect.as_deref();
    let draw_calls = binned(before.0, indirect, most_per_call)
        + binned(before.1, indirect, most_per_call)
        + binned(before.2, indirect, most_per_call)
        + binned(solid.0, indirect, most_per_call)
        + binned(solid.1, indirect, most_per_call)
        + sorted(see_through.0, indirect)
        + sorted(see_through.1, indirect);
    drawn.0.draw_calls.store(u32::try_from(draw_calls).unwrap_or(u32::MAX), Ordering::Relaxed);
    let waits = pipelines.waiting_pipelines().next().is_some();
    drawn.0.waits_for_shaders.store(waits, Ordering::Relaxed);
}

/// Draws whose numbers the graphics chip writes itself. Where Bevy draws this way, every mesh of
/// the pass has one, so the lists of the pass add nothing.
fn indirect_draws<Item: 'static>(indirect: Option<&IndirectParametersBuffers>) -> usize {
    indirect
        .and_then(|passes| passes.get(&TypeId::of::<Item>()))
        .map_or(0, |pass| pass.indexed.batch_count() + pass.non_indexed.batch_count())
}

fn binned<Item: BinnedPhaseItem>(
    phases: Binned<Item>,
    indirect: Option<&IndirectParametersBuffers>,
    most_per_call: usize,
) -> usize {
    let Some(phases) = phases else { return 0 };
    let direct = phases.values().map(|phase| {
        let batches = phase.batchable_meshes.values();
        let alone = phase.unbatchable_meshes.values();
        batches.map(|bin| bin.entities().len().div_ceil(most_per_call)).sum::<usize>()
            + alone.map(|bin| bin.entities.len()).sum::<usize>()
    });
    let others = phases.values().flat_map(|phase| phase.non_mesh_items.values());
    direct.sum::<usize>().max(indirect_draws::<Item>(indirect))
        + others.map(|bin| bin.entities.len()).sum::<usize>()
}

fn sorted<Item: SortedPhaseItem>(
    phases: Sorted<Item>,
    indirect: Option<&IndirectParametersBuffers>,
) -> usize {
    let Some(phases) = phases else { return 0 };
    let direct = phases
        .values()
        .map(|phase| calls_in(phase.items.values().map(|item| item.batch_range().len())));
    direct.sum::<usize>().max(indirect_draws::<Item>(indirect))
}

/// The first item of a batch draws the whole batch, so the others in it are skipped.
fn calls_in(batch_sizes: impl Iterator<Item = usize>) -> usize {
    let mut calls = 0;
    let mut covered = 0_usize;
    for size in batch_sizes {
        if covered > 0 {
            covered -= 1;
        } else if size > 0 {
            calls += 1;
            covered = size - 1;
        }
    }
    calls
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_has_a_triangle_for_every_three_corners() {
        assert_eq!(triangles_in(PrimitiveTopology::TriangleList, 36), 12);
    }

    #[test]
    fn a_strip_has_a_triangle_for_every_corner_after_the_second() {
        assert_eq!(triangles_in(PrimitiveTopology::TriangleStrip, 6), 4);
        assert_eq!(triangles_in(PrimitiveTopology::TriangleStrip, 0), 0);
    }

    #[test]
    fn lines_have_no_triangles() {
        assert_eq!(triangles_in(PrimitiveTopology::LineList, 36), 0);
    }

    #[test]
    fn a_batch_of_sorted_items_is_one_call() {
        assert_eq!(calls_in([3, 0, 0, 1, 2, 0].into_iter()), 3);
    }

    #[test]
    fn an_empty_item_outside_a_batch_draws_nothing() {
        assert_eq!(calls_in([0, 1, 0].into_iter()), 1);
    }
}
