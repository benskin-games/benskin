//! The state of every streamed texture, and what to do next for each one.
//!
//! [`Streams`] is told what happened, with [`Streams::see`] and [`Streams::handle`]. Once a
//! frame, [`Streams::plan`] answers with [`Command`]s. It never does anything itself.

use std::collections::{BTreeMap, BTreeSet};

use super::{
    budget::{Want, plan},
    choose::{SizePolicy, choose_size},
    levels::{Blocks, sizes},
};

/// The name of one streamed texture. The caller chooses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TextureId(pub u32);

/// The limits of one quality tier.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// The size that is always loaded, in pixels.
    pub smallest: u32,
    /// The most bytes that textures may take on the graphics chip, at any moment.
    pub memory_budget: usize,
    /// Texels wanted for each pixel on screen. 1.0 is sharp, and a lower value saves memory.
    pub texels_per_pixel: f32,
    /// How far the need must fall under a size's lower limit before the texture shrinks.
    pub shrink_margin: f32,
    /// Seconds before a size that failed to load is tried again.
    pub retry_after: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            smallest: 64,
            memory_budget: 64 * 1024 * 1024,
            texels_per_pixel: 1.0,
            shrink_margin: 0.25,
            retry_after: 30.0,
        }
    }
}

/// What must be done for one texture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Load the file of one size, in the background.
    Load {
        /// The texture.
        texture: TextureId,
        /// The size of the file, in pixels.
        size: u32,
    },
    /// Drop the bytes of one size, loaded or still loading.
    Forget {
        /// The texture.
        texture: TextureId,
        /// The size of the file, in pixels.
        size: u32,
    },
    /// Send a texture of this size to the graphics chip, from the files that are loaded.
    Upload {
        /// The texture.
        texture: TextureId,
        /// The size of the texture, in pixels.
        size: u32,
    },
    /// Free everything the texture has on the graphics chip, with what is on its way to it.
    Remove {
        /// The texture.
        texture: TextureId,
    },
    /// Draw with the texture of this size, which is on the graphics chip, and free the one
    /// drawn before unless it is the smallest.
    Show {
        /// The texture.
        texture: TextureId,
        /// The size to draw with, in pixels.
        size: u32,
    },
}

/// What happened outside since the last plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The file of one size is loaded.
    Loaded {
        /// The texture.
        texture: TextureId,
        /// The size of the file, in pixels.
        size: u32,
    },
    /// The file of one size cannot be loaded.
    LoadFailed {
        /// The texture.
        texture: TextureId,
        /// The size of the file, in pixels.
        size: u32,
    },
    /// The texture of this size is whole on the graphics chip.
    Uploaded {
        /// The texture.
        texture: TextureId,
        /// The size of the texture, in pixels.
        size: u32,
    },
    /// The graphics chip refused the texture of this size.
    UploadFailed {
        /// The texture.
        texture: TextureId,
        /// The size of the texture, in pixels.
        size: u32,
    },
}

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
mod tests {
    use super::*;

    const A: TextureId = TextureId(1);
    const B: TextureId = TextureId(2);
    const MB: usize = 1024 * 1024;

    fn load(texture: TextureId, size: u32) -> Command {
        Command::Load { texture, size }
    }
    fn forget(texture: TextureId, size: u32) -> Command {
        Command::Forget { texture, size }
    }
    fn upload(texture: TextureId, size: u32) -> Command {
        Command::Upload { texture, size }
    }
    fn show(texture: TextureId, size: u32) -> Command {
        Command::Show { texture, size }
    }
    fn loaded(texture: TextureId, size: u32) -> Event {
        Event::Loaded { texture, size }
    }
    fn uploaded(texture: TextureId, size: u32) -> Event {
        Event::Uploaded { texture, size }
    }

    fn streams(memory_budget: usize) -> Streams {
        Streams::new(Settings { memory_budget, ..Settings::default() }, Blocks::BC7)
    }

    fn chain(size: u32) -> usize {
        Blocks::BC7.chain_bytes(size)
    }

