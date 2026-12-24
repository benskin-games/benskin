//! The player's quality tier: where it is kept, and what it changes in the renderer.

use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

use benskin_sim::quality::{Level, Platform, Quality, initial_tier};
use bevy::{
    core_pipeline::core_3d::CORE_3D_DEPTH_FORMAT,
    ecs::system::SystemParam,
    light::{CascadeShadowConfig, DirectionalLightShadowMap},
    prelude::*,
    render::{
        render_resource::TextureFormat,
        renderer::{RenderAdapter, RenderDevice},
        settings::WgpuFeatures,
    },
};

use crate::{mirror::Eye, sky, store};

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
        Self::new(store::settings_folder().join("quality.txt"))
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

/// Keeps the tier for this run only.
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

/// Keeps the tier in the browser's storage.
#[cfg(target_arch = "wasm32")]
struct WebQualityStore(store::WebStore);

#[cfg(target_arch = "wasm32")]
impl QualityStore for WebQualityStore {
    fn load(&self) -> Option<Quality> {
        Quality::from_name(&store::TextStore::load(&self.0)?)
    }

    fn save(&self, quality: Quality) -> std::io::Result<()> {
        store::TextStore::save(&self.0, quality.name())
    }
}

/// The store this build uses: a file on a computer or a phone, the browser's storage on the web.
#[must_use]
pub fn platform_store() -> impl QualityStore {
    platform_store_in(store::settings_folder())
}

/// The store this build uses when its settings live in `folder`.
fn platform_store_in(folder: PathBuf) -> impl QualityStore {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = folder;
        WebQualityStore(store::WebStore("benskin.quality"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        FileQualityStore::new(folder.join("quality.txt"))
    }
}

/// The tier in use now, and the platform that says what it draws.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct QualityChoice {
    /// What the player picked.
    pub tier: Quality,
    /// Where the game runs. The bench can stand for another one.
    pub platform: Platform,
}

impl QualityChoice {
    /// What the game draws now.
    #[must_use]
    pub fn level(self) -> Level {
        self.tier.on(self.platform)
    }
}

/// What the game draws now, or the usual level when nobody has picked a tier.
pub(crate) fn now(choice: Option<Res<QualityChoice>>) -> Level {
    choice.map_or(Level::Medium, |choice| choice.level())
}

/// True until the player picks a tier for the first time.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AwaitingFirstChoice(pub bool);

/// The store the systems read and save through.
#[derive(Resource, Clone)]
struct Store(Arc<dyn QualityStore>);

/// Picks the tier at start, applies it, and changes it when the player presses a key.
pub struct QualityPlugin {
    store: Arc<dyn QualityStore>,
    platform: Platform,
}

impl QualityPlugin {
    /// The plugin keeping the player's choice in `store`.
    pub fn new(store: impl QualityStore) -> Self {
        Self { store: Arc::new(store), platform: Platform::of_this_build() }
    }

    /// The same, drawing what `platform` draws.
    #[must_use]
    pub fn on(self, platform: Platform) -> Self {
        Self { platform, ..self }
    }
}

impl Plugin for QualityPlugin {
    fn build(&self, app: &mut App) {
        let saved = self.store.load();
        let platform = self.platform;
        app.insert_resource(QualityChoice { tier: initial_tier(saved, platform), platform })
            .insert_resource(AwaitingFirstChoice(saved.is_none()))
            .insert_resource(Store(Arc::clone(&self.store)))
            .add_systems(PostStartup, (apply_quality, announce_first_start).chain())
            .add_systems(
                Update,
                (read_keys, apply_quality.run_if(resource_changed::<QualityChoice>)).chain(),
            );
    }
}

/// Tells the player in the log how to pick a tier.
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

/// Changes the tier and saves it.
#[derive(SystemParam)]
pub(crate) struct QualityPicker<'w> {
    choice: ResMut<'w, QualityChoice>,
    first: ResMut<'w, AwaitingFirstChoice>,
    store: Res<'w, Store>,
}

impl QualityPicker<'_> {
    pub(crate) fn now(&self) -> Quality {
        self.choice.tier
    }

    pub(crate) fn level(&self) -> Level {
        self.choice.level()
    }

    pub(crate) fn choose(&mut self, quality: Quality) {
        self.choice.tier = quality;
        self.first.0 = false;
        match self.store.0.save(quality) {
            Ok(()) => info!("quality set to {}", quality.name()),
            Err(error) => warn!("quality set to {} but not saved: {error}", quality.name()),
        }
    }
}

