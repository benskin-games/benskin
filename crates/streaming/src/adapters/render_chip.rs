//! [`Chip`] through Bevy's render world.
//!
//! A texture starts as an empty image, which Bevy turns into an empty texture on the chip. A
//! system of the render world then writes its bytes, at most a set number in each frame, and
//! says when the texture is whole. Only then does a material draw with it, so a frame never
//! shows a texture that is half sent.

mod link;
mod no_render_world;
mod uploads;

use std::{
    collections::BTreeMap,
    sync::{
        Mutex, PoisonError,
        mpsc::{Receiver, Sender},
    },
};

use bevy::{
    asset::{AssetId, Assets, Handle, RenderAssetUsages},
    image::Image,
    pbr::{Material, StandardMaterial},
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use link::Job;
pub use link::{FromRender, Link, ToRender, UploadCount, UploadLimit};
pub use no_render_world::{NoRenderWorld, answer_at_once, answer_whole};
pub use uploads::{Uploads, write_pieces};

use crate::{
    domain::{
        levels::{Blocks, level_count, place_levels},
        streams::TextureId,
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
