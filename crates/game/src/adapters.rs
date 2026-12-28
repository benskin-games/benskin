//! The answers to the traits of `ports`, one for each device.

mod chance;
#[cfg(all(target_os = "linux", target_env = "gnu"))]
mod freed_memory;
mod leave;
mod text_store;

pub use chance::unforeseen;
#[cfg(all(target_os = "linux", target_env = "gnu"))]
pub use freed_memory::give_back_freed_memory;
pub use leave::run;
pub use text_store::{FileStore, MemoryStore, platform_store};
