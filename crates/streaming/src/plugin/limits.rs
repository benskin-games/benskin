//! Other limits while the game runs, as when the player picks another quality.

use super::{StreamingConfig, TextureStreams};

impl TextureStreams {
    /// Follows the limits of `config` from the next frame on: the settings, the bytes sent in a
    /// frame and the bytes of files kept. Textures grow or shrink to them, and none leaves the
    /// screen.
    ///
    /// The smallest size, the folder and the format stay as they were at the start, because the
    /// textures already loaded depend on them.
    pub fn set_limits(&mut self, config: &StreamingConfig) {
        let smallest = self.config.settings.smallest;
        self.config.settings = config.settings;
        self.config.settings.smallest = smallest;
        self.config.upload_bytes_per_frame = config.upload_bytes_per_frame;
        self.config.file_cache_bytes = config.file_cache_bytes;

        self.upload_limit.set(config.upload_bytes_per_frame);
        if let Some(running) = &mut self.running {
            running.streams.set_settings(self.config.settings);
            running.cache.set_capacity(config.file_cache_bytes);
        }
    }
}
