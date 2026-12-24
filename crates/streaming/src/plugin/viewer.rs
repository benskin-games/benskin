//! Who looks at the streamed textures, and from where.

use bevy::{
    camera::{Camera, Projection},
    ecs::{
        component::Component,
        resource::Resource,
        system::{Query, Res, ResMut},
    },
    math::Vec3,
    time::Time,
    transform::components::GlobalTransform,
};

use super::TextureStreams;
use crate::domain::{near::Viewpoint, streams::TextureId};

/// Marks something that is drawn with a streamed texture. Its material must be of the kind
/// the plugin was added for.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct StreamedTexture {
    /// The texture, from [`TextureStreams::add`].
    pub texture: TextureId,
    /// The metres that the whole width of the texture covers on the object.
    pub span: f32,
    /// The radius of a ball that holds the object, in metres.
    pub radius: f32,
}

/// Marks the camera that textures are streamed for.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct StreamingViewer {
    /// How many seconds ahead of the camera count as already there.
    pub lookahead: f32,
    last: Option<Vec3>,
}

impl StreamingViewer {
    /// A viewer that looks `lookahead` seconds ahead.
    #[must_use]
    pub fn new(lookahead: f32) -> Self {
        Self { lookahead, last: None }
    }
}

impl Default for StreamingViewer {
    fn default() -> Self {
        Self::new(1.0)
    }
}

/// Where each [`StreamingViewer`] is in this frame, with its look ahead in seconds. Anything
/// that loads by distance can read it.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Viewpoints(pub Vec<(Viewpoint, f32)>);

const FALLBACK_FOV: f32 = core::f32::consts::FRAC_PI_4;
const FALLBACK_HEIGHT: f32 = 720.0;

pub(super) fn find_viewpoints(
    time: Res<Time>,
    mut viewers: Query<(
        &GlobalTransform,
        &mut StreamingViewer,
        Option<&Projection>,
        Option<&Camera>,
    )>,
    mut viewpoints: ResMut<Viewpoints>,
) {
    viewpoints.0.clear();
    let seconds = time.delta_secs();
    for (transform, mut viewer, projection, camera) in &mut viewers {
        let position = transform.translation();
        let velocity = match viewer.last {
            Some(last) if seconds > 0.0 => (position - last) / seconds,
            _ => Vec3::ZERO,
        };
        viewer.last = Some(position);
        let fov = match projection {
            Some(Projection::Perspective(lens)) => lens.fov,
            _ => FALLBACK_FOV,
        };
        let height = camera
            .and_then(Camera::physical_viewport_size)
            .map_or(FALLBACK_HEIGHT, |size| size.y as f32);
        let viewpoint = Viewpoint::perspective(position, velocity, fov, height);
        viewpoints.0.push((viewpoint, viewer.lookahead));
    }
}

pub(super) fn see_textures(
    viewpoints: Res<Viewpoints>,
    seen: Query<(&GlobalTransform, &StreamedTexture)>,
    mut streams: ResMut<TextureStreams>,
) {
    let Some(running) = &mut streams.running else {
        return;
    };
    for (transform, streamed) in &seen {
        for (viewpoint, lookahead) in &viewpoints.0 {
            let distance = viewpoint.distance(transform.translation(), streamed.radius, *lookahead);
            running.streams.see(streamed.texture, viewpoint.pixels(streamed.span, distance));
        }
    }
}
