//! [`Chip`] through Bevy's render world.
//!
//! A texture starts as an empty image, which Bevy turns into an empty texture on the chip. A
//! system of the render world then writes its bytes, at most a set number in each frame, and
//! says when the texture is whole. Only then does a material draw with it, so a frame never
//! shows a texture that is half sent.

use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicUsize, Ordering},
        mpsc::{Receiver, Sender, channel},
    },
};

use bevy::{
    asset::{AssetId, Assets, Handle, RenderAssetUsages},
    ecs::{
        resource::Resource,
        system::{Res, ResMut},
    },
    image::Image,
    pbr::{Material, StandardMaterial},
    render::{
        render_asset::RenderAssets,
        render_resource::{
            Extent3d, Origin3d, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect,
            TextureDimension, TextureFormat,
        },
        renderer::RenderQueue,
        texture::GpuImage,
    },
};

use crate::{
    domain::{
        levels::{Blocks, Place, level_count, place_levels},
        streams::TextureId,
        upload::{Cursor, pieces_for_frame},
    },
    ports::{Chip, ChipError, ChipResult, FileBytes},
};

/// A material that can draw with a streamed texture.
pub trait TextureSlot: Material {
    /// The image the material draws with now, if it has one.
    fn streamed(&self) -> Option<&Handle<Image>>;

    /// Draws with `image` from now on.
    fn set_streamed(&mut self, image: Handle<Image>);
}

impl TextureSlot for StandardMaterial {
    fn streamed(&self) -> Option<&Handle<Image>> {
        self.base_color_texture.as_ref()
    }

    fn set_streamed(&mut self, image: Handle<Image>) {
        self.base_color_texture = Some(image);
    }
}

/// What the main world tells the render world.
#[derive(Debug)]
pub enum ToRender {
    /// Write these bytes into the texture of this image.
    Begin(Job),
    /// Stop writing into the texture of this image.
    Cancel(AssetId<Image>),
}

/// One texture to write.
#[derive(Debug)]
pub struct Job {
    image: AssetId<Image>,
    size: u32,
    blocks: Blocks,
    parts: Vec<FileBytes>,
    places: Vec<Place>,
}

/// What the render world tells the main world.
#[derive(Debug)]
pub enum FromRender {
    /// Every byte of the texture of this image is written.
    Whole(AssetId<Image>),
    /// The texture of this image never appeared on the chip.
    Refused(AssetId<Image>, String),
}

/// How many bytes went to the chip, shared by the two worlds for reports.
#[derive(Clone, Debug, Default)]
pub struct UploadCount {
    /// Bytes written in the last frame.
    pub last_frame: Arc<AtomicUsize>,
    /// The most bytes written in one frame.
    pub most_in_a_frame: Arc<AtomicUsize>,
    /// Bytes written since the start.
    pub total: Arc<AtomicUsize>,
}

/// The two ends of the link between the worlds.
pub struct Link {
    /// The end for the main world.
    pub main: (Sender<ToRender>, Receiver<FromRender>),
    /// The end for the render world.
    pub render: (Receiver<ToRender>, Sender<FromRender>),
}

impl Link {
    /// A new link.
    #[must_use]
    pub fn new() -> Self {
        let (to_render, from_main) = channel();
        let (to_main, from_render) = channel();
        Self { main: (to_render, from_render), render: (from_main, to_main) }
    }
}

impl Default for Link {
    fn default() -> Self {
        Self::new()
    }
}

/// What the adapter remembers between two frames, in the main world.
pub struct RenderChipState {
    blocks: Blocks,
    format: TextureFormat,
    smallest: u32,
    /// The textures of another format, each with how it packs its texels.
    others: BTreeMap<TextureId, (Blocks, TextureFormat)>,
    textures: BTreeMap<TextureId, Held>,
    to_render: Sender<ToRender>,
    from_render: Mutex<Receiver<FromRender>>,
}

/// The images of one texture. An image that is dropped frees its texture on the chip.
#[derive(Default)]
struct Held {
    small: Option<Handle<Image>>,
    shown: Option<(u32, Handle<Image>)>,
    coming: Option<Coming>,
}