    /// Plans with the same need for every texture given, and answers every command with
    /// success, until nothing is left to do.
    fn settle(streams: &mut Streams, needs: &[(TextureId, f32)], now: f64) -> Vec<Command> {
        let mut all = Vec::new();
        for round in 0.. {
            for &(texture, pixels) in needs {
                streams.see(texture, pixels);
            }
            let commands = streams.plan(now);
            if commands.is_empty() {
                break;
            }
            assert!(round < 40, "the textures never settle: {commands:?}");
            for &command in &commands {
                match command {
                    Command::Load { texture, size } => streams.handle(loaded(texture, size), now),
                    Command::Upload { texture, size } => {
                        streams.handle(uploaded(texture, size), now)
                    }
                    _ => {}
                }
            }
            all.extend(commands);
        }
        all
    }

    /// One texture with its smallest size on screen.
    fn ready(memory_budget: usize, largest: u32) -> Streams {
        let mut streams = streams(memory_budget);
        streams.add(A, largest);
        settle(&mut streams, &[], 0.0);
        streams
    }

    mod smallest_size {
        use super::*;

        #[test]
        fn new_texture_asks_for_its_smallest_size() {
            let mut streams = streams(64 * MB);
            streams.add(A, 512);
            assert_eq!(streams.plan(0.0), [load(A, 64)]);
        }

        #[test]
        fn smallest_size_is_asked_for_once() {
            let mut streams = streams(64 * MB);
            streams.add(A, 512);
            streams.plan(0.0);
            assert_eq!(streams.plan(0.1), []);
        }

        #[test]
        fn smallest_size_goes_to_the_chip_once_loaded() {
            let mut streams = streams(64 * MB);
            streams.add(A, 512);
            streams.plan(0.0);
            streams.handle(loaded(A, 64), 0.1);
            assert_eq!(streams.plan(0.1), [upload(A, 64)]);
        }

        #[test]
        fn smallest_size_is_shown_once_on_the_chip() {
            let mut streams = streams(64 * MB);
            streams.add(A, 512);
            streams.plan(0.0);
            streams.handle(loaded(A, 64), 0.1);
            streams.plan(0.1);
            streams.handle(uploaded(A, 64), 0.2);
            assert_eq!(streams.plan(0.2), [show(A, 64)]);
        }

        #[test]
        fn nothing_is_shown_before_the_smallest_size_is_on_the_chip() {
            let mut streams = streams(64 * MB);
            streams.add(A, 512);
            streams.plan(0.0);
            assert_eq!(streams.shown(A), 0);
        }

        #[test]
        fn nothing_bigger_is_asked_for_before_the_smallest_size_is_shown() {
            let mut streams = streams(64 * MB);
            streams.add(A, 512);
            streams.see(A, 400.0);
            assert_eq!(streams.plan(0.0), [load(A, 64)]);
        }

        #[test]
        fn smallest_size_is_never_forgotten() {
            let mut streams = ready(64 * MB, 512);
            let commands = settle(&mut streams, &[(A, 400.0)], 1.0);
            assert!(!commands.contains(&forget(A, 64)), "{commands:?}");
        }

        #[test]
        fn smallest_size_that_fails_is_asked_for_again_after_the_wait() {
            let mut streams = streams(64 * MB);
            streams.add(A, 512);
            streams.plan(0.0);
            streams.handle(Event::LoadFailed { texture: A, size: 64 }, 0.0);
            assert_eq!((streams.plan(29.0), streams.plan(31.0)), (vec![], vec![load(A, 64)]));
        }

        #[test]
        fn textures_are_ready_when_a_smallest_size_cannot_load() {
            let mut streams = streams(64 * MB);
            streams.add(A, 512);
            streams.add(B, 512);
            streams.plan(0.0);
            streams.handle(Event::LoadFailed { texture: B, size: 64 }, 0.0);
            streams.handle(loaded(A, 64), 0.0);
            streams.plan(0.1);
            streams.handle(uploaded(A, 64), 0.1);
            streams.plan(0.2);
            assert_eq!((streams.is_ready(), streams.shown(B)), (true, 0));
        }

        #[test]
        fn textures_stay_ready_while_a_failed_smallest_size_is_tried_again() {
            let mut streams = streams(64 * MB);
            streams.add(A, 512);
            streams.plan(0.0);
            streams.handle(Event::LoadFailed { texture: A, size: 64 }, 0.0);
            streams.plan(31.0);
            assert!(streams.is_ready());
        }

