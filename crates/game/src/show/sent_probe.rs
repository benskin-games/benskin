//! Probe, never for main: what each frame sends to the graphics card, when it takes long.

use std::time::Instant;

use bevy::{
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        mesh::{
            RenderMesh,
            allocator::{MeshAllocator, allocate_and_free_meshes},
        },
        render_asset::{ExtractedAssets, prepare_assets},
    },
};

#[derive(Resource)]
struct Began {
    at: Instant,
    frame: u32,
    told: Vec<String>,
    since: (usize, usize, u32),
}

pub(super) fn build(app: &mut App) {
    if std::env::var_os("BENSKIN_SENT").is_none() {
        return;
    }
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render
        .insert_resource(Began { at: Instant::now(), frame: 0, told: vec![], since: (0, 0, 0) })
        .add_systems(
            Render,
            (
                begin.before(allocate_and_free_meshes),
                end.after(allocate_and_free_meshes).before(prepare_assets::<RenderMesh>),
            )
                .in_set(RenderSystems::PrepareAssets),
        );
}

fn begin(mut began: ResMut<Began>, meshes: Res<ExtractedAssets<RenderMesh>>) {
    began.frame += 1;
    began.told.clear();
    let mut sizes: Vec<(usize, usize, bool, String)> = meshes
        .extracted
        .iter()
        .map(|(id, mesh)| {
            let index = mesh.get_index_buffer_bytes().map_or(0, <[u8]>::len);
            let parts: Vec<_> = mesh
                .attributes()
                .map(|(attribute, _)| attribute.name.replace("Vertex_", ""))
                .collect();
            let bytes = mesh.get_vertex_buffer_size() + index;
            let what = format!("{:?} {}", mesh.final_aabb.map(|b| b.half_size()), parts.join("+"));
            (bytes, mesh.count_vertices(), meshes.modified.contains(id), what)
        })
        .collect();
    sizes.sort_by_key(|size| std::cmp::Reverse(size.0));
    let bytes: usize = sizes.iter().map(|size| size.0).sum();
    began.since = (sizes.len(), bytes, meshes.removed.len() as u32);
    for (bytes, corners, modified, what) in sizes.iter().take(4) {
        let line = format!("  {} KB {corners} corners modified={modified} {what}", bytes / 1024);
        began.told.push(line);
    }
    began.at = Instant::now();
}

fn end(mut began: ResMut<Began>, slabs: Res<MeshAllocator>) {
    let took = began.at.elapsed().as_secs_f32() * 1000.0;
    let moved = slabs.meshes_displaced_by_slab_growth().count();
    let (count, bytes, removed) = began.since;
    if took < 0.5 && moved == 0 && bytes < 1_000_000 {
        return;
    }
    let frame = began.frame;
    eprintln!(
        "SENT frame={frame} ms={took:.2} meshes={count} KB={} removed={removed} moved={moved}",
        bytes / 1024
    );
    for line in &began.told {
        eprintln!("{line}");
    }
}