/// Keys 1, 2 and 3 pick a tier; F1 goes to the next one.
fn read_keys(keys: Res<ButtonInput<KeyCode>>, mut tier: QualityPicker) {
    let picked = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::F1]
        .into_iter()
        .find(|key| keys.just_pressed(*key))
        .and_then(|key| tier_for_key(key, tier.now()));
    if let Some(quality) = picked {
        tier.choose(quality);
    }
}

/// The most anti-aliasing samples up to `wanted` that the graphics chip offers. Every chip offers 1.
///
/// WebGPU promises only 1 and 4: asking a chip for 2 when it lacks them stops the game.
fn offered_samples(wanted: u32, offers: impl Fn(u32) -> bool) -> u32 {
    [8, 4, 2].into_iter().find(|&samples| samples <= wanted && offers(samples)).unwrap_or(1)
}

/// Whether the graphics chip can draw the picture and its depth with this many samples.
fn chip_offers(adapter: &RenderAdapter, device: &RenderDevice, samples: u32) -> bool {
    // Without this feature, only the counts that WebGPU promises are valid, whatever the chip says.
    let asks_the_chip =
        device.features().contains(WgpuFeatures::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES);
    let picture_and_depth =
        [TextureFormat::Rgba8UnormSrgb, TextureFormat::Rgba16Float, CORE_3D_DEPTH_FORMAT];
    (asks_the_chip || samples == 4)
        && picture_and_depth.into_iter().all(|format| {
            adapter.get_texture_format_features(format).flags.sample_count_supported(samples)
        })
}

/// Turns the chosen tier into renderer settings. The weather then turns the shadows off unless
/// the sun is strong.
pub(crate) fn apply_quality(
    choice: Res<QualityChoice>,
    mut commands: Commands,
    chip: (Option<Res<RenderAdapter>>, Option<Res<RenderDevice>>),
    camera: Option<Single<Entity, Eye>>,
    mut lights: Query<&mut DirectionalLight>,
    shadow_map: Option<ResMut<DirectionalLightShadowMap>>,
    mut cascades: Query<&mut CascadeShadowConfig>,
) {
    let settings = choice.level().settings();
    if let Some(camera) = camera {
        // Without a renderer, as in the tests, nothing limits the count.
        let samples = match chip {
            (Some(adapter), Some(device)) => offered_samples(settings.msaa_samples, |count| {
                chip_offers(&adapter, &device, count)
            }),
            _ => settings.msaa_samples,
        };
        commands.entity(*camera).insert(Msaa::from_samples(samples));
    }
    if let Some(mut shadow_map) = shadow_map {
        shadow_map.size = settings.shadow_map_size;
    }
    for mut light in &mut lights {
        light.shadow_maps_enabled = settings.shadows;
    }
    for mut config in &mut cascades {
        *config = sky::near_shadows(settings.cascades, f32::from(settings.shadow_distance));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_folder(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("benskin-quality-{}-{name}", std::process::id()))
    }

    #[test]
    fn a_chip_with_only_1_and_4_samples_never_gets_2() {
        let promised_by_webgpu = |samples| [1, 4].contains(&samples);
        for level in Level::ALL {
            let samples = offered_samples(level.settings().msaa_samples, promised_by_webgpu);
            assert!(promised_by_webgpu(samples), "{level:?} asks for {samples} samples");
        }
    }

    #[test]
    fn a_chip_that_offers_the_samples_of_a_level_gives_them() {
        for level in Level::ALL {
            let wanted = level.settings().msaa_samples;
            assert_eq!(offered_samples(wanted, |samples| [1, 2, 4].contains(&samples)), wanted);
        }
    }

    #[test]
    fn the_platform_store_keeps_the_choice_between_starts() {
        let folder = temp_folder("platform-store");
        let _ = fs::remove_dir_all(&folder);
        platform_store_in(folder.clone()).save(Quality::High).unwrap();
        let next_start = platform_store_in(folder.clone());
        assert_eq!(next_start.load(), Some(Quality::High));
        let _ = fs::remove_dir_all(&folder);
    }
}