        #[test]
        fn textures_are_ready_when_each_shows_its_smallest_size() {
            let mut streams = streams(64 * MB);
            streams.add(A, 512);
            streams.add(B, 512);
            let before = streams.is_ready();
            settle(&mut streams, &[], 0.0);
            assert_eq!((before, streams.is_ready()), (false, true));
        }
    }

    mod growing {
        use super::*;

        #[test]
        fn close_texture_asks_for_every_size_it_lacks() {
            let mut streams = ready(64 * MB, 2048);
            streams.see(A, 400.0);
            assert_eq!(streams.plan(1.0), [load(A, 128), load(A, 256), load(A, 512)]);
        }

        #[test]
        fn texture_never_asks_for_more_than_its_largest_size() {
            let mut streams = ready(64 * MB, 256);
            streams.see(A, 4000.0);
            assert_eq!(streams.plan(1.0), [load(A, 128), load(A, 256)]);
        }

        #[test]
        fn nothing_goes_to_the_chip_while_a_size_is_missing() {
            let mut streams = ready(64 * MB, 2048);
            streams.see(A, 400.0);
            streams.plan(1.0);
            streams.handle(loaded(A, 128), 1.1);
            streams.handle(loaded(A, 512), 1.1);
            streams.see(A, 400.0);
            assert_eq!(streams.plan(1.1), []);
        }

        #[test]
        fn texture_goes_to_the_chip_when_every_size_is_loaded() {
            let mut streams = ready(64 * MB, 2048);
            streams.see(A, 400.0);
            streams.plan(1.0);
            for size in [128, 256, 512] {
                streams.handle(loaded(A, size), 1.1);
            }
            streams.see(A, 400.0);
            assert_eq!(streams.plan(1.1).first(), Some(&upload(A, 512)));
        }

        #[test]
        fn files_are_forgotten_once_the_chip_has_them() {
            let mut streams = ready(64 * MB, 2048);
            let commands = settle(&mut streams, &[(A, 400.0)], 1.0);
            let after_upload: Vec<Command> =
                commands.into_iter().skip_while(|&command| command != upload(A, 512)).collect();
            assert_eq!(
                after_upload,
                [upload(A, 512), forget(A, 128), forget(A, 256), forget(A, 512), show(A, 512)]
            );
        }

        #[test]
        fn small_size_stays_on_screen_until_the_big_one_is_on_the_chip() {
            let mut streams = ready(64 * MB, 2048);
            streams.see(A, 400.0);
            streams.plan(1.0);
            for size in [128, 256, 512] {
                streams.handle(loaded(A, size), 1.1);
            }
            streams.see(A, 400.0);
            streams.plan(1.1);
            assert_eq!(streams.shown(A), 64);
        }

        #[test]
        fn big_size_is_on_screen_once_on_the_chip() {
            let mut streams = ready(64 * MB, 2048);
            settle(&mut streams, &[(A, 400.0)], 1.0);
            assert_eq!(streams.shown(A), 512);
        }

        #[test]
        fn need_that_rises_while_loading_asks_only_for_what_is_new() {
            let mut streams = ready(64 * MB, 2048);
            streams.see(A, 200.0);
            streams.plan(1.0);
            streams.see(A, 900.0);
            assert_eq!(streams.plan(1.1), [load(A, 512), load(A, 1024)]);
        }

        #[test]
        fn need_that_falls_while_loading_forgets_what_is_too_big() {
            let mut streams = ready(64 * MB, 2048);
            streams.see(A, 900.0);
            streams.plan(1.0);
            streams.see(A, 80.0);
            assert_eq!(streams.plan(1.1), [forget(A, 256), forget(A, 512), forget(A, 1024)]);
        }

        #[test]
        fn need_that_goes_away_while_loading_forgets_everything_bigger() {
            let mut streams = ready(64 * MB, 2048);
            streams.see(A, 200.0);
            streams.plan(1.0);
            assert_eq!(streams.plan(1.1), [forget(A, 128), forget(A, 256)]);
        }

