//! The answers to the traits of `ports`, one for each device.

mod text_store;

#[cfg(target_arch = "wasm32")]
pub(crate) use text_store::WebStore;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use text_store::settings_folder;
pub use text_store::{FileStore, MemoryStore, platform_store};
