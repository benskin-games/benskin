//! The player's quality tier: where it is kept, and what it changes in the renderer.

use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

use benskin_sim::quality::{Quality, initial_tier};
use bevy::{
    light::{CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    prelude::*,
};

/// Where the player's quality choice is kept between starts.
pub trait QualityStore: Send + Sync + 'static {
    /// The saved tier, or `None` on the first start or when the saved one is unreadable.
    fn load(&self) -> Option<Quality>;
    /// Saves the tier for the next start.
    fn save(&self, quality: Quality) -> std::io::Result<()>;
}

/// Keeps the tier in one small text file.
#[derive(Debug, Clone)]
pub struct FileQualityStore {
    path: PathBuf,
}

impl FileQualityStore {
    /// A store keeping the choice at `path`.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// The store in the user's config folder, shared by every start of the game.
    #[must_use]
    pub fn in_settings_folder() -> Self {
        Self::new(settings_folder().join("quality.txt"))
    }
}

impl QualityStore for FileQualityStore {
    fn load(&self) -> Option<Quality> {
        Quality::from_name(&fs::read_to_string(&self.path).ok()?)
    }

    fn save(&self, quality: Quality) -> std::io::Result<()> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&self.path, quality.name())
    }
}

/// Keeps the tier for this run only: the browser build has no settings file yet.
#[derive(Debug, Clone, Default)]
pub struct MemoryQualityStore {
    chosen: Arc<Mutex<Option<Quality>>>,
}

impl QualityStore for MemoryQualityStore {
    fn load(&self) -> Option<Quality> {
        *self.chosen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn save(&self, quality: Quality) -> std::io::Result<()> {
        *self.chosen.lock().unwrap_or_else(PoisonError::into_inner) = Some(quality);
        Ok(())
    }
}

/// The store this build uses: a file on desktop, memory in the browser.
#[must_use]
pub fn platform_store() -> impl QualityStore {
    platform_store_in(settings_folder())
}

/// The store this build uses when its settings live in `folder`.
fn platform_store_in(folder: PathBuf) -> impl QualityStore {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = folder;
        MemoryQualityStore::default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        FileQualityStore::new(folder.join("quality.txt"))
    }
}

/// The folder where the game keeps its settings, following each system's habit.
fn settings_folder() -> PathBuf {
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

/// The tier in use now.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct QualityChoice(pub Quality);

/// True until the player picks a tier for the first time.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AwaitingFirstChoice(pub bool);

/// The store the systems read and save through.
#[derive(Resource, Clone)]
struct Store(Arc<dyn QualityStore>);

/// Picks the tier at start, applies it, and changes it when the player presses a key.
pub struct QualityPlugin {
    store: Arc<dyn QualityStore>,
}

impl QualityPlugin {
    /// The plugin keeping the player's choice in `store`.
    pub fn new(store: impl QualityStore) -> Self {
        Self { store: Arc::new(store) }
    }
}

impl Plugin for QualityPlugin {
    fn build(&self, app: &mut App) {
        let saved = self.store.load();
        let first = initial_tier(saved, cfg!(target_arch = "wasm32"));
        app.insert_resource(QualityChoice(first))
            .insert_resource(AwaitingFirstChoice(saved.is_none()))
            .insert_resource(Store(Arc::clone(&self.store)))
            .add_systems(PostStartup, (apply_quality, announce_first_start).chain())
            .add_systems(
                Update,
                (read_keys, apply_quality.run_if(resource_changed::<QualityChoice>)).chain(),
            );
    }
}

/// Tells the player in the log how to pick a tier, since there is no menu yet.
fn announce_first_start(first: Res<AwaitingFirstChoice>) {
    if first.0 {
        info!(
            "first start: press 1 for low, 2 for medium or 3 for high; F1 cycles; the choice is kept"
        );
    }
}

/// The tier a pressed key asks for: 1 low, 2 medium, 3 high, F1 the next one.
#[must_use]
pub fn tier_for_key(key: KeyCode, current: Quality) -> Option<Quality> {
    match key {
        KeyCode::Digit1 => Some(Quality::Low),
        KeyCode::Digit2 => Some(Quality::Medium),
        KeyCode::Digit3 => Some(Quality::High),
        KeyCode::F1 => Some(current.next()),
        _ => None,
    }
}

/// Keys 1, 2 and 3 pick a tier; F1 goes to the next one.
fn read_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut choice: ResMut<QualityChoice>,
    mut first: ResMut<AwaitingFirstChoice>,
    store: Res<Store>,
) {
    let picked = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::F1]
        .into_iter()
        .find(|key| keys.just_pressed(*key))
        .and_then(|key| tier_for_key(key, choice.0));
    let Some(quality) = picked else {
        return;
    };
    choice.0 = quality;
    first.0 = false;
    match store.0.save(quality) {
        Ok(()) => info!("quality set to {}", quality.name()),
        Err(error) => warn!("quality set to {} but not saved: {error}", quality.name()),
    }
}

/// Turns the chosen tier into renderer settings.
fn apply_quality(
    choice: Res<QualityChoice>,
    mut commands: Commands,
    camera: Option<Single<Entity, With<Camera3d>>>,
    mut lights: Query<&mut DirectionalLight>,
    shadow_map: Option<ResMut<DirectionalLightShadowMap>>,
    mut cascades: Query<&mut CascadeShadowConfig>,
) {
    let settings = choice.0.settings();
    if let Some(camera) = camera {
        commands.entity(*camera).insert(Msaa::from_samples(settings.msaa_samples));
    }
    if let Some(mut shadow_map) = shadow_map {
        shadow_map.size = settings.shadow_map_size;
    }
    for mut light in &mut lights {
        light.shadow_maps_enabled = settings.shadows;
    }
    for mut config in &mut cascades {
        *config = CascadeShadowConfigBuilder {
            num_cascades: cascades_on_this_platform(settings.cascades),
            ..default()
        }
        .into();
    }
}

/// WebGL2 draws a single shadow cascade, so the browser never asks for more.
fn cascades_on_this_platform(wanted: usize) -> usize {
    if cfg!(target_arch = "wasm32") { wanted.min(1) } else { wanted }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_folder(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("benskin-quality-{}-{name}", std::process::id()))
    }

    #[test]
    fn the_platform_store_keeps_the_choice_between_starts_on_desktop_only() {
        let folder = temp_folder("platform-store");
        let _ = fs::remove_dir_all(&folder);
        platform_store_in(folder.clone()).save(Quality::High).unwrap();
        let next_start = platform_store_in(folder.clone());
        #[cfg(not(target_arch = "wasm32"))]
        assert_eq!(next_start.load(), Some(Quality::High));
        #[cfg(target_arch = "wasm32")]
        assert_eq!(next_start.load(), None);
        let _ = fs::remove_dir_all(&folder);
    }
}
