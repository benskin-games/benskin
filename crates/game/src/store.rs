//! The names that the saved money uses. New code takes them from `ports` and `adapters`.

#[cfg(target_arch = "wasm32")]
pub(crate) use crate::adapters::WebStore;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use crate::adapters::settings_folder;
pub use crate::{
    adapters::{FileStore, MemoryStore},
    ports::TextStore,
};
