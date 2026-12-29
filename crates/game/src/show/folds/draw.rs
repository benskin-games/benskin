//! The four passes: take the distances, measure the folds, smooth out the grain of that, and darken the
//! picture. Only the last one has the full size.

use bevy::{
    core_pipeline::{FullscreenShader, core_3d::CORE_3D_DEPTH_FORMAT},
    ecs::query::QueryItem,
    prelude::*,
    render::{
        diagnostic::RecordDiagnostics,
        render_resource::{
            binding_types::{
                texture_2d, texture_depth_2d, texture_depth_2d_multisampled, uniform_buffer,
            },
            *,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::{CachedTexture, TextureCache},
        view::{
            ExtractedView, ViewDepthStencilTexture, ViewTarget, ViewUniform, ViewUniformOffset,
            ViewUniforms,
        },
    },
};

use super::{
    Folds,
    opaque::{SeeThrough, more_follows, paints_on},
};

/// How far away each place is, in metres. The pass that measures reads it many times for each pixel, so it
/// is as small as it can be.
const FAR: TextureFormat = TextureFormat::R16Float;
/// How open each place is, then how far away it is, in metres.
const OPEN_AND_FAR: TextureFormat = TextureFormat::Rg16Float;
/// The small pictures have one pixel for so many of the whole one, in each direction: `COARSE` in the shader.
const COARSE: u32 = 2;

/// What all passes share.
#[derive(Resource)]
pub(crate) struct Passes {
    /// What they read, when the camera takes one sample for each pixel, and when it takes several.
    reads: [BindGroupLayoutDescriptor; 2],
    fullscreen: FullscreenShader,
    shader: Handle<Shader>,
}

impl Passes {
    fn reads(&self, samples: u32) -> &BindGroupLayoutDescriptor {
        &self.reads[usize::from(samples > 1)]
    }
}

/// One pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Pass {
    Distance,
    Measure,
    Smooth,
    /// Onto a picture of this format.
    Darken(TextureFormat),
}

/// Which pass, for a camera with this many samples for each pixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Key {
    pass: Pass,
    samples: u32,
}

/// The pipelines of one camera, in the order of the passes.
#[derive(Component)]
pub(crate) struct Chosen([CachedRenderPipelineId; 4]);

/// What was in the picture does not matter: the pass writes all of it.
fn onto(picture: &CachedTexture) -> RenderPassColorAttachment<'_> {
    let view = &*picture.default_view;
    let ops = Operations::default();
    RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops }
}

/// The pictures between the passes. Each pass reads what the one before wrote.
#[derive(Component)]
pub(crate) struct Between([CachedTexture; 3]);

pub(super) fn prepare_the_pipelines(
    mut commands: Commands,
    fullscreen: Res<FullscreenShader>,
    assets: Res<AssetServer>,
) {
    let reads = |depth: BindGroupLayoutEntryBuilder| {
        let between = texture_2d(TextureSampleType::Float { filterable: false });
        let entries = (uniform_buffer::<ViewUniform>(true), depth, between);
        let entries = BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, entries);
        BindGroupLayoutDescriptor::new("folds", &entries)
    };
    commands.insert_resource(Passes {
        reads: [reads(texture_depth_2d()), reads(texture_depth_2d_multisampled())],
        fullscreen: fullscreen.clone(),
        shader: super::shader(&assets),
    });
    commands.init_resource::<SpecializedRenderPipelines<Passes>>();
}

impl SpecializedRenderPipeline for Passes {
    type Key = Key;