struct Coming {
    size: u32,
    image: Handle<Image>,
    whole: bool,
}

impl RenderChipState {
    /// A chip for textures of `format`, packed as `blocks`, with `smallest` as the size that
    /// is never freed. `link` is the main end of a [`Link`].
    #[must_use]
    pub fn new(
        blocks: Blocks,
        format: TextureFormat,
        smallest: u32,
        link: (Sender<ToRender>, Receiver<FromRender>),
    ) -> Self {
        Self {
            blocks,
            format,
            smallest,
            others: BTreeMap::new(),
            textures: BTreeMap::new(),
            to_render: link.0,
            from_render: Mutex::new(link.1),
        }
    }

    /// Says that a texture is of `format`, packed as `blocks`, and not as the others.
    pub fn pack(&mut self, texture: TextureId, blocks: Blocks, format: TextureFormat) {
        self.others.insert(texture, (blocks, format));
    }

    fn packing(&self, texture: TextureId) -> (Blocks, TextureFormat) {
        self.others.get(&texture).copied().unwrap_or((self.blocks, self.format))
    }

    /// The image a texture is drawn with now, if any.
    #[must_use]
    pub fn image(&self, texture: TextureId) -> Option<Handle<Image>> {
        self.textures.get(&texture)?.shown.as_ref().map(|(_, image)| image.clone())
    }

    fn tell(&self, message: ToRender) {
        // The render world is gone only when the game closes.
        let _ = self.to_render.send(message);
    }
}

/// [`Chip`] for one frame: the state, with the images and the materials of that frame.
pub struct RenderChip<'frame, M: TextureSlot> {
    /// What the adapter remembers.
    pub state: &'frame mut RenderChipState,
    /// Bevy's images.
    pub images: &'frame mut Assets<Image>,
    /// Bevy's materials of one kind.
    pub materials: &'frame mut Assets<M>,
    /// The materials that draw with each texture.
    pub users: &'frame BTreeMap<TextureId, Vec<AssetId<M>>>,
}

impl<M: TextureSlot> Chip for RenderChip<'_, M> {
    fn begin(
        &mut self,
        texture: TextureId,
        size: u32,
        parts: Vec<FileBytes>,
    ) -> Result<(), ChipError> {
        let (blocks, format) = self.state.packing(texture);
        let lengths: Vec<usize> = parts.iter().map(|part| part.len()).collect();
        let places = place_levels(blocks, size, self.state.smallest, &lengths)?;

        let mut image = Image::new_uninit(
            Extent3d { width: size, height: size, depth_or_array_layers: 1 },
            TextureDimension::D2,
            format,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.texture_descriptor.mip_level_count = level_count(size);
        let image = self.images.add(image);

        self.state.tell(ToRender::Begin(Job { image: image.id(), size, blocks, parts, places }));
        let held = self.state.textures.entry(texture).or_default();
        let replaced = held.coming.replace(Coming { size, image, whole: false });
        if let Some(replaced) = replaced {
            self.state.tell(ToRender::Cancel(replaced.image.id()));
        }
        Ok(())
    }

    fn poll(&mut self) -> Vec<ChipResult> {
        let from_render = self.state.from_render.get_mut().unwrap_or_else(PoisonError::into_inner);
        let messages: Vec<FromRender> = from_render.try_iter().collect();
        let mut ended = Vec::new();
        for message in messages {
            let (image, result) = match message {
                FromRender::Whole(image) => (image, Ok(())),
                FromRender::Refused(image, reason) => (image, Err(ChipError::Refused(reason))),
            };
            for (&texture, held) in &mut self.state.textures {
                let Some(coming) = held.coming.as_mut().filter(|coming| coming.image.id() == image)
                else {
                    continue;
                };
                let size = coming.size;
                if result.is_ok() {
                    coming.whole = true;
                } else {
                    held.coming = None;
                }
                ended.push(ChipResult { texture, size, result: result.clone() });
            }
        }
        ended
    }

    fn show(&mut self, texture: TextureId, size: u32) -> Result<(), ChipError> {
        let smallest = self.state.smallest;
        let held = self.state.textures.get_mut(&texture).ok_or(ChipError::NotReady { size })?;
        let image = match held.coming.take() {
            Some(coming) if coming.whole && coming.size == size => {
                if size == smallest {
                    held.small = Some(coming.image.clone());
                }
                coming.image
            }
            coming => {
                held.coming = coming;
                held.small
                    .clone()
                    .filter(|_| size == smallest)
                    .ok_or(ChipError::NotReady { size })?
            }
        };
        for &material in self.users.get(&texture).into_iter().flatten() {
            if let Some(mut material) = self.materials.get_mut(material) {
                material.set_streamed(image.clone());
            }
        }
        held.shown = Some((size, image));
        Ok(())
    }

    fn remove(&mut self, texture: TextureId) {
        if let Some(coming) = self.state.textures.remove(&texture).and_then(|held| held.coming) {
            self.state.tell(ToRender::Cancel(coming.image.id()));
        }
    }

    fn memory(&self) -> usize {
        let state = &*self.state;
        state
            .textures
            .iter()
            .map(|(&texture, held)| {
                let (blocks, _) = state.packing(texture);
                let over =
                    |size: u32| if size > state.smallest { blocks.chain_bytes(size) } else { 0 };
                let coming = held.coming.as_ref().map_or(0, |coming| coming.size);
                let small = held.small.is_some() || coming == state.smallest;
                usize::from(small) * blocks.chain_bytes(state.smallest)
                    + over(held.shown.as_ref().map_or(0, |(size, _)| *size))
                    + over(coming)
            })
            .sum()
    }
}

