//! What the main world and the render world tell each other.

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
    mpsc::{Receiver, Sender, channel},
};

use bevy::{asset::AssetId, image::Image};

use crate::{
    domain::levels::{Blocks, Place},
    ports::FileBytes,
};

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
    pub(super) image: AssetId<Image>,
    pub(super) size: u32,
    pub(super) blocks: Blocks,
    pub(super) parts: Vec<FileBytes>,
    pub(super) places: Vec<Place>,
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

/// The most bytes written in one frame, shared by the two worlds. It may change at any moment.
#[derive(Clone, Debug)]
pub struct UploadLimit(Arc<AtomicUsize>);

impl UploadLimit {
    /// A limit of `bytes` in a frame.
    #[must_use]
    pub fn new(bytes: usize) -> Self {
        Self(Arc::new(AtomicUsize::new(bytes)))
    }

    /// The most bytes in a frame.
    #[must_use]
    pub fn get(&self) -> usize {
        self.0.load(Ordering::Relaxed)
    }

    /// Changes the limit, from the next frame on.
    pub fn set(&self, bytes: usize) {
        self.0.store(bytes, Ordering::Relaxed);
    }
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
