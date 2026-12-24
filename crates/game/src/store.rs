//! Keeps one small text between two starts of the game: a file on a computer or a phone, the
//! browser's own storage on the web.

use std::{
    io,
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

/// Where one text is kept between starts.
pub trait TextStore: Send + Sync + 'static {
    /// The saved text, or `None` when there is none.
    fn load(&self) -> Option<String>;
    /// Saves the text for the next start.
    fn save(&self, text: &str) -> io::Result<()>;
}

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
#[derive(Debug, Clone, Copy)]
pub(crate) struct WebStore(pub(crate) &'static str);

#[cfg(target_arch = "wasm32")]
impl TextStore for WebStore {
    fn load(&self) -> Option<String> {
        web_sys::window()?.local_storage().ok()??.get_item(self.0).ok()?
    }

    fn save(&self, text: &str) -> io::Result<()> {
        web_sys::window()
            .and_then(|window| window.local_storage().ok()?)
            .ok_or_else(|| io::Error::other("browser storage unavailable"))?
            .set_item(self.0, text)
            .map_err(|_| io::Error::other("browser storage refused the settings"))
    }
}

/// The folder where the game keeps its settings, following each system's habit.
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
