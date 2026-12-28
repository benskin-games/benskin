//! Paints everything that hides what is behind it, in place of the engine's own system.
//!
//! The engine joins the edge samples of each pixel after every pass. The passes that follow start again from
//! the samples and join them once more, so only the last time counts. This system leaves the join out where
//! another pass follows for sure. The picture stays the same.

use bevy::{
    core_pipeline::core_3d::{AlphaMask3d, Opaque3d, Transparent3d},
    ecs::query::QueryItem,
    prelude::*,
    render::{
        camera::ExtractedCamera,
        diagnostic::RecordDiagnostics,
        render_phase::{ViewBinnedRenderPhases, ViewSortedRenderPhases},
        render_resource::{RenderPassColorAttachment, RenderPassDescriptor, StoreOp},
        renderer::{RenderContext, ViewQuery},
        view::{ExtractedView, ViewDepthStencilTexture, ViewTarget},
    },
};

/// Water, glass and glows: the last thing that a camera paints on the samples.
pub(super) type SeeThrough = ViewSortedRenderPhases<Transparent3d>;

/// Whether water, glass or glows follow for this camera. Their pass joins the samples.
pub(super) fn more_follows(view: &ExtractedView, see_through: &SeeThrough) -> bool {
    see_through.get(&view.retained_view_entity).is_some_and(|phase| !phase.items.is_empty())
}

/// Where a camera paints. It joins the samples only when nothing follows.
pub(super) fn paints_on(target: &ViewTarget, more_follows: bool) -> RenderPassColorAttachment<'_> {
    let mut attachment = target.get_color_attachment();
    if more_follows {
        attachment.resolve_target = None;
    }
    attachment
}

type Seen = (
    &'static ExtractedCamera,
    &'static ExtractedView,
    &'static ViewTarget,
    &'static ViewDepthStencilTexture,
);

/// The game has no sky box, so this one leaves out what the engine's system does for it.
pub(crate) fn paint_the_opaque(
    world: &World,
    view: ViewQuery<(Seen, Has<super::Folds>)>,
    whole: Res<ViewBinnedRenderPhases<Opaque3d>>,
    with_holes: Res<ViewBinnedRenderPhases<AlphaMask3d>>,
    see_through: Res<SeeThrough>,
    mut ctx: RenderContext,
) {
    let entity = view.entity();
    let ((camera, view, target, depth), is_the_player): (QueryItem<Seen>, bool) = view.into_inner();
    let (Some(whole), Some(with_holes)) =
        (whole.get(&view.retained_view_entity), with_holes.get(&view.retained_view_entity))
    else {
        return;
    };
    let diagnostics = ctx.diagnostic_recorder();
    let diagnostics = diagnostics.as_deref();
    // The second time, the depth of all is known: so the least that a perfect order would shade.
    let names: &[&'static str] = if crate::probe::without("order") {
        &["first_time", "main_opaque_pass_3d"]
    } else if is_the_player {
        &["main_opaque_pass_3d"]
    } else {
        &["small_opaque"]
    };
    let joins = !more_follows(view, &see_through);
    let whole_span = is_the_player.then(|| {
        diagnostics.time_span(ctx.command_encoder(), if joins { "around and join" } else { "around" })
    });
    for &name in names {
        let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
            label: Some(name),
            color_attachments: &[Some(paints_on(target, more_follows(view, &see_through)))],
            depth_stencil_attachment: Some(depth.get_attachment(StoreOp::Store)),
            ..default()
        });
        // The bench knows the pass by the engine's name.
        let span = diagnostics.pass_span(&mut pass, name);
        if let Some(viewport) = camera.viewport.as_ref() {
            pass.set_camera_viewport(viewport);
        }
        if !whole.is_empty()
            && let Err(error) = whole.render(&mut pass, world, entity)
        {
            error!("the opaque things were not painted: {error:?}");
        }
        if !with_holes.is_empty()
            && let Err(error) = with_holes.render(&mut pass, world, entity)
        {
            error!("the things with holes were not painted: {error:?}");
        }
        span.end(&mut pass);
    }
    if let Some(span) = whole_span {
        span.end(ctx.command_encoder());
    }
    if is_the_player && crate::probe::without("empty") {
        for (name, has_colour, has_depth, joins) in [
            ("empty: nothing", false, false, false),
            ("empty: colour", true, false, false),
            ("empty: depth", false, true, false),
            ("empty: both", true, true, false),
            ("empty: colour and join", true, false, true),
        ] {
            let span = diagnostics.time_span(ctx.command_encoder(), name);
            if has_colour || has_depth {
                let colour = [Some(paints_on(target, !joins))];
                ctx.command_encoder().begin_render_pass(&RenderPassDescriptor {
                    label: Some(name),
                    color_attachments: if has_colour { &colour } else { &[] },
                    depth_stencil_attachment: has_depth.then(|| depth.get_attachment(StoreOp::Store)),
                    ..default()
                });
            }
            span.end(ctx.command_encoder());
        }
    }
}
