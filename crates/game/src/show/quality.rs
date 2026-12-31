//! The player's quality tier: where it is kept, and what it changes in the renderer.

use std::sync::Arc;

use benskin_sim::quality::{Level, Platform, Quality, RenderSettings, initial_tier};
use bevy::{
    core_pipeline::core_3d::CORE_3D_DEPTH_FORMAT,
    ecs::system::SystemParam,
    light::{CascadeShadowConfig, DirectionalLightShadowMap, ShadowFilteringMethod},
    prelude::*,
    render::{
        camera::MipBias,
        render_resource::TextureFormat,
        renderer::{RenderAdapter, RenderAdapterInfo, RenderDevice},
        settings::WgpuFeatures,
    },
};

use crate::{
    bindings::fixed, folds::Folds, mirror::Eye, pieces::MostPieces, ports::TextStore, sky,
    textures::TextureTier,
};

/// So many fragments of a broken bike are there at once on the levels of the weakest devices.
const PIECES_ON_LIGHT: usize = 4;

/// The tier in use now, and the platform that says what it draws.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct QualityChoice {
    /// What the player picked.
    pub tier: Quality,
    /// Where the game runs. The bench can stand for another one.
    pub platform: Platform,
}

/// Trial switches: words of BENSKIN_PROBE.
pub(crate) fn probe(word: &str) -> bool {
    static WORDS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    WORDS
        .get_or_init(|| std::env::var("BENSKIN_PROBE").unwrap_or_default())
        .split(',')
        .any(|it| it == word)
}

impl QualityChoice {
    /// What the game draws now.
    #[must_use]
    pub fn level(self) -> Level {
        self.tier.on(self.platform)
    }

    /// Whether the graphics chip works out a cheaper light for each pixel: `dull_light.rs`. A graphics card
    /// that draws the same level as a phone can pay for the one of the engine.
    pub(crate) fn has_cheaper_light(self) -> bool {
        self.level().is_light() || self.has_cheaper_shadows()
    }

    /// Whether that light also looks for the sharp shadows of the sun, with one read of their map.
    fn has_cheaper_shadows(self) -> bool {
        match self.platform {
            Platform::Phone => !self.level().is_light(),
            Platform::BuiltInChip => self.level() == Level::Medium,
            Platform::Browser | Platform::Computer => false,
        }
    }

    /// Whether smooth things mirror the real street, which a small camera draws again and again.
    pub(crate) fn mirrors_the_street(self) -> bool {
        self.platform != Platform::Phone && self.level() >= Level::Strong
    }

    /// Whether one picture draws the street twice at most, and the water mirrors simple copies of things.
    pub(crate) fn mirrors_copies(self) -> bool {
        self.level() == Level::Medium || self.platform == Platform::Phone
    }

    /// Whether the graphics chip has time to work on the finished picture. Weak computers draw a
    /// lower level, and a phone has no time either.
    fn has_time_for_the_whole_picture(self) -> bool {
        self.platform.is_computer() && self.level() >= Level::Strong
    }

    /// How the picture gets its soft shade where things meet.
    pub(crate) fn folds(self) -> Option<Folds> {
        let is_quick = self.level() < Level::Full;
        (self.has_time_for_the_whole_picture() && !probe("nofolds")).then_some(Folds { is_quick })
    }

    /// Whether bright things shine over their edges.
    pub(crate) fn blooms(self) -> bool {
        self.has_time_for_the_whole_picture() && !probe("nobloom")
    }

    /// What the renderer draws. On its highest tier, a phone takes the edges and the sharp shadows of Medium.
    pub(crate) fn settings(self) -> RenderSettings {
        let mut level = self.level().settings();
        if probe("noshadows") && self.level() == Level::Strong {
            level.everyday_shadow_distance = None;
        }
        if probe("near") && self.level() == Level::Strong {
            level.everyday_shadow_distance = Some(35);
        }
        if !self.has_cheaper_shadows() {
            return level;
        }
        let medium = Level::Medium.settings();
        RenderSettings {
            msaa_samples: medium.msaa_samples,
            shadow_map_size: medium.shadow_map_size,
            cascades: medium.cascades,
            shadow_distance: medium.shadow_distance,
            everyday_shadow_distance: None,
            ..level
        }
    }
}

/// What the game draws now, or the usual level when nobody has picked a tier.
pub(crate) fn now(choice: Option<Res<QualityChoice>>) -> Level {
    choice.map_or(Level::Medium, |choice| choice.level())
}

/// True until the player picks a tier for the first time.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AwaitingFirstChoice(pub bool);

/// Whether the graphics chip decides what a tier draws on this computer. Whoever asks for a platform by its
/// name takes this away.
#[derive(Resource)]
pub(crate) struct ChipDecides;

/// Whether the graphics chip is a part of the processor and shares its memory. Those of Apple are too, but
/// they are as strong as a graphics card. `kind` is the word of the driver: Bevy does not pass on its type.
fn is_built_in(kind: &str, name: &str) -> bool {
    kind == "IntegratedGpu" && !name.starts_with("Apple")
}

/// Draws less on each tier but the highest where the graphics chip is a part of the processor.
fn ask_the_chip(
    info: Option<Res<RenderAdapterInfo>>,
    first: Res<AwaitingFirstChoice>,
    mut choice: ResMut<QualityChoice>,
) {
    let Some(info) = info else { return };
    let kind = format!("{:?}", info.device_type);
    if choice.platform != Platform::Computer || !is_built_in(&kind, &info.name) {
        return;
    }
    choice.platform = Platform::BuiltInChip;
    if first.0 {
        choice.tier = initial_tier(None, choice.platform);
    }
    info!("the graphics chip is built into the processor: low and medium draw less");
}

