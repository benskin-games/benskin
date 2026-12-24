//! How fast the camera turns and which way, and where that is saved.

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{settings::beside, store};

pub(super) const SLOWEST_SPEED: f32 = 0.25;
pub(super) const FASTEST_SPEED: f32 = 3.0;
const SPEED_STEPS: [f32; 5] = [0.5, 0.75, 1.0, 1.5, 2.0];

/// How fast the camera turns, and which way it looks when the player looks up.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct LookSettings {
    /// Multiplier of the normal look speed.
    pub speed: f32,
    /// Whether moving the mouse or the stick up looks down.
    pub invert_vertical: bool,
}

impl Default for LookSettings {
    fn default() -> Self {
        Self::NORMAL
    }
}

impl LookSettings {
    /// The normal settings: normal speed, and up looks up.
    pub const NORMAL: Self = Self { speed: 1.0, invert_vertical: false };

    /// Slower or faster speed, within the allowed range.
    #[must_use]
    pub fn with_speed(self, speed: f32) -> Self {
        let speed = if speed.is_nan() { 1.0 } else { speed.clamp(SLOWEST_SPEED, FASTEST_SPEED) };
        Self { speed, ..self }
    }

    /// The speed used for turning, even if someone built nonsense settings.
    pub(super) fn valid_speed(self) -> f32 {
        if self.speed.is_finite() { self.speed.clamp(SLOWEST_SPEED, FASTEST_SPEED) } else { 1.0 }
    }

    /// The next faster speed, back to the slowest after the fastest.
    #[must_use]
    pub fn faster(self) -> Self {
        let next = SPEED_STEPS
            .iter()
            .copied()
            .find(|step| *step > self.valid_speed() + 1e-4)
            .unwrap_or(SPEED_STEPS[0]);
        self.with_speed(next)
    }

    /// The next speed on the settings page, or the one before it.
    pub(crate) fn beside(self, forward: bool) -> Self {
        self.with_speed(beside(&SPEED_STEPS, self.valid_speed(), forward))
    }

    /// The settings as one line of text.
    #[must_use]
    pub fn to_text(self) -> String {
        format!("{} {}", self.valid_speed(), self.invert_vertical)
    }

    /// The settings read from one line of text, or `None` when it is not valid.
    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        let mut parts = text.split_whitespace();
        let speed = parts.next()?.parse::<f32>().ok()?;
        let invert_vertical = match parts.next()? {
            "true" => true,
            "false" => false,
            _ => return None,
        };
        if parts.next().is_some() || !speed.is_finite() {
            return None;
        }
        Some(Self { invert_vertical, ..Self::NORMAL.with_speed(speed) })
    }
}

/// Where the player's look settings are kept between starts.
pub trait LookSettingsStore: Send + Sync + 'static {
    /// The saved settings, or `None` on the first start or when the saved ones are unreadable.
    fn load(&self) -> Option<LookSettings>;
    /// Saves the settings for the next start.
    fn save(&self, settings: LookSettings) -> std::io::Result<()>;
}

/// Keeps the look settings in one small text file.
#[derive(Debug, Clone)]
pub struct FileLookStore {
    path: PathBuf,
}

impl FileLookStore {
    /// A store keeping the settings at `path`.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// The store in the user's config folder, shared by every start of the game.
    #[must_use]
    pub fn in_settings_folder() -> Self {
        Self::new(store::settings_folder().join("look.txt"))
    }
}

impl LookSettingsStore for FileLookStore {
    fn load(&self) -> Option<LookSettings> {
        LookSettings::from_text(&std::fs::read_to_string(&self.path).ok()?)
    }

    fn save(&self, settings: LookSettings) -> std::io::Result<()> {
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(&self.path, settings.to_text())
    }
}

/// Keeps the look settings for this run and for tests that share them.
#[derive(Debug, Clone, Default)]
pub struct MemoryLookStore {
    saved: Arc<Mutex<Option<LookSettings>>>,
}

impl LookSettingsStore for MemoryLookStore {
    fn load(&self) -> Option<LookSettings> {
        *self.saved.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn save(&self, settings: LookSettings) -> std::io::Result<()> {
        *self.saved.lock().unwrap_or_else(PoisonError::into_inner) = Some(settings);
        Ok(())
    }
}

/// Keeps the look settings in the browser's storage.
#[cfg(target_arch = "wasm32")]
struct WebLookStore(store::WebStore);

#[cfg(target_arch = "wasm32")]
impl LookSettingsStore for WebLookStore {
    fn load(&self) -> Option<LookSettings> {
        LookSettings::from_text(&store::TextStore::load(&self.0)?)
    }

    fn save(&self, settings: LookSettings) -> std::io::Result<()> {
        store::TextStore::save(&self.0, &settings.to_text())
    }
}

/// The store that this build uses: a file on desktop, the browser's storage on the web.
#[must_use]
pub fn platform_store() -> impl LookSettingsStore {
    #[cfg(target_arch = "wasm32")]
    {
        WebLookStore(store::WebStore("benskin.look"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        FileLookStore::in_settings_folder()
    }
}

/// The store the systems save through.
#[derive(Resource, Clone)]
pub(super) struct Store(pub(super) Arc<dyn LookSettingsStore>);

/// Changes the look settings and saves them.
#[derive(SystemParam)]
pub(crate) struct LookChoice<'w> {
    settings: ResMut<'w, LookSettings>,
    store: Res<'w, Store>,
}

impl LookChoice<'_> {
    pub(crate) fn now(&self) -> LookSettings {
        *self.settings
    }

    pub(crate) fn choose(&mut self, next: LookSettings) {
        *self.settings = next;
        let said =
            format!("speed {} and inverted vertical {}", next.valid_speed(), next.invert_vertical);
        match self.store.0.save(next) {
            Ok(()) => info!("look set to {said}"),
            Err(error) => warn!("look set to {said} but not saved: {error}"),
        }
    }
}
