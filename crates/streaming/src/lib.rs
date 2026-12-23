//! Texture streaming for Bevy.
//!
//! The smallest size of each texture is always loaded. Bigger sizes load in the background when
//! the object is large on screen, and are freed when it is small again.
//!
//! The crate has three rings, and each one knows only the rings before it:
//!
//! - [`domain`]: the rules, as pure functions and one state machine.
//! - [`ports`]: what the rules need from outside, as traits, with the tests every adapter passes.
//! - [`usecase`]: one frame of streaming, written against the ports.
//! - [`cache`], [`adapters`] and [`plugin`]: the facade, the adapters that do the work with
//!   Bevy, and the plugin that puts them together.

pub mod adapters;
pub mod cache;
pub mod domain;
#[cfg(any(test, feature = "testkit"))]
pub mod memory;
pub mod plugin;
pub mod ports;
pub mod usecase;
