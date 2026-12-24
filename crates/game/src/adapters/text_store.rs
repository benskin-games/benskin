//! Keeps a text in a file on a computer or a phone, in the browser's own storage on the web, or in
//! memory for a test.

#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::{
    io,
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

use crate::ports::TextStore;

/// Keeps the text in a file.
#[derive(Debug, Clone)]
pub struct FileStore {
    path: PathBuf,
}

impl FileStore {
    /// A store that keeps its text at `path`.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// The store of the text called `name` in `folder`.
    #[cfg(not(target_arch = "wasm32"))]
    fn in_folder(folder: &Path, name: &str) -> Self {
        Self::new(folder.join(format!("{name}.txt")))
    }
}

impl TextStore for FileStore {
    fn load(&self) -> Option<String> {
        std::fs::read_to_string(&self.path).ok()
    }

    fn save(&self, text: &str) -> io::Result<()> {
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(&self.path, text)
    }
}

/// Keeps the text for this run, and for tests that share it.
#[derive(Debug, Clone, Default)]
pub struct MemoryStore {
    saved: Arc<Mutex<Option<String>>>,
}

impl TextStore for MemoryStore {
    fn load(&self) -> Option<String> {
        self.saved.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn save(&self, text: &str) -> io::Result<()> {
        *self.saved.lock().unwrap_or_else(PoisonError::into_inner) = Some(text.into());
        Ok(())
    }
}

/// Keeps the text in the browser's storage, under this key.
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone)]
pub(crate) struct WebStore<Key>(pub(crate) Key);

#[cfg(target_arch = "wasm32")]
impl<Key: AsRef<str> + Send + Sync + 'static> TextStore for WebStore<Key> {
    fn load(&self) -> Option<String> {
        web_sys::window()?.local_storage().ok()??.get_item(self.0.as_ref()).ok()?
    }

    fn save(&self, text: &str) -> io::Result<()> {
        web_sys::window()
            .and_then(|window| window.local_storage().ok()?)
            .ok_or_else(|| io::Error::other("browser storage unavailable"))?
            .set_item(self.0.as_ref(), text)
            .map_err(|_| io::Error::other("browser storage refused the settings"))
    }
}

/// The store of this build for the text called `name`: `<name>.txt` in the settings folder on a
/// computer or a phone, the key `benskin.<name>` in a browser.
///
/// Players have saved texts under these names: another name loses what they saved.
#[must_use]
pub fn platform_store(name: &str) -> impl TextStore + use<> {
    #[cfg(target_arch = "wasm32")]
    {
        WebStore(format!("benskin.{name}"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        FileStore::in_folder(&settings_folder(), name)
    }
}

/// The folder where the game keeps its settings, following each system's habit.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn settings_folder() -> PathBuf {
    // An app may only write in its own folder there, and has no `HOME`.
    #[cfg(target_os = "android")]
    if let Some(own) = bevy::android::ANDROID_APP.get().and_then(|app| app.internal_data_path()) {
        return own;
    }
    if let Some(app_data) = std::env::var_os("APPDATA") {
        return PathBuf::from(app_data).join("Benskin");
    }
    if let Some(config) = std::env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(config).join("benskin");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".config").join("benskin");
    }
    PathBuf::from(".")
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