        #[test]
        fn texture_on_its_way_to_the_chip_is_not_changed() {
            let mut streams = ready(64 * MB, 2048);
            streams.see(A, 200.0);
            streams.plan(1.0);
            streams.handle(loaded(A, 128), 1.1);
            streams.handle(loaded(A, 256), 1.1);
            streams.see(A, 200.0);
            streams.plan(1.1);
            streams.see(A, 900.0);
            assert_eq!(streams.plan(1.2), []);
        }

        #[test]
        fn next_size_follows_once_the_first_is_shown() {
            let mut streams = ready(64 * MB, 2048);
            settle(&mut streams, &[(A, 200.0)], 1.0);
            streams.see(A, 900.0);
            assert_eq!(
                streams.plan(2.0),
                [load(A, 128), load(A, 256), load(A, 512), load(A, 1024)]
            );
        }

        #[test]
        fn largest_note_of_the_frame_counts() {
            let mut streams = ready(64 * MB, 2048);
            streams.see(A, 400.0);
            streams.see(A, 100.0);
            assert_eq!(streams.plan(1.0).last(), Some(&load(A, 512)));
        }

        #[test]
        fn need_is_forgotten_after_each_plan() {
            let mut streams = ready(64 * MB, 2048);
            settle(&mut streams, &[(A, 400.0)], 1.0);
            assert_eq!(streams.plan(2.0), [show(A, 64)]);
        }
    }

    mod shrinking {
        use super::*;

        #[test]
        fn far_texture_goes_back_to_its_smallest_size_at_once() {
            let mut streams = ready(64 * MB, 2048);
            settle(&mut streams, &[(A, 900.0)], 1.0);
            streams.see(A, 20.0);
            assert_eq!(streams.plan(2.0), [show(A, 64)]);
        }

        #[test]
        fn memory_comes_back_when_the_texture_is_far() {
            let mut streams = ready(64 * MB, 2048);
            settle(&mut streams, &[(A, 900.0)], 1.0);
            settle(&mut streams, &[(A, 20.0)], 2.0);
            assert_eq!(streams.memory(), chain(64));
        }

        #[test]
        fn texture_that_moves_away_a_little_loads_a_middle_size() {
            let mut streams = ready(64 * MB, 2048);
            settle(&mut streams, &[(A, 900.0)], 1.0);
            streams.see(A, 150.0);
            assert_eq!(streams.plan(2.0), [load(A, 128), load(A, 256)]);
        }

        #[test]
        fn texture_that_moves_away_a_little_ends_at_the_middle_size() {
            let mut streams = ready(64 * MB, 2048);
            settle(&mut streams, &[(A, 900.0)], 1.0);
            settle(&mut streams, &[(A, 300.0)], 2.0);
            assert_eq!(streams.shown(A), 512);
        }

        #[test]
        fn memory_of_the_big_size_comes_back_at_the_middle_size() {
            let mut streams = ready(64 * MB, 2048);
            settle(&mut streams, &[(A, 900.0)], 1.0);
            settle(&mut streams, &[(A, 300.0)], 2.0);
            assert_eq!(streams.memory(), chain(64) + chain(512));
        }

        #[test]
        fn need_that_does_not_change_sends_nothing_more() {
            let mut streams = ready(64 * MB, 2048);
            settle(&mut streams, &[(A, 900.0)], 1.0);
            settle(&mut streams, &[(A, 300.0)], 2.0);
            streams.see(A, 300.0);
            assert_eq!(streams.plan(3.0), []);
        }

        #[test]
        fn shrinking_texture_frees_room_for_a_growing_one_in_the_same_plan() {
            // Room for one texture at 2048 px, and for one change.
            let mut streams = streams(2 * chain(64) + chain(2048) + chain(1024));
            streams.add(A, 2048);
            streams.add(B, 2048);
            settle(&mut streams, &[(A, 1900.0)], 1.0);
            streams.see(A, 10.0);
            streams.see(B, 1900.0);
            let commands = streams.plan(2.0);
            assert!(commands.contains(&load(B, 128)), "{commands:?}");
        }

        #[test]
        fn big_size_stays_on_screen_until_the_middle_size_is_on_the_chip() {
            let mut streams = ready(64 * MB, 2048);
            settle(&mut streams, &[(A, 900.0)], 1.0);
            streams.see(A, 150.0);
            streams.plan(2.0);
            assert_eq!(streams.shown(A), 1024);
        }

