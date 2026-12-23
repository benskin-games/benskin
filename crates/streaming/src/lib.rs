//! Texture streaming for Bevy.
//!
//! The smallest size of each texture is always loaded. Bigger sizes load in the background when
//! the object is large on screen, and are freed when it is small again.
//!
//! The crate has three rings, and each one knows only the rings before it:
//!
//! - [`domain`]: the rules, as pure functions and one state machine.
//! - [`ports`]: what the rules need from outside, as traits.

pub mod domain;
