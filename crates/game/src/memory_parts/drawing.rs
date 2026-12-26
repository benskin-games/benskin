//! What the game holds for the graphics chip. A computer with a graphics card keeps most of it there.

use std::sync::{
    Arc, Mutex, PoisonError,
    atomic::{AtomicBool, Ordering},
};

use bevy::{
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        mesh::allocator::MeshAllocator,
        render_asset::RenderAssets,
        render_resource::{Texture, TextureUsages},
        renderer::RenderDevice,
        texture::GpuImage,
    },
};

/// The memory for the graphics chip, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Drawing {
    /// The pictures of the models, the ground and the screen, without those that the chip draws itself.
    pub(super) textures: u64,
    /// The points and triangles.
    pub(super) models: u64,
    /// Everything together, where the driver lets the game count it.
    pub(super) whole: Option<Whole>,
}

/// Everything that the game took for the graphics chip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Whole {
    pub(super) used: u64,
    /// What it took from the system, with the holes between the used parts.
    pub(super) reserved: u64,
}

/// Lets the game ask the part that draws, which works on another thread.
#[derive(Resource, Clone, Default)]
pub(super) struct Counter(Arc<Shared>);

#[derive(Default)]
struct Shared {
    /// Whether something here draws at all.
    draws: AtomicBool,
    asked: AtomicBool,
    answer: Mutex<Option<Drawing>>,
}

impl Counter {
    pub(super) fn ask(&self) {
        self.0.asked.store(true, Ordering::Release);
    }

    /// Nothing until the part that draws has counted. Then what it counted, once, or `Some(None)` when
    /// nothing draws.
    pub(super) fn answer(&self) -> Option<Option<Drawing>> {
        if !self.0.draws.load(Ordering::Relaxed) {
            return Some(None);
        }
        self.0.answer.lock().unwrap_or_else(PoisonError::into_inner).take().map(Some)
    }
}

/// Lets the part of `app` that draws answer to `counter`.
pub(super) fn count_in(app: &mut App, counter: &Counter) {
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    counter.0.draws.store(true, Ordering::Relaxed);
    render
        .insert_resource(counter.clone())
        .add_systems(Render, count.in_set(RenderSystems::Cleanup));
}

fn count(
    counter: Res<Counter>,
    images: Res<RenderAssets<GpuImage>>,
    meshes: Res<MeshAllocator>,
    device: Res<RenderDevice>,
) {
    if !counter.0.asked.swap(false, Ordering::Acquire) {
        return;
    }
    let textures = images
        .iter()
        .map(|(_, image)| &image.texture)
        .filter(|texture| !texture.usage().contains(TextureUsages::RENDER_ATTACHMENT))
        .map(bytes_of)
        .sum();
    let whole = device.wgpu_device().generate_allocator_report().map(|report| Whole {
        used: report.total_allocated_bytes,
        reserved: report.total_reserved_bytes,
    });
    let drawing = Drawing { textures, models: meshes.slabs_size(), whole };
    *counter.0.answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(drawing);
}

/// The bytes of a texture with all its smaller copies. The chip may round each one up.
fn bytes_of(texture: &Texture) -> u64 {
    let levels = (0..texture.mip_level_count())
        .map(|level| texture.size().mip_level_size(level, texture.dimension()))
        .map(|size| texture.format().theoretical_memory_footprint(size));
    levels.sum::<u64>() * u64::from(texture.sample_count())
}
