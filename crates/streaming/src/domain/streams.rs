//! The state of every streamed texture, and what to do next for each one.
//!
//! [`Streams`] is told what happened, with [`Streams::see`] and [`Streams::handle`]. Once a
//! frame, [`Streams::plan`] answers with [`Command`]s. It never does anything itself.

mod messages;

use std::collections::{BTreeMap, BTreeSet};

pub use messages::{Command, Event, Settings, TextureId};

use super::{
    budget::{Want, plan},
    choose::{SizePolicy, choose_size},
    levels::{Blocks, sizes},
};

/// Every streamed texture of one quality tier.
#[derive(Clone, Debug)]
pub struct Streams {
    settings: Settings,
    blocks: Blocks,
    textures: BTreeMap<TextureId, Texture>,
    waiting: Vec<Command>,
}

#[derive(Clone, Debug)]
struct Texture {
    largest: u32,
    /// How its files pack their texels.
    blocks: Blocks,
    /// The size drawn now. It is 0 until the smallest size is on the graphics chip.
    shown: u32,
    /// The most pixels the texture covered on screen since the last plan.
    pixels: f32,
    change: Option<Change>,
    /// Sizes whose files are loaded.
    loaded: BTreeSet<u32>,
    /// Sizes whose files are asked for and not loaded yet.
    asked: BTreeSet<u32>,
    /// Sizes that failed, and the time when each may be tried again.
    retry_at: BTreeMap<u32, f64>,
    /// Whether the smallest size failed, and has not reached the screen since.
    small_failed: bool,
}

/// A size on its way to the screen.
#[derive(Clone, Copy, Debug)]
struct Change {
    target: u32,
    uploading: bool,
}

impl Streams {
    /// Starts with no texture. `blocks` says how the files pack their texels,
    /// unless [`Streams::add_packed`] says otherwise for one texture.
    #[must_use]
    pub fn new(settings: Settings, blocks: Blocks) -> Self {
        Self { settings, blocks, textures: BTreeMap::new(), waiting: Vec::new() }
    }

    /// Adds a texture whose files go up to `largest` pixels. Adding it again changes nothing.
    pub fn add(&mut self, texture: TextureId, largest: u32) {
        self.add_packed(texture, largest, self.blocks);
    }

    /// Adds a texture as [`Streams::add`] does, with files that pack their texels as `blocks`.
    pub fn add_packed(&mut self, texture: TextureId, largest: u32, blocks: Blocks) {
        let largest = largest.max(self.settings.smallest);
        self.textures.entry(texture).or_insert_with(|| Texture {
            largest,
            blocks,
            shown: 0,
            pixels: 0.0,
            change: None,
            loaded: BTreeSet::new(),
            asked: BTreeSet::new(),
            retry_at: BTreeMap::new(),
            small_failed: false,
        });
    }

    /// Removes a texture. The next plan frees what it holds.
    pub fn remove(&mut self, texture: TextureId) {
        let Some(removed) = self.textures.remove(&texture) else {
            return;
        };
        self.waiting.push(Command::Remove { texture });
        let files = removed.loaded.union(&removed.asked);
        self.waiting.extend(files.map(|&size| Command::Forget { texture, size }));
    }

    /// Notes that a texture covers `pixels` on screen in this frame. The largest note of the
    /// frame counts, so a texture on several objects follows the closest one.
    pub fn see(&mut self, texture: TextureId, pixels: f32) {
        if let Some(texture) = self.textures.get_mut(&texture) {
            texture.pixels = texture.pixels.max(pixels);
        }
    }

    /// Takes in what happened outside. `now` is the time in seconds.
    pub fn handle(&mut self, event: Event, now: f64) {
        let retry_at = now + self.settings.retry_after;
        let smallest = self.settings.smallest;
        match event {
            Event::Loaded { texture, size } => {
                if let Some(state) = self.textures.get_mut(&texture)
                    && state.asked.remove(&size)
                {
                    state.loaded.insert(size);
                }
            }
            Event::LoadFailed { texture, size } => {
                if let Some(state) = self.textures.get_mut(&texture)
                    && state.asked.remove(&size)
                {
                    state.retry_at.insert(size, retry_at);
                    state.small_failed |= size == smallest;
                }
            }
            Event::Uploaded { texture, size } => {
                if let Some(state) = self.textures.get_mut(&texture)
                    && state.is_uploading(size)
                {
                    state.change = None;
                    state.shown = size;
                    state.small_failed = false;
                    self.waiting.push(Command::Show { texture, size });
                }
            }
            Event::UploadFailed { texture, size } => {
                if let Some(state) = self.textures.get_mut(&texture)
                    && state.is_uploading(size)
                {
                    state.change = None;
                    state.retry_at.insert(size, retry_at);
                    state.small_failed |= size == smallest;
                }
            }
        }
    }

