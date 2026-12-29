//! The low clouds at half the width and height, for a computer with a graphics card.
//!
//! The ray through the clouds walks many steps, and on a wide screen that took more time than anything
//! else in the sky. Clouds are soft, so one pixel in four is enough for them. This pass runs once all solid
//! things are there, and only walks where the sky shows. `dome.wesl` then takes the clouds from its picture.
//! The sun, the stars and the high clouds stay as sharp as they were.

use bevy::{
    asset::{RenderAssetUsages, load_embedded_asset},
    core_pipeline::{
        Core3d, FullscreenShader,
        core_3d::{CORE_3D_DEPTH_FORMAT, main_transparent_pass_3d},
    },
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        diagnostic::RecordDiagnostics,
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_asset::RenderAssets,
        render_resource::{
            binding_types::{
                sampler, texture_2d, texture_depth_2d, texture_depth_2d_multisampled,
                uniform_buffer,
            },
            *,
        },
        renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery},
        texture::GpuImage,
        view::{ViewDepthStencilTexture, ViewUniform, ViewUniformOffset, ViewUniforms},
    },
};

use super::{Heaven, Look};
use crate::{
    folds::{self, Folds},
    mirror::Eye,
};

/// The colour of the clouds, then 1 more than what they hide.
const FORMAT: TextureFormat = TextureFormat::Rgba16Float;

/// What the pass needs from the game.
#[derive(Resource, ExtractResource, Clone, Default)]
#[extract_app(RenderApp)]
pub(super) struct Apart {
    /// Its picture, and the size of it. None on the levels without the pass.
    picture: Option<(Handle<Image>, UVec2)>,
    noise: Option<Handle<Image>>,
    look: Look,
}

/// Half the size of what the camera paints on, rounded up: the shader counts the same way.
fn half(whole: UVec2) -> UVec2 {
    whole.map(|it| it.div_ceil(2))
}

/// Gives the pass the sky of this frame, and the sky a picture of the right size.
pub(super) fn fit(
    mut apart: ResMut<Apart>,
    images: Option<ResMut<Assets<Image>>>,
    mut heavens: ResMut<Assets<Heaven>>,
    sky: Query<&MeshMaterial3d<Heaven>>,
    camera: Query<(&Camera, Has<Folds>), Eye>,
) {
    let (Ok(sky), Ok((camera, has_a_card)), Some(mut images)) =
        (sky.single(), camera.single(), images)
    else {
        return;
    };
    let size = camera.physical_target_size().filter(|_| has_a_card).map(half);
    if size != apart.picture.as_ref().map(|(_, size)| *size) {
        apart.picture = size.map(|size| (images.add(picture(size)), size));
        if let Some(mut heaven) = heavens.get_mut(&sky.0) {
            heaven.small = apart.picture.as_ref().map(|(picture, _)| picture.clone());
        }
    }
    if let Some(heaven) = heavens.get(&sky.0).filter(|_| apart.picture.is_some()) {
        apart.look = heaven.look;
        apart.noise.clone_from(&heaven.noise);
    }
}

/// An empty picture of this size, that only the graphics chip has.
fn picture(size: UVec2) -> Image {
    let mut picture = Image::new_target_texture(size.x, size.y, FORMAT, None);
    picture.asset_usage = RenderAssetUsages::RENDER_WORLD;
    picture
}

pub(super) fn add_to(app: &mut App) {
    app.add_plugins(ExtractResourcePlugin::<Apart>::default());
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render
        .init_resource::<Numbers>()
        .add_systems(RenderStartup, prepare)
        .add_systems(Render, write_the_look.in_set(RenderSystems::PrepareResources))
        .add_systems(Core3d, walk.after(folds::draw::darken).before(main_transparent_pass_3d));
}

/// The sky of this frame, for the shader.
#[derive(Resource, Default)]
struct Numbers(UniformBuffer<Look>);

fn write_the_look(
    apart: Option<Res<Apart>>,
    mut numbers: ResMut<Numbers>,
    (device, queue): (Res<RenderDevice>, Res<RenderQueue>),
) {
    if let Some(apart) = apart.filter(|it| it.picture.is_some()) {
        numbers.0.set(apart.look);
        numbers.0.write_buffer(&device, &queue);
    }
}

/// The pass for a camera with one sample for each pixel, and for one with several.
#[derive(Resource)]
struct Walk([(BindGroupLayoutDescriptor, CachedRenderPipelineId); 2]);