        /// Room is kept for one texture to hold two sizes while it changes. A second one that
        /// shrinks in the same frame has no room for that.
        #[test]
        fn middle_size_without_room_falls_to_the_smallest_at_once() {
            let mut streams = streams(2 * chain(64) + 2 * chain(2048) + chain(1024));
            streams.add(A, 2048);
            streams.add(B, 2048);
            settle(&mut streams, &[(A, 1900.0), (B, 1900.0)], 1.0);
            streams.see(A, 600.0);
            streams.see(B, 600.0);
            assert_eq!(
                (streams.shown(A), streams.shown(B), streams.plan(2.0)),
                (
                    2048,
                    2048,
                    vec![load(A, 128), load(A, 256), load(A, 512), load(A, 1024), show(B, 64)]
                )
            );
        }

        #[test]
        fn need_that_crosses_a_limit_back_and_forth_changes_the_size_once() {
            let mut streams = ready(64 * MB, 2048);
            settle(&mut streams, &[(A, 250.0)], 0.0);
            let mut shows = 0;
            for step in 0..40 {
                let pixels = if step % 2 == 0 { 250.0 } else { 262.0 };
                let commands = settle(&mut streams, &[(A, pixels)], f64::from(step));
                shows += commands
                    .iter()
                    .filter(|command| matches!(command, Command::Show { .. }))
                    .count();
            }
            assert_eq!((streams.shown(A), shows), (512, 1));
        }
    }

    mod failures {
        use super::*;

        fn with_a_failed_512() -> Streams {
            let mut streams = ready(64 * MB, 2048);
            streams.see(A, 400.0);
            streams.plan(1.0);
            streams.handle(loaded(A, 128), 1.0);
            streams.handle(loaded(A, 256), 1.0);
            streams.handle(Event::LoadFailed { texture: A, size: 512 }, 1.0);
            streams
        }

        #[test]
        fn size_that_fails_to_load_leaves_the_size_under_it() {
            let mut streams = with_a_failed_512();
            streams.see(A, 400.0);
            assert_eq!(streams.plan(1.1).first(), Some(&upload(A, 256)));
        }

        #[test]
        fn size_that_failed_is_not_asked_for_again_too_soon() {
            let mut streams = with_a_failed_512();
            let commands = settle(&mut streams, &[(A, 400.0)], 20.0);
            assert!(!commands.contains(&load(A, 512)), "{commands:?}");
        }

        #[test]
        fn size_that_failed_is_asked_for_again_after_the_wait() {
            let mut streams = with_a_failed_512();
            settle(&mut streams, &[(A, 400.0)], 20.0);
            let commands = settle(&mut streams, &[(A, 400.0)], 32.0);
            assert!(commands.contains(&load(A, 512)), "{commands:?}");
        }

        #[test]
        fn size_over_one_that_failed_is_not_asked_for() {
            let mut streams = with_a_failed_512();
            let commands = settle(&mut streams, &[(A, 1500.0)], 20.0);
            assert!(!commands.contains(&load(A, 1024)), "{commands:?}");
        }

        /// A texture at 512 px that needs 256 px, whose 128 px file has just failed.
        fn with_a_failed_128_under_a_shown_512() -> Streams {
            let mut streams = ready(64 * MB, 2048);
            settle(&mut streams, &[(A, 400.0)], 1.0);
            streams.see(A, 170.0);
            streams.plan(2.0);
            streams.handle(Event::LoadFailed { texture: A, size: 128 }, 2.0);
            streams.handle(loaded(A, 256), 2.0);
            streams
        }

        #[test]
        fn small_file_that_fails_leaves_the_big_size_on_screen() {
            let mut streams = with_a_failed_128_under_a_shown_512();
            settle(&mut streams, &[(A, 170.0)], 3.0);
            assert_eq!(streams.shown(A), 512);
        }

        #[test]
        fn big_size_stays_when_the_texture_is_close_again_after_a_small_file_failed() {
            let mut streams = with_a_failed_128_under_a_shown_512();
            settle(&mut streams, &[(A, 170.0)], 3.0);
            let commands = settle(&mut streams, &[(A, 400.0)], 4.0);
            assert_eq!((streams.shown(A), commands), (512, vec![]));
        }

