//! What the caller of the rules tells them, and what they answer.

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
