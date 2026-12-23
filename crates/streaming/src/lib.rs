//! Texture streaming for Bevy.
//!
//! The smallest size of each texture is always loaded. Bigger sizes load in the background when
//! the object is large on screen, and are freed when it is small again.
//!
//! The decisions are pure functions, tested without a graphics chip:
//!
//! - [`near`]: how far something is from the viewer, and how large it is on screen.
//! - [`choose`]: which size a texture needs.
//! - [`budget`]: which textures get their size when memory is short.
//! - [`levels`] and [`upload`]: how a texture is cut into pieces for the graphics chip.

pub mod budget;
pub mod choose;
pub mod levels;
pub mod near;
pub mod upload;