fn prepare(
    mut commands: Commands,
    fullscreen: Res<FullscreenShader>,
    assets: Res<AssetServer>,
    pipelines: Res<PipelineCache>,
) {
    let shader: Handle<Shader> = load_embedded_asset!(&*assets, "dome.wesl");
    let one = |depth: BindGroupLayoutEntryBuilder, has_many: bool| {
        let entries = (
            uniform_buffer::<Look>(false),
            texture_2d(TextureSampleType::Float { filterable: true }),
            sampler(SamplerBindingType::Filtering),
            uniform_buffer::<ViewUniform>(true),
            depth,
        );
        let entries = BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, entries);
        let layout = BindGroupLayoutDescriptor::new("low clouds", &entries);
        let many = has_many.then(|| "MANY_SAMPLES".into());
        let target = ColorTargetState { format: FORMAT, blend: None, write_mask: ColorWrites::ALL };
        let pipeline = pipelines.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some("low clouds".into()),
            layout: vec![layout.clone()],
            vertex: fullscreen.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: shader.clone(),
                shader_defs: ["APART".into()].into_iter().chain(many).collect(),
                entry_point: Some("walk_apart".into()),
                targets: vec![Some(target)],
                ..default()
            }),
            ..default()
        });
        (layout, pipeline)
    };
    let kinds = [one(texture_depth_2d(), false), one(texture_depth_2d_multisampled(), true)];
    commands.insert_resource(Walk(kinds));
}

type Seen =
    (&'static ViewDepthStencilTexture, &'static ViewUniformOffset, &'static Msaa, &'static Folds);

fn walk(
    view: ViewQuery<Seen>,
    (apart, numbers): (Option<Res<Apart>>, Res<Numbers>),
    (walk, pipelines): (Res<Walk>, Res<PipelineCache>),
    (images, uniforms): (Res<RenderAssets<GpuImage>>, Res<ViewUniforms>),
    mut ctx: RenderContext,
) {
    let (depth, offset, msaa, _) = view.into_inner();
    let Some(apart) = apart else { return };
    let (Some((picture, _)), Some(noise)) = (&apart.picture, &apart.noise) else { return };
    let (layout, pipeline) = &walk.0[usize::from(msaa.samples() > 1)];
    let (Some(picture), Some(noise), Some(pipeline), Some(look), Some(uniform)) = (
        images.get(picture),
        images.get(noise),
        pipelines.get_render_pipeline(*pipeline),
        numbers.0.binding(),
        uniforms.uniforms.binding(),
    ) else {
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
    let entries = (look, &noise.texture_view, &noise.sampler, uniform, &depth);
    let reads = ctx.render_device().create_bind_group(
        "low clouds",
        &pipelines.get_bind_group_layout(layout),
        &BindGroupEntries::sequential(entries),
    );
    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    let span = diagnostics.time_span(ctx.command_encoder(), "low clouds");
    let mut pass = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor {
        label: Some("low clouds"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: &picture.texture_view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations::default(),
        })],
        ..default()
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &reads, &[offset.offset]);
    pass.draw(0..3, 0..1);
    drop(pass);
    span.end(ctx.command_encoder());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_small_picture_covers_the_last_pixel_of_an_odd_screen() {
        assert_eq!(half(UVec2::new(5120, 1440)), UVec2::new(2560, 720));
        assert_eq!(half(UVec2::new(1367, 769)), UVec2::new(684, 385));
    }

    #[test]
    fn only_a_computer_with_a_graphics_card_gets_the_picture() {
        let mut app = App::new();
        app.init_resource::<Apart>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Heaven>>()
            .add_systems(Update, fit);
        let sky = app.world_mut().resource_mut::<Assets<Heaven>>().add(Heaven::default());
        app.world_mut().spawn(MeshMaterial3d(sky.clone()));
        let mut camera = Camera::default();
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(1280, 720),
            scale_factor: 1.0,
        });
        let camera = app.world_mut().spawn((Camera3d::default(), camera)).id();
        let has_one = |app: &mut App| {
            app.update();
            let small =
                app.world().resource::<Assets<Heaven>>().get(&sky).map(|it| it.small.clone());
            small.flatten().is_some()
        };
        assert!(!has_one(&mut app));
        app.world_mut().entity_mut(camera).insert(Folds);
        assert!(has_one(&mut app));
        assert_eq!(
            app.world().resource::<Apart>().picture.as_ref().unwrap().1,
            UVec2::new(640, 360)
        );
        app.world_mut().entity_mut(camera).remove::<Folds>();
        assert!(!has_one(&mut app));
    }
}