    /// Returns what to do in this frame, in order, and forgets the pixels seen. `now` is the
    /// time in seconds.
    pub fn plan(&mut self, now: f64) -> Vec<Command> {
        let mut commands = core::mem::take(&mut self.waiting);
        for texture in self.textures.values_mut() {
            texture.retry_at.retain(|_, at| *at > now);
        }

        let granted = self.granted();
        let mut order: Vec<(TextureId, u32)> = self.textures.keys().copied().zip(granted).collect();
        // Textures that shrink go first, so that their memory is free for the others. Then the
        // textures that cover the most pixels.
        order.sort_by(|(left, left_size), (right, right_size)| {
            let (left_state, right_state) = (&self.textures[left], &self.textures[right]);
            let grows = |state: &Texture, size: u32| size >= state.shown;
            grows(left_state, *left_size)
                .cmp(&grows(right_state, *right_size))
                .then(right_state.pixels.total_cmp(&left_state.pixels))
                .then(left.cmp(right))
        });
        for (texture, size) in order {
            if self.shown(texture) == 0 {
                self.start(texture, &mut commands);
            } else {
                self.follow(texture, size, &mut commands);
            }
        }

        for texture in self.textures.values_mut() {
            texture.pixels = 0.0;
        }
        commands
    }

    /// The size each texture may have, in the order of their names: what it needs on screen,
    /// cut down where the memory budget is short.
    fn granted(&self) -> Vec<u32> {
        let Settings { smallest, texels_per_pixel, shrink_margin, .. } = self.settings;
        let wants: Vec<Want> = self
            .textures
            .values()
            .map(|texture| {
                // A failed file stops growth over it. It does not take away what is shown.
                let reach = texture.cap(smallest);
                let largest = reach.max(texture.shown.min(texture.largest));
                let policy = SizePolicy { smallest, largest, texels_per_pixel, shrink_margin };
                let aim = texture.change.map_or(texture.shown, |change| change.target);
                let wanted = match choose_size(aim, texture.pixels, &policy) {
                    _ if texture.shown == 0 => smallest,
                    // A size that needs a failed file cannot be made now.
                    wanted if wanted > reach => texture.shown,
                    wanted => wanted,
                };
                Want { current: texture.shown.max(smallest), wanted, pixels: texture.pixels }
            })
            .collect();
        // A texture that changes holds two sizes for a moment. Room is kept for the largest
        // such pair, so that one change at a time always fits.
        let spare = self
            .textures
            .values()
            .filter(|texture| texture.largest / 2 > smallest)
            .map(|texture| texture.blocks.chain_bytes(texture.largest / 2))
            .max()
            .unwrap_or(0);
        let packed: Vec<Blocks> = self.textures.values().map(|texture| texture.blocks).collect();
        let bytes = |index: usize, size: u32| {
            let always = packed[index].chain_bytes(smallest);
            if size <= smallest { always } else { always + packed[index].chain_bytes(size) }
        };
        plan(&wants, smallest, self.settings.memory_budget.saturating_sub(spare), bytes)
    }

    /// Brings the smallest size of a new texture to the screen.
    fn start(&mut self, id: TextureId, commands: &mut Vec<Command>) {
        let smallest = self.settings.smallest;
        let Some(texture) = self.textures.get_mut(&id) else {
            return;
        };
        if texture.retry_at.contains_key(&smallest) {
            if texture.change.is_some_and(|change| !change.uploading) {
                texture.change = None;
            }
            return;
        }
        let change = texture.change.get_or_insert(Change { target: smallest, uploading: false });
        if change.uploading {
            return;
        }
        if texture.loaded.contains(&smallest) {
            change.uploading = true;
            commands.push(Command::Upload { texture: id, size: smallest });
        } else if texture.asked.insert(smallest) {
            commands.push(Command::Load { texture: id, size: smallest });
        }
    }

