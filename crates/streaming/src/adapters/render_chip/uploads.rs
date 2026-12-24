//! The render world's end of the adapter: it writes the bytes, a few in each frame.

use std::sync::{
    Mutex, PoisonError,
    atomic::Ordering,
    mpsc::{Receiver, Sender},
};

use bevy::{
    ecs::{
        resource::Resource,
        system::{Res, ResMut},
    },
    render::{
        render_asset::RenderAssets,
        render_resource::{
            Extent3d, Origin3d, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect,
        },
        renderer::RenderQueue,
        texture::GpuImage,
    },
};

use super::link::{FromRender, Job, ToRender, UploadCount, UploadLimit};
use crate::domain::upload::{Cursor, pieces_for_frame};

/// Frames a texture may wait for Bevy to make it on the chip before it counts as refused.
const PATIENCE: u32 = 600;

/// The render world's end of the adapter: the textures being written.
#[derive(Resource)]
pub struct Uploads {
    from_main: Mutex<Receiver<ToRender>>,
    to_main: Mutex<Sender<FromRender>>,
    /// The most bytes written in one frame. A piece is at least one row of blocks, so a frame
    /// may pass this by one row.
    pub bytes_per_frame: UploadLimit,
    count: UploadCount,
    writing: Vec<Writing>,
}

struct Writing {
    job: Job,
    cursor: Cursor,
    waited: u32,
}

impl Uploads {
    /// `link` is the render end of a [`Link`].
    #[must_use]
    pub fn new(
        link: (Receiver<ToRender>, Sender<FromRender>),
        bytes_per_frame: UploadLimit,
        count: UploadCount,
    ) -> Self {
        Self {
            from_main: Mutex::new(link.0),
            to_main: Mutex::new(link.1),
            bytes_per_frame,
            count,
            writing: Vec::new(),
        }
    }
}

/// Writes the next pieces of the textures on their way, the oldest first, within the bytes of
/// one frame.
pub fn write_pieces(
    mut uploads: ResMut<Uploads>,
    images: Res<RenderAssets<GpuImage>>,
    queue: Res<RenderQueue>,
) {
    let uploads = &mut *uploads;
    let from_main = uploads.from_main.get_mut().unwrap_or_else(PoisonError::into_inner);
    for message in from_main.try_iter() {
        match message {
            ToRender::Begin(job) => {
                let cursor = Cursor::new(job.blocks, job.size);
                uploads.writing.push(Writing { job, cursor, waited: 0 });
            }
            ToRender::Cancel(image) => uploads.writing.retain(|writing| writing.job.image != image),
        }
    }

    let to_main = uploads.to_main.get_mut().unwrap_or_else(PoisonError::into_inner);
    let mut left = uploads.bytes_per_frame.get();
    let mut written = 0;
    uploads.writing.retain_mut(|writing| {
        let job = &writing.job;
        let Some(texture) = images.get(job.image) else {
            writing.waited += 1;
            if writing.waited > PATIENCE {
                let reason = format!("no texture on the chip after {PATIENCE} frames");
                let _ = to_main.send(FromRender::Refused(job.image, reason));
                return false;
            }
            return true;
        };
        for piece in pieces_for_frame(&mut writing.cursor, &mut left) {
            let region = piece.region(job.blocks, job.size);
            let (part, place) = &job.places[piece.level as usize];
            let bytes =
                &job.parts[*part][place.start + piece.bytes.start..place.start + piece.bytes.end];
            queue.write_texture(
                TexelCopyTextureInfo {
                    texture: &texture.texture,
                    mip_level: piece.level,
                    origin: Origin3d { x: 0, y: region.top, z: 0 },
                    aspect: TextureAspect::All,
                },
                bytes,
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(region.row_bytes),
                    rows_per_image: Some(piece.rows),
                },
                Extent3d { width: region.width, height: region.height, depth_or_array_layers: 1 },
            );
            written += bytes.len();
        }
        if writing.cursor.is_done() {
            let _ = to_main.send(FromRender::Whole(job.image));
            return false;
        }
        true
    });

    uploads.count.last_frame.store(written, Ordering::Relaxed);
    uploads.count.most_in_a_frame.fetch_max(written, Ordering::Relaxed);
    uploads.count.total.fetch_add(written, Ordering::Relaxed);
}
