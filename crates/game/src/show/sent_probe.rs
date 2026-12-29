//! Probe, never for main: what each frame sends to the graphics card, when it takes long.

use std::{hint::black_box, num::NonZero, time::Instant};

use bevy::{
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        mesh::{
            RenderMesh,
            allocator::{MeshAllocator, allocate_and_free_meshes},
        },
        render_asset::{ExtractedAssets, prepare_assets},
        render_resource::{BufferDescriptor, BufferUsages},
        renderer::{RenderDevice, RenderQueue},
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
        )
        .add_systems(Render, strides.in_set(RenderSystems::PrepareResources));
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

const CORNERS: usize = 90_000;

/// Times how long the bytes of one piece of plants take to the graphics card, in different orders.
fn strides(device: Res<RenderDevice>, queue: Res<RenderQueue>, mut frame: Local<u32>) {
    *frame += 1;
    if *frame < 1500 || !(*frame).is_multiple_of(50) || *frame > 3000 {
        return;
    }
    let time = |size: usize, name: &str, passes: &[(usize, usize)]| {
        let bytes = black_box(vec![7u8; size * CORNERS]);
        let buffer = device.create_buffer(&BufferDescriptor {
            label: None,
            size: (size * CORNERS) as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::VERTEX,
            mapped_at_creation: false,
        });
        let start = Instant::now();
        let Some(whole) = NonZero::new((size * CORNERS) as u64) else { return };
        let Some(mut view) = queue.write_buffer_with(&buffer, 0, whole) else { return };
        let mapped = start.elapsed();
        if passes.is_empty() {
            view.slice(..).copy_from_slice(&bytes);
        }
        let mut to = view.slice(..);
        for &(offset, wide) in passes {
            for (corner, from) in bytes.chunks_exact(wide).take(CORNERS).enumerate() {
                let at = corner * size + offset;
                to.slice(at..at + wide).copy_from_slice(from);
            }
        }
        let written = start.elapsed();
        drop(view);
        let all = start.elapsed();
        let ms = |it: std::time::Duration| it.as_secs_f32() * 1000.0;
        eprintln!(
            "STRIDE {name} map={:.2} write={:.2} end={:.2}",
            ms(mapped),
            ms(written),
            ms(all)
        );
    };
    // One kind in each of these frames, so that they do not wait for each other.
    match *frame / 50 % 5 {
        0 => time(56, "old-5", &[(0, 12), (12, 12), (24, 8), (32, 8), (40, 16)]),
        1 => time(32, "packed-5", &[(0, 12), (12, 4), (16, 4), (20, 4), (24, 8)]),
        2 => time(32, "packed-2", &[(0, 16), (16, 16)]),
        3 => time(32, "packed-at-once", &[]),
        _ => time(56, "old-at-once", &[]),
    }
}
