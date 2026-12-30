//! The passes: keep what is bright, make it smaller step by step, bring it back up, and lay it over the picture.

use bevy::{
    core_pipeline::FullscreenShader,
    prelude::*,
    render::{
        diagnostic::RecordDiagnostics,
        render_resource::{
            binding_types::{sampler, texture_2d},
            *,
        },
        renderer::{RenderContext, RenderDevice, ViewQuery},
        texture::{CachedTexture, TextureCache},
        view::{ExtractedView, ViewTarget},
    },
};

use super::Bloom;

/// Light without a sign and without opacity: four bytes for a pixel.
const LIGHT: TextureFormat = TextureFormat::Rg11b10Ufloat;
/// The largest of the small pictures has one pixel for so many of the whole one, in each direction.
const COARSE: u32 = 4;
/// So many small pictures, each half as wide as the one before. More of them spread the light further.
const STEPS: u32 = 5;

/// What all passes share.
#[derive(Resource)]
pub(super) struct Passes {
    reads: BindGroupLayoutDescriptor,
    smoothly: Sampler,
    fullscreen: FullscreenShader,
    shader: Handle<Shader>,
}

/// One pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Pass {
    KeepTheBright,
    GoDown,
    GoUp,
    /// Onto a picture of this format.
    LayOver(TextureFormat),
}

/// The pipelines of one camera: keep, down, up, and over the picture.
#[derive(Component)]
pub(super) struct Chosen([CachedRenderPipelineId; 4]);

/// The pictures between the passes, from the largest to the smallest.
#[derive(Component)]
pub(super) struct Between(Vec<CachedTexture>);

pub(super) fn prepare_the_pipelines(
    mut commands: Commands,
    device: Res<RenderDevice>,
    fullscreen: Res<FullscreenShader>,
    assets: Res<AssetServer>,
) {
    let entries = (
        texture_2d(TextureSampleType::Float { filterable: true }),
        sampler(SamplerBindingType::Filtering),
    );
    let entries = BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, entries);
    commands.insert_resource(Passes {
        reads: BindGroupLayoutDescriptor::new("bloom", &entries),
        smoothly: device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        }),
        fullscreen: fullscreen.clone(),
        shader: super::shader(&assets),
    });
    commands.init_resource::<SpecializedRenderPipelines<Passes>>();
}

/// Adds the light, times `share`, to what is there.
fn adds(share: BlendFactor) -> Option<BlendState> {
    let add = |src_factor| BlendComponent {
        src_factor,
        dst_factor: BlendFactor::One,
        operation: BlendOperation::Add,
    };
    Some(BlendState { color: add(share), alpha: add(BlendFactor::Zero) })
}

impl SpecializedRenderPipeline for Passes {
    type Key = Pass;

    fn specialize(&self, pass: Pass) -> RenderPipelineDescriptor {
        let (entry, format, blend) = match pass {
            Pass::KeepTheBright => ("keep_the_bright", LIGHT, None),
            Pass::GoDown => ("go_down", LIGHT, None),
            Pass::GoUp => ("go_up", LIGHT, adds(BlendFactor::One)),
            Pass::LayOver(format) => ("lay_over", format, adds(BlendFactor::Constant)),
        };
        RenderPipelineDescriptor {
            label: Some(format!("bloom: {entry}").into()),
            layout: vec![self.reads.clone()],
            vertex: self.fullscreen.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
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
    cameras: Query<(Entity, &ExtractedView), With<Bloom>>,
) {
    for (camera, view) in &cameras {
        let all =
            [Pass::KeepTheBright, Pass::GoDown, Pass::GoUp, Pass::LayOver(view.target_format)];
        let chosen = all.map(|pass| pipelines.specialize(&cache, &passes, pass));
        commands.entity(camera).insert(Chosen(chosen));
    }
}

pub(super) fn prepare_the_pictures(
    mut commands: Commands,
    mut textures: ResMut<TextureCache>,
    device: Res<RenderDevice>,
    cameras: Query<(Entity, &ViewTarget), With<Bloom>>,
) {
    for (camera, target) in &cameras {
        let whole = target.main_texture().size();
        let between = (0..STEPS).map(|step| {
            let coarse = COARSE << step;
            let picture = TextureDescriptor {
                label: Some("bloom"),
                size: Extent3d {
                    width: whole.width.div_ceil(coarse),
                    height: whole.height.div_ceil(coarse),
                    ..whole
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: LIGHT,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            };
            textures.get(&device, picture)
        });
        commands.entity(camera).insert(Between(between.collect()));
    }
}

pub(super) fn spread(
    view: ViewQuery<(&ViewTarget, &Chosen, &Between, &Bloom)>,
    passes: Res<Passes>,
    cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    let (target, chosen, between, bloom) = view.into_inner();
    let ready = chosen.0.map(|id| cache.get_render_pipeline(id));
    let [Some(keep), Some(down), Some(up), Some(over)] = ready else { return };
    let pictures: Vec<_> = between.0.iter().map(|it| &it.default_view).collect();
    let Some(&largest) = pictures.first() else { return };
    let whole = target.main_texture_view();
    // What was in a small picture does not matter on the way down.
    let (new, onto) = (LoadOp::Clear(default()), LoadOp::Load);
    let downwards = pictures.windows(2).map(|pair| (down, pair[0], pair[1], new));
    let upwards = pictures.windows(2).rev().map(|pair| (up, pair[1], pair[0], onto));
    let steps = std::iter::once((keep, whole, largest, new))
        .chain(downwards)
        .chain(upwards)
        .chain([(over, largest, whole, onto)]);

    let layout = cache.get_bind_group_layout(&passes.reads);
    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    let span = diagnostics.time_span(ctx.command_encoder(), "bloom");
    // Each step on the way up adds one more picture, so the sum gets no brighter with more of them.
    let share = bloom.strength / pictures.len() as f32;
    for (pipeline, reads, writes, load) in steps {
        let entries = BindGroupEntries::sequential((reads, &passes.smoothly));
        let reads = ctx.render_device().create_bind_group("bloom", &layout, &entries);
        let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some("bloom"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: writes,
                depth_slice: None,
                resolve_target: None,
                ops: Operations { load, store: StoreOp::Store },
            })],
            ..default()
        });
        pass.set_render_pipeline(pipeline);
        pass.set_bind_group(0, &reads, &[]);
        pass.set_blend_constant(LinearRgba::gray(share));
        pass.draw(0..3, 0..1);
    }
    span.end(ctx.command_encoder());
}