    fn specialize(&self, Key { pass, samples }: Key) -> RenderPipelineDescriptor {
        // The light that is there, times what the shader says.
        let times = BlendState {
            color: BlendComponent {
                src_factor: BlendFactor::Dst,
                dst_factor: BlendFactor::Zero,
                operation: BlendOperation::Add,
            },
            alpha: BlendComponent {
                src_factor: BlendFactor::Zero,
                dst_factor: BlendFactor::One,
                operation: BlendOperation::Add,
            },
        };
        let (entry, format, blend) = match pass {
            Pass::Distance => ("take_the_distance", FAR, None),
            Pass::Measure => ("measure", OPEN_AND_FAR, None),
            Pass::Smooth => ("smooth_out", OPEN_AND_FAR, None),
            Pass::Darken(format) => ("darken", format, Some(times)),
        };
        let onto_the_picture = matches!(pass, Pass::Darken(_));
        let has_many = (samples > 1).then(|| "MANY_SAMPLES".into());
        RenderPipelineDescriptor {
            label: Some(format!("folds: {entry}").into()),
            layout: vec![self.reads(samples).clone()],
            vertex: self.fullscreen.to_vertex_state(),
            multisample: MultisampleState {
                count: if onto_the_picture { samples } else { 1 },
                ..default()
            },
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                shader_defs: has_many.into_iter().collect(),
                entry_point: Some(entry.into()),
                targets: vec![Some(ColorTargetState {
                    format,
                    blend,
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }),
            ..default()
        }
    }
}

pub(super) fn choose_the_pipelines(
    mut commands: Commands,
    cache: Res<PipelineCache>,
    passes: Res<Passes>,
    mut pipelines: ResMut<SpecializedRenderPipelines<Passes>>,
    cameras: Query<(Entity, &ExtractedView, &Msaa), With<Folds>>,
) {
    for (camera, view, msaa) in &cameras {
        let samples = msaa.samples();
        let chosen =
            [Pass::Distance, Pass::Measure, Pass::Smooth, Pass::Darken(view.target_format)]
                .map(|pass| pipelines.specialize(&cache, &passes, Key { pass, samples }));
        commands.entity(camera).insert(Chosen(chosen));
    }
}

pub(super) fn prepare_the_pictures(
    mut commands: Commands,
    mut textures: ResMut<TextureCache>,
    device: Res<RenderDevice>,
    cameras: Query<(Entity, &ViewTarget), With<Folds>>,
) {
    for (camera, target) in &cameras {
        let whole = target.main_texture().size();
        let size = Extent3d {
            width: whole.width.div_ceil(COARSE),
            height: whole.height.div_ceil(COARSE),
            ..whole
        };
        let pictures =
            [("folds: far", FAR), ("folds: open", OPEN_AND_FAR), ("folds: smooth", OPEN_AND_FAR)];
        let between = pictures.map(|(label, format)| {
            let picture = TextureDescriptor {
                label: Some(label),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            };
            textures.get(&device, picture)
        });
        commands.entity(camera).insert(Between(between));
    }
}

type Seen = (
    &'static ExtractedView,
    &'static ViewTarget,
    &'static ViewDepthStencilTexture,
    &'static ViewUniformOffset,
    &'static Msaa,
    &'static Chosen,
    &'static Between,
    &'static Folds,
);

pub(crate) fn darken(
    view: ViewQuery<Seen>,
    passes: Res<Passes>,
    cache: Res<PipelineCache>,
    uniforms: Res<ViewUniforms>,
    see_through: Res<SeeThrough>,
    mut ctx: RenderContext,
) {
    let (extracted, target, depth, offset, msaa, chosen, between, _): QueryItem<Seen> =
        view.into_inner();
    let ready = chosen.0.map(|id| cache.get_render_pipeline(id));
    let ([Some(distance), Some(measure), Some(smooth), Some(darken)], Some(uniform)) =
        (ready, uniforms.uniforms.binding())
    else {
        return;
    };
    let depth = depth.texture();
    // In the first frame after the level changes, the depth may still be one that nobody can read.
    if !depth.usage().contains(TextureUsages::TEXTURE_BINDING)
        || depth.format() != CORE_3D_DEPTH_FORMAT
    {
        return;
    }
    let depth = depth.create_view(&TextureViewDescriptor::default());
    let layout = cache.get_bind_group_layout(passes.reads(msaa.samples()));
    let [far, open, even] = &between.0;
    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    let span = diagnostics.time_span(ctx.command_encoder(), "folds");
    let names = ["folds: distance", "folds: measure", "folds: smooth", "folds: darken"];
    for (name, (pipeline, reads, writes)) in names.into_iter().zip([
        // The first one reads no picture, but the layout wants one that it does not write.
        (distance, even, onto(far)),
        (measure, far, onto(open)),
        (smooth, open, onto(even)),
        (darken, even, paints_on(target, more_follows(extracted, &see_through))),
    ]) {
        let entries = (uniform.clone(), &depth, &reads.default_view);
        let entries = BindGroupEntries::sequential(entries);
        let reads = ctx.render_device().create_bind_group("folds", &layout, &entries);
        let own = diagnostics.time_span(ctx.command_encoder(), name);
        let mut pass = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor {
            label: Some("folds"),
            color_attachments: &[Some(writes)],
            ..default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &reads, &[offset.offset]);
        pass.draw(0..3, 0..1);
        drop(pass);
        own.end(ctx.command_encoder());
    }
    span.end(ctx.command_encoder());
}