/// The store the systems read and save through.
#[derive(Resource, Clone)]
struct Store(Arc<dyn TextStore>);

/// Picks the tier at start, applies it, and changes it when the player presses a key.
pub struct QualityPlugin {
    store: Arc<dyn TextStore>,
    platform: Platform,
    chip_decides: bool,
}

impl QualityPlugin {
    /// The plugin keeping the player's choice in `store`.
    pub fn new(store: impl TextStore) -> Self {
        Self { store: Arc::new(store), platform: Platform::of_this_build(), chip_decides: true }
    }

    /// The same, drawing what `platform` draws.
    #[must_use]
    pub fn on(self, platform: Platform) -> Self {
        Self { platform, chip_decides: false, ..self }
    }
}

impl Plugin for QualityPlugin {
    fn build(&self, app: &mut App) {
        let saved = self.store.load().and_then(|name| Quality::from_name(&name));
        let platform = self.platform;
        if self.chip_decides {
            app.insert_resource(ChipDecides);
        }
        app.insert_resource(QualityChoice { tier: initial_tier(saved, platform), platform })
            .insert_resource(AwaitingFirstChoice(saved.is_none()))
            .insert_resource(Store(Arc::clone(&self.store)))
            .add_systems(PreUpdate, limit_pieces.run_if(resource_changed::<QualityChoice>))
            .add_systems(PreStartup, ask_the_chip.run_if(resource_exists::<ChipDecides>))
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
        fixed::LOW_TIER => Some(Quality::Low),
        fixed::MEDIUM_TIER => Some(Quality::Medium),
        fixed::HIGH_TIER => Some(Quality::High),
        fixed::NEXT_TIER => Some(current.next()),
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
        match self.store.0.save(quality.name()) {
            Ok(()) => info!("quality set to {}", quality.name()),
            Err(error) => warn!("quality set to {} but not saved: {error}", quality.name()),
        }
    }
}

fn limit_pieces(mut commands: Commands, choice: Res<QualityChoice>) {
    let is_light = choice.level().is_light();
    commands.insert_resource(MostPieces(if is_light { PIECES_ON_LIGHT } else { usize::MAX }));
}

/// Keys 1, 2 and 3 pick a tier; F1 goes to the next one.
fn read_keys(keys: Res<ButtonInput<KeyCode>>, mut tier: QualityPicker) {
    let picked = [fixed::LOW_TIER, fixed::MEDIUM_TIER, fixed::HIGH_TIER, fixed::NEXT_TIER]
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
    mut lights: Query<&mut DirectionalLight, Without<sky::Scattered>>,
    shadow_map: Option<ResMut<DirectionalLightShadowMap>>,
    mut cascades: Query<&mut CascadeShadowConfig, Without<sky::Scattered>>,
) {
    let settings = choice.settings();
    if let Some(camera) = camera {
        // Without a renderer, as in the tests, nothing limits the count.
        let samples = match chip {
            (Some(adapter), Some(device)) => offered_samples(settings.msaa_samples, |count| {
                chip_offers(&adapter, &device, count)
            }),
            _ => settings.msaa_samples,
        };
        let finer = MipBias(TextureTier::of(choice.level()).mip_bias());
        let edges = if choice.has_cheaper_shadows() {
            ShadowFilteringMethod::Hardware2x2
        } else {
            ShadowFilteringMethod::default()
        };
        commands.entity(*camera).insert((Msaa::from_samples(samples), finer, edges));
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

    #[test]
    fn a_chip_with_only_1_and_4_samples_never_gets_2() {
        let promised_by_webgpu = |samples| [1, 4].contains(&samples);
        for level in Level::ALL {
            let samples = offered_samples(level.settings().msaa_samples, promised_by_webgpu);
            assert!(promised_by_webgpu(samples), "{level:?} asks for {samples} samples");
        }
        assert_eq!(offered_samples(Level::Full.settings().msaa_samples, promised_by_webgpu), 4);
    }

    #[test]
    fn a_chip_that_offers_the_samples_of_a_level_gives_them() {
        for level in Level::ALL {
            let wanted = level.settings().msaa_samples;
            assert_eq!(offered_samples(wanted, |samples| [1, 2, 4, 8].contains(&samples)), wanted);
        }
    }

    #[test]
    fn only_a_chip_inside_the_processor_is_built_in() {
        assert!(is_built_in("IntegratedGpu", "Intel(R) UHD Graphics 630 (CFL GT2)"));
        assert!(!is_built_in("IntegratedGpu", "Apple M3"));
        assert!(!is_built_in("DiscreteGpu", "NVIDIA GeForce RTX 4070"));
        assert!(!is_built_in("Cpu", "llvmpipe"));
    }

    #[test]
    fn only_the_upper_levels_of_a_phone_read_a_shadow_once() {
        for platform in Platform::ALL {
            for tier in Quality::ALL {
                let mut app = App::new();
                app.insert_resource(QualityChoice { tier, platform });
                app.add_systems(Update, apply_quality);
                let camera = app.world_mut().spawn(Camera3d::default()).id();
                app.update();
                let edges = app.world().get::<ShadowFilteringMethod>(camera);
                let reads_once = edges == Some(&ShadowFilteringMethod::Hardware2x2);
                let is_it = match platform {
                    Platform::Phone => tier != Quality::Low,
                    Platform::BuiltInChip => tier == Quality::Medium,
                    Platform::Browser | Platform::Computer => false,
                };
                assert_eq!(reads_once, is_it, "{tier:?} on {platform:?}");
            }
        }
    }
}
