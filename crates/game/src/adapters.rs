//! The answers to the traits of `ports`, one for each device.

mod chance;
mod text_store;

pub use chance::unforeseen;
pub use text_store::{FileStore, MemoryStore, platform_store};