        #[test]
        fn small_file_that_failed_is_not_asked_for_again_too_soon() {
            let mut streams = with_a_failed_128_under_a_shown_512();
            let commands = settle(&mut streams, &[(A, 170.0)], 3.0);
            assert!(!commands.contains(&load(A, 128)), "{commands:?}");
        }

        #[test]
        fn far_texture_still_falls_to_the_smallest_size_after_a_small_file_failed() {
            let mut streams = with_a_failed_128_under_a_shown_512();
            settle(&mut streams, &[(A, 10.0)], 3.0);
            assert_eq!(streams.shown(A), 64);
        }

        /// `A` shows 512 px and its 128 px file has failed. Then `B` needs the memory, so the
        /// plan grants `A` only 256 px, which cannot be made without that file.
        #[test]
        fn size_that_needs_a_failed_file_gives_way_to_the_smallest_when_memory_is_short() {
            // Room for one texture at 512 px, one at 256 px, and one change.
            let mut streams = streams(2 * chain(64) + chain(512) + chain(256) + chain(256));
            streams.add(A, 512);
            streams.add(B, 512);
            settle(&mut streams, &[(A, 400.0)], 1.0);
            streams.see(A, 170.0);
            streams.plan(2.0);
            streams.handle(Event::LoadFailed { texture: A, size: 128 }, 2.0);
            streams.handle(loaded(A, 256), 2.0);
            let commands = settle(&mut streams, &[(A, 400.0), (B, 1000.0)], 3.0);
            assert_eq!(
                (streams.shown(A), streams.shown(B), commands.contains(&load(A, 128))),
                (64, 512, false),
                "{commands:?}"
            );
        }

        #[test]
        fn file_nobody_asked_for_does_not_count_as_loaded() {
            let mut streams = ready(64 * MB, 2048);
            streams.handle(loaded(A, 128), 1.0);
            streams.handle(loaded(A, 256), 1.0);
            streams.see(A, 200.0);
            assert_eq!(streams.plan(1.1), [load(A, 128), load(A, 256)]);
        }

        #[test]
        fn texture_the_chip_refuses_leaves_the_size_on_screen() {
            let mut streams = ready(64 * MB, 2048);
            streams.see(A, 400.0);
            streams.plan(1.0);
            for size in [128, 256, 512] {
                streams.handle(loaded(A, size), 1.0);
            }
            streams.see(A, 400.0);
            streams.plan(1.1);
            streams.handle(Event::UploadFailed { texture: A, size: 512 }, 1.2);
            streams.see(A, 400.0);
            streams.plan(1.2);
            assert_eq!(streams.shown(A), 64);
        }

        #[test]
        fn memory_of_a_refused_texture_comes_back() {
            let mut streams = ready(64 * MB, 512);
            streams.see(A, 400.0);
            streams.plan(1.0);
            for size in [128, 256, 512] {
                streams.handle(loaded(A, size), 1.0);
            }
            streams.see(A, 400.0);
            streams.plan(1.1);
            streams.handle(Event::UploadFailed { texture: A, size: 512 }, 1.2);
            assert_eq!(streams.memory(), chain(64));
        }

        #[test]
        fn event_for_an_unknown_texture_is_ignored() {
            let mut streams = ready(64 * MB, 512);
            streams.handle(uploaded(B, 512), 1.0);
            assert_eq!(streams.plan(1.0), []);
        }

        #[test]
        fn upload_of_another_size_than_the_one_awaited_is_ignored() {
            let mut streams = ready(64 * MB, 2048);
            streams.see(A, 200.0);
            streams.plan(1.0);
            streams.handle(loaded(A, 128), 1.0);
            streams.handle(loaded(A, 256), 1.0);
            streams.see(A, 200.0);
            streams.plan(1.1);
            streams.handle(uploaded(A, 1024), 1.2);
            assert_eq!(streams.shown(A), 64);
        }

        #[test]
        fn upload_that_ends_while_the_files_still_load_is_ignored() {
            let mut streams = ready(64 * MB, 2048);
            streams.see(A, 200.0);
            streams.plan(1.0);
            streams.handle(uploaded(A, 256), 1.1);
            assert_eq!(streams.shown(A), 64);
        }