/// Frames a texture may wait for Bevy to make it on the chip before it counts as refused.
const PATIENCE: u32 = 600;

/// The render world's end of the adapter: the textures being written.
#[derive(Resource)]
pub struct Uploads {
    from_main: Mutex<Receiver<ToRender>>,
    to_main: Mutex<Sender<FromRender>>,
    /// The most bytes written in one frame. A piece is at least one row of blocks, so a frame
    /// may pass this by one row.
    pub bytes_per_frame: usize,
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
        bytes_per_frame: usize,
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
    let mut left = uploads.bytes_per_frame;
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

/// Stands in for the render world when there is none, as in a test without a graphics chip:
/// every texture is whole at once.
#[derive(Resource)]
pub struct NoRenderWorld {
    from_main: Mutex<Receiver<ToRender>>,
    to_main: Mutex<Sender<FromRender>>,
}

impl NoRenderWorld {
    /// `link` is the render end of a [`Link`].
    #[must_use]
    pub fn new(link: (Receiver<ToRender>, Sender<FromRender>)) -> Self {
        Self { from_main: Mutex::new(link.0), to_main: Mutex::new(link.1) }
    }

    /// Gives the link back, for a render world that arrived later.
    #[must_use]
    pub fn into_link(self) -> (Receiver<ToRender>, Sender<FromRender>) {
        let from_main = self.from_main.into_inner().unwrap_or_else(PoisonError::into_inner);
        let to_main = self.to_main.into_inner().unwrap_or_else(PoisonError::into_inner);
        (from_main, to_main)
    }
}

/// Answers every texture as whole, while no render world has taken the link.
pub fn answer_at_once(world: Option<ResMut<NoRenderWorld>>) {
    let Some(mut world) = world else {
        return;
    };
    let world = &mut *world;
    let from_main = world.from_main.get_mut().unwrap_or_else(PoisonError::into_inner);
    let to_main = world.to_main.get_mut().unwrap_or_else(PoisonError::into_inner);
    answer_whole(from_main, to_main);
}

/// Answers every texture that waits on the render end of a [`Link`] as whole.
pub fn answer_whole(from_main: &Receiver<ToRender>, to_main: &Sender<FromRender>) {
    for message in from_main.try_iter() {
        if let ToRender::Begin(job) = message {
            let _ = to_main.send(FromRender::Whole(job.image));
        }
    }
}