    /// Moves a texture towards the size it was granted.
    fn follow(&mut self, id: TextureId, granted: u32, commands: &mut Vec<Command>) {
        let smallest = self.settings.smallest;
        let budget = self.settings.memory_budget;
        let memory = self.memory();
        let Some(texture) = self.textures.get_mut(&id) else {
            return;
        };
        let blocks = texture.blocks;
        let bytes = |size: u32| blocks.chain_bytes(size);
        let shown = texture.shown;
        // When memory is short, the plan may grant a size that needs a failed file. The
        // largest size that can be made takes its place.
        let reach = texture.cap(smallest);
        let granted = if granted > reach && granted != shown { reach } else { granted };

        match texture.change {
            Some(Change { uploading: true, .. }) => return,
            // Nothing to change any more, or a fall to the smallest size, which needs no file.
            Some(_) if granted == shown || granted <= smallest => {
                texture.forget_over(smallest, id, commands);
                texture.change = None;
            }
            Some(Change { target, .. }) if granted != target => {
                let fits = memory - bytes(target) + bytes(granted) <= budget;
                if granted < target || fits {
                    texture.forget_over(granted, id, commands);
                    texture.change = Some(Change { target: granted, uploading: false });
                }
            }
            _ => {}
        }

        if texture.change.is_none() && granted != shown {
            let fits = memory + bytes(granted) <= budget;
            if granted > smallest && fits {
                texture.change = Some(Change { target: granted, uploading: false });
            } else if granted < shown {
                texture.shown = smallest;
                commands.push(Command::Show { texture: id, size: smallest });
            }
        }

        let Some(change) = &mut texture.change else {
            return;
        };
        let needed = || sizes(smallest.saturating_mul(2), change.target);
        for size in needed() {
            if !texture.loaded.contains(&size) && texture.asked.insert(size) {
                commands.push(Command::Load { texture: id, size });
            }
        }
        if needed().all(|size| texture.loaded.contains(&size)) {
            change.uploading = true;
            commands.push(Command::Upload { texture: id, size: change.target });
            for size in needed() {
                texture.loaded.remove(&size);
                commands.push(Command::Forget { texture: id, size });
            }
        }
    }

    /// The size a texture is drawn with, in pixels. It is 0 before its smallest size is on the
    /// graphics chip, and for a texture that was never added.
    #[must_use]
    pub fn shown(&self, texture: TextureId) -> u32 {
        self.textures.get(&texture).map_or(0, |texture| texture.shown)
    }

    /// Whether nothing is left to wait for before the first frame: every texture has at least
    /// its smallest size on the graphics chip, or failed to load it. A texture that failed has
    /// [`Streams::shown`] at 0, and is tried again later.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.textures.values().all(|texture| texture.shown > 0 || texture.small_failed)
    }

    /// The bytes that textures take on the graphics chip, with those on their way to it.
    #[must_use]
    pub fn memory(&self) -> usize {
        let smallest = self.settings.smallest;
        self.textures
            .values()
            .map(|texture| {
                let bytes = |size: u32| texture.blocks.chain_bytes(size);
                let over = |size: u32| if size > smallest { bytes(size) } else { 0 };
                let target = texture.change.map_or(0, |change| change.target);
                let always =
                    if texture.shown > 0 || texture.change.is_some() { bytes(smallest) } else { 0 };
                always + over(texture.shown) + over(target)
            })
            .sum()
    }

    /// Follows other limits from the next plan on. A texture that no longer fits shrinks then.
    /// The smallest size stays as it was, because every texture already holds it.
    pub fn set_settings(&mut self, settings: Settings) {
        self.settings = Settings { smallest: self.settings.smallest, ..settings };
    }

    /// The settings these textures follow.
    #[must_use]
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// How the files pack their texels, unless a texture was added with its own way.
    #[must_use]
    pub fn blocks(&self) -> Blocks {
        self.blocks
    }
}

impl Texture {
    /// The largest size that may be asked for now: under the smallest size that failed.
    fn cap(&self, smallest: u32) -> u32 {
        let failed = self.retry_at.keys().next().map_or(u32::MAX, |&size| size / 2);
        self.largest.min(failed).max(smallest)
    }

    fn is_uploading(&self, size: u32) -> bool {
        self.change.is_some_and(|change| change.uploading && change.target == size)
    }

    /// Forgets every file over `size`, loaded or asked for.
    fn forget_over(&mut self, size: u32, id: TextureId, commands: &mut Vec<Command>) {
        let files: Vec<u32> =
            self.loaded.union(&self.asked).copied().filter(|&file| file > size).collect();
        for file in files {
            self.loaded.remove(&file);
            self.asked.remove(&file);
            commands.push(Command::Forget { texture: id, size: file });
        }
    }
}

#[cfg(test)]
mod tests;