        #[test]
        fn upload_nobody_waits_for_is_ignored() {
            let mut streams = ready(64 * MB, 512);
            streams.handle(uploaded(A, 512), 1.0);
            assert_eq!(streams.shown(A), 64);
        }
    }

    mod memory {
        use super::*;

        #[test]
        fn smallest_sizes_count() {
            let mut streams = streams(64 * MB);
            streams.add(A, 512);
            streams.add(B, 512);
            settle(&mut streams, &[], 0.0);
            assert_eq!(streams.memory(), 2 * chain(64));
        }

        #[test]
        fn big_size_counts_with_the_smallest_under_it() {
            let mut streams = ready(64 * MB, 512);
            settle(&mut streams, &[(A, 400.0)], 1.0);
            assert_eq!(streams.memory(), chain(64) + chain(512));
        }

        #[test]
        fn size_on_its_way_counts_from_the_first_file_asked_for() {
            let mut streams = ready(64 * MB, 512);
            streams.see(A, 400.0);
            streams.plan(1.0);
            assert_eq!(streams.memory(), chain(64) + chain(512));
        }

        #[test]
        fn more_useful_texture_gets_the_room() {
            // Room for one texture at 1024 px and one at 512 px, and for one of them to change.
            let room = 2 * chain(64) + chain(1024) + chain(512) + chain(1024);
            let mut streams = streams(room);
            streams.add(A, 2048);
            streams.add(B, 2048);
            settle(&mut streams, &[], 0.0);
            settle(&mut streams, &[(A, 1500.0), (B, 1900.0)], 1.0);
            assert!(
                streams.shown(B) > streams.shown(A),
                "{} and {}",
                streams.shown(A),
                streams.shown(B)
            );
        }

        #[test]
        fn texture_without_room_keeps_what_it_shows() {
            let mut streams = ready(chain(64) + chain(128), 2048);
            settle(&mut streams, &[(A, 1500.0)], 1.0);
            assert!(streams.shown(A) <= 128, "{}", streams.shown(A));
        }

        /// Many textures, needs that change at random, files and uploads that are late or
        /// fail: whatever happens, the rules below hold in every frame.
        #[test]
        fn budget_and_order_hold_through_a_random_ride() {
            let budget = 24 * MB;
            let mut streams = streams(budget);
            let count = 67;
            for index in 0..count {
                streams.add(TextureId(index), [512, 1024, 2048][index as usize % 3]);
            }
            let mut seed = 0x2545_f491_4f6c_dd1d_u64;
            let mut random = move |below: u64| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed % below
            };
            let mut in_flight: Vec<(u64, Event)> = Vec::new();
            let mut loaded_files: BTreeSet<(TextureId, u32)> = BTreeSet::new();
            let mut on_chip: BTreeSet<(TextureId, u32)> = BTreeSet::new();
            let mut needs = vec![0.0_f32; count as usize];
            for frame in 0..3000_u64 {
                let now = frame as f64 / 60.0;
                let (due, later): (Vec<_>, Vec<_>) =
                    in_flight.drain(..).partition(|(at, _)| *at <= frame);
                in_flight = later;
                for (_, event) in due {
                    match event {
                        Event::Loaded { texture, size } => {
                            loaded_files.insert((texture, size));
                        }
                        Event::Uploaded { texture, size } => {
                            on_chip.insert((texture, size));
                        }
                        _ => {}
                    }
                    streams.handle(event, now);
                }
                for (index, need) in needs.iter_mut().enumerate() {
                    if random(40) == 0 {
                        *need = [5.0, 90.0, 200.0, 450.0, 900.0, 1800.0][random(6) as usize];
                    }
                    streams.see(TextureId(index as u32), *need);
                }
                for command in streams.plan(now) {
                    let at = frame + 1 + random(20);
                    let fails = random(15) == 0;
                    match command {
                        Command::Load { texture, size } => {
                            let event = if fails {
                                Event::LoadFailed { texture, size }
                            } else {
                                loaded(texture, size)
                            };
                            in_flight.push((at, event));
                        }
                        Command::Forget { texture, size } => {
                            loaded_files.remove(&(texture, size));
                            in_flight.retain(|(_, event)| {
                                !matches!(event, Event::Loaded { texture: t, size: s } | Event::LoadFailed { texture: t, size: s } if (*t, *s) == (texture, size))
                            });
                        }
                        Command::Upload { texture, size } => {
                            let mut needed = crate::domain::levels::sizes(64, size);
                            assert!(
                                needed.all(|level| loaded_files.contains(&(texture, level))),
                                "frame {frame}: {texture:?} sent at {size} px without all its files"
                            );
                            let event = if fails {
                                Event::UploadFailed { texture, size }
                            } else {
                                uploaded(texture, size)
                            };
                            in_flight.push((at, event));
                        }
                        Command::Remove { texture } => {
                            in_flight.retain(|(_, event)| {
                                !matches!(event, Event::Uploaded { texture: t, .. } | Event::UploadFailed { texture: t, .. } if *t == texture)
                            });
                        }
                        Command::Show { texture, size } => {
                            assert!(
                                on_chip.contains(&(texture, size)),
                                "frame {frame}: {texture:?} shown at {size} px before the chip had it"
                            );
                            on_chip.retain(|&(shown, kept)| {
                                shown != texture || kept == size || kept == 64
                            });
                        }
                    }
                }
                assert!(
                    streams.memory() <= budget,
                    "frame {frame}: {} bytes over {budget}",
                    streams.memory()
                );
            }
            let grown = (0..count).filter(|&index| streams.shown(TextureId(index)) > 64).count();
            assert!(grown > 0, "no texture ever grew");
        }

