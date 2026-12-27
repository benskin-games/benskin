//! Puts what the small camera saw into the picture that smooth things mirror, and new paint too.
//! This part runs next to the graphics chip.

use std::{num::NonZeroU64, sync::Arc};

use bevy::{
    asset::{embedded_asset, embedded_path},
    core_pipeline::{FullscreenShader, schedule::camera_driver},
    prelude::*,
    render::{
        RenderApp, RenderStartup,
        extract_resource::ExtractResource,
        render_asset::RenderAssets,
        render_resource::{
            BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, Buffer,
            BufferBinding, BufferDescriptor, BufferUsages, CachedRenderPipelineId,
            ColorTargetState, ColorWrites, Extent3d, FragmentState, Operations, Origin3d,
            PipelineCache, RenderPassColorAttachment, RenderPassDescriptor,
            RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor, ShaderStages,
            TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect, TextureSampleType,
            TextureViewDescriptor, TextureViewDimension,
            binding_types::{sampler, texture_2d, uniform_buffer_sized},
        },
        renderer::{RenderContext, RenderDevice, RenderGraph, RenderGraphSystems, RenderQueue},
        texture::GpuImage,
    },
};

use super::shiny::{COPIES, FORMAT, PIXEL, SIDE, start_of};

/// The camera draws these copies. The softer ones show too little of the street to be worth it.
const SHARP: u32 = 3;
/// Every graphics chip can read numbers that are this far apart, in bytes.
const APART: u64 = 256;
const NUMBERS: NonZeroU64 = NonZeroU64::new(16).unwrap();

/// The newest paint. Each new one has a higher number.
#[derive(Resource, ExtractResource, Clone, Default)]
#[extract_app(RenderApp)]
pub(crate) struct Paint {
    pixels: Arc<Vec<u8>>,
    number: u32,
}

impl Paint {
    pub(super) fn renew(&mut self, pixels: Vec<u8>) {
        *self = Self { pixels: Arc::new(pixels), number: self.number + 1 };
    }
}

/// The side that the small camera draws in this frame.
#[derive(Resource, ExtractResource, Clone, Default)]
#[extract_app(RenderApp)]
pub(super) struct Side {
    /// What the camera sees.
    pub(super) seen: Option<Handle<Image>>,
    /// The picture that smooth things mirror.
    pub(super) picture: Option<Handle<Image>>,
    /// Whether the camera draws the sharp copies, in this frame or in one of the next.
    is_drawn: bool,
    /// The number of the side. None in a frame without one, and while the level is too low.
    now: Option<u32>,
    /// One step of light on the screen is this much in the picture.
    pub(super) share: f32,
}

impl Side {
    /// Says whether the camera draws at all, and the side of this frame.
    pub(super) fn turn_to(&mut self, is_drawn: bool, now: Option<u32>) {
        (self.is_drawn, self.now) = (is_drawn, now);
    }

    /// The paint that the picture needs, and whether the camera draws the sharp copies. While this
    /// stays as it is, no paint covers what the camera drew.
    fn asks_for(&self, paint: &Paint) -> (u32, bool) {
        (paint.number, self.is_drawn)
    }
}

#[derive(Resource)]
struct Copying {
    layout: BindGroupLayoutDescriptor,
    pipeline: CachedRenderPipelineId,
    sampler: Sampler,
    numbers: Buffer,
}

pub(super) fn add_to(app: &mut App) {
    embedded_asset!(app, "copying.wesl");
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render.add_systems(RenderStartup, prepare).add_systems(
        RenderGraph,
        (put_paint, copy_the_side).chain().after(camera_driver).in_set(RenderGraphSystems::Render),
    );
}

