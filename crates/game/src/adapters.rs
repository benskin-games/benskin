//! The answers to the traits of `ports`, one for each device.

mod device;
mod text_store;

pub use device::this_platform;
pub use text_store::{FileStore, MemoryStore, platform_store};
