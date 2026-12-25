//! The answers to the traits of `ports`, one for each device.

#[cfg(all(target_os = "linux", target_env = "gnu"))]
mod freed_memory;
mod text_store;

#[cfg(all(target_os = "linux", target_env = "gnu"))]
pub use freed_memory::give_back_freed_memory;
pub use text_store::{FileStore, MemoryStore, platform_store};