fn prepare(
    mut commands: Commands,
    chip: Res<RenderDevice>,
    assets: Res<AssetServer>,
    corners: Res<FullscreenShader>,
    pipelines: Res<PipelineCache>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        "a side of the street",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                uniform_buffer_sized(true, Some(NUMBERS)),
            ),
        ),
    );
    let path = embedded_path!("copying.wesl");
    let shader = assets.load(bevy::asset::AssetPath::from(path).with_source("embedded"));
    let pipeline = pipelines.queue_render_pipeline(RenderPipelineDescriptor {
        label: Some("a side of the street".into()),
        layout: vec![layout.clone()],
        vertex: corners.to_vertex_state(),
        fragment: Some(FragmentState {
            shader,
            targets: vec![Some(ColorTargetState {
                format: FORMAT,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            ..default()
        }),
        ..default()
    });
    let numbers = chip.create_buffer(&BufferDescriptor {
        label: Some("a side of the street"),
        size: APART * u64::from(SHARP),
        usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let sampler = chip.create_sampler(&SamplerDescriptor {
        mag_filter: bevy::render::render_resource::FilterMode::Linear,
        min_filter: bevy::render::render_resource::FilterMode::Linear,
        ..default()
    });
    commands.insert_resource(Copying { layout, pipeline, sampler, numbers });
}

/// Whether paint covers this copy, or the camera draws it.
fn is_painted(copy: u32, is_drawn: bool) -> bool {
    !is_drawn || copy >= SHARP
}

/// Puts new paint into the picture. A new picture instead would make every material look for it.
fn put_paint(
    (paint, side): (Res<Paint>, Res<Side>),
    images: Res<RenderAssets<GpuImage>>,
    queue: Res<RenderQueue>,
    mut done: Local<(u32, bool)>,
) {
    let next = side.asks_for(&paint);
    if *done == next || paint.pixels.is_empty() {
        return;
    }
    let Some(picture) = side.picture.as_ref().and_then(|picture| images.get(picture)) else {
        return;
    };
    *done = next;
    let all = (0..6).flat_map(|side| (0..COPIES).map(move |copy| (side, copy)));
    for (number, copy) in all.filter(|(_, copy)| is_painted(*copy, next.1)) {
        let wide = SIDE >> copy;
        queue.write_texture(
            TexelCopyTextureInfo {
                texture: &picture.texture,
                mip_level: copy,
                origin: Origin3d { x: 0, y: 0, z: number },
                aspect: TextureAspect::All,
            },
            &paint.pixels[start_of(number, copy)..start_of(number, copy + 1)],
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(wide * PIXEL),
                rows_per_image: None,
            },
            Extent3d { width: wide, height: wide, depth_or_array_layers: 1 },
        );
    }
}

/// Draws what the camera saw into the sharp copies of its side.
fn copy_the_side(
    (side, copying): (Res<Side>, Option<Res<Copying>>),
    images: Res<RenderAssets<GpuImage>>,
    pipelines: Res<PipelineCache>,
    (chip, queue): (Res<RenderDevice>, Res<RenderQueue>),
    mut context: RenderContext,
) {
    let (Some(copying), Some(number)) = (copying, side.now) else { return };
    let image = |handle: &Option<Handle<Image>>| handle.as_ref().and_then(|one| images.get(one));
    let (Some(seen), Some(picture)) = (image(&side.seen), image(&side.picture)) else { return };
    let Some(pipeline) = pipelines.get_render_pipeline(copying.pipeline) else { return };
    let group = chip.create_bind_group(
        "a side of the street",
        &pipelines.get_bind_group_layout(&copying.layout),
        &BindGroupEntries::sequential((
            &seen.texture_view,
            &copying.sampler,
            BufferBinding { buffer: &copying.numbers, offset: 0, size: Some(NUMBERS) },
        )),
    );
    for copy in 0..SHARP {
        // The share, how many times to look along each side of a pixel, and room.
        let numbers = [side.share, (1 << copy) as f32, 0.0, 0.0].map(f32::to_le_bytes);
        let place = APART * u64::from(copy);
        queue.write_buffer(&copying.numbers, place, numbers.as_flattened());
        let into = picture.texture.create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2),
            base_mip_level: copy,
            mip_level_count: Some(1),
            base_array_layer: number,
            array_layer_count: Some(1),
            ..default()
        });
        let mut pass = context.command_encoder().begin_render_pass(&RenderPassDescriptor {
            label: Some("a side of the street"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &into,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            ..default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &group, &[place as u32]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_the_camera_everything_is_painted_and_with_it_the_rest() {
        assert!((0..COPIES).all(|copy| is_painted(copy, false)));
        let painted: Vec<u32> = (0..COPIES).filter(|copy| is_painted(*copy, true)).collect();
        assert_eq!(painted, Vec::from_iter(SHARP..COPIES));
    }

    #[test]
    fn a_frame_without_a_side_brings_no_paint() {
        let (mut side, paint) = (Side::default(), Paint::default());
        side.turn_to(true, Some(2));
        let before = side.asks_for(&paint);
        side.turn_to(true, None);
        assert_eq!(side.asks_for(&paint), before);
        side.turn_to(false, None);
        assert_ne!(side.asks_for(&paint), before);
    }
}