        /// Any needs that stop changing lead to a rest: the commands end, every texture has
        /// the size it was granted, and the budget holds on the way.
        #[test]
        fn needs_that_stop_changing_always_come_to_rest() {
            let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
            let mut random = move |below: u64| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed % below
            };
            for case in 0..200 {
                let count = 12;
                let budget = [2, 4, 8, 16, 64][random(5) as usize] * MB;
                let mut streams = streams(budget);
                for index in 0..count {
                    streams.add(TextureId(index), [512, 1024, 2048][random(3) as usize]);
                }
                for phase in 0..6 {
                    let needs: Vec<(TextureId, f32)> = (0..count)
                        .map(|index| {
                            let need =
                                [5.0, 90.0, 170.0, 300.0, 450.0, 900.0, 1800.0][random(7) as usize];
                            (TextureId(index), need)
                        })
                        .collect();
                    for round in 0.. {
                        for &(texture, pixels) in &needs {
                            streams.see(texture, pixels);
                        }
                        let commands = streams.plan(0.0);
                        assert!(
                            streams.memory() <= budget,
                            "case {case}, phase {phase}: over the budget"
                        );
                        if commands.is_empty() {
                            break;
                        }
                        assert!(round < 60, "case {case}, phase {phase}: no rest, {commands:?}");
                        for command in commands {
                            match command {
                                Command::Load { texture, size } => {
                                    streams.handle(loaded(texture, size), 0.0)
                                }
                                Command::Upload { texture, size } => {
                                    streams.handle(uploaded(texture, size), 0.0)
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
    }

    mod removing {
        use super::*;

        #[test]
        fn removed_texture_frees_its_files_and_its_place_on_the_chip() {
            let mut streams = ready(64 * MB, 2048);
            streams.see(A, 200.0);
            streams.plan(1.0);
            streams.handle(loaded(A, 128), 1.0);
            streams.remove(A);
            assert_eq!(
                streams.plan(1.1),
                [Command::Remove { texture: A }, forget(A, 64), forget(A, 128), forget(A, 256)]
            );
        }

        #[test]
        fn removed_texture_takes_no_memory() {
            let mut streams = ready(64 * MB, 2048);
            settle(&mut streams, &[(A, 900.0)], 1.0);
            streams.remove(A);
            assert_eq!(streams.memory(), 0);
        }

        #[test]
        fn adding_a_texture_twice_keeps_what_it_shows() {
            let mut streams = ready(64 * MB, 2048);
            streams.add(A, 2048);
            assert_eq!(streams.shown(A), 64);
        }
    }
}
