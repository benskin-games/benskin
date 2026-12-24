//! Which models stream their texture, and how much each quality tier gives to textures. The
//! streaming itself is in `benskin-streaming`, which knows nothing about the game.

use std::{collections::BTreeMap, path::Path};

use benskin_sim::quality::Level;
use benskin_streaming::{
    domain::streams::Settings,
    plugin::{StreamedTexture, StreamingConfig, TextureStreams},
};
use bevy::{
    asset::io::AssetSourceId,
    gltf::GltfExtras,
    prelude::*,
    tasks::{IoTaskPool, Task, futures::check_ready},
    world_serialization::WorldInstanceReady,
};

use crate::quality::QualityChoice;

/// Seconds ahead of the camera that count as already there. At 14 m/s, a size that the bike
/// reaches within a second is loaded before it is needed.
pub const LOOKAHEAD: f32 = 1.0;

const MB: usize = 1024 * 1024;
const KB: usize = 1024;

/// A quality tier, as far as textures go. The maintainer approved the values on 2026-12-23.
/// The reference phone has not measured them yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureTier {
    /// The lowest phone the game promises.
    Low,
    /// A phone or a computer with integrated graphics.
    Medium,
    /// A computer with a graphics card.
    High,
}

impl TextureTier {
    /// Every tier, from the lowest.
    pub const ALL: [Self; 3] = [Self::Low, Self::Medium, Self::High];

    /// What a level gets. Phones and browsers never reach the highest tier, which is for a
    /// computer with a graphics card.
    #[must_use]
    pub fn of(level: Level) -> Self {
        match level {
            Level::Least | Level::Light => Self::Low,
            Level::Medium | Level::Strong => Self::Medium,
            Level::Full => Self::High,
        }
    }

    /// The limits of this tier.
    #[must_use]
    pub fn config(self) -> StreamingConfig {
        let (memory_budget, upload_bytes_per_frame, texels_per_pixel, file_cache_bytes) = match self
        {
            Self::Low => (24 * MB, 128 * KB, 0.75, 4 * MB),
            Self::Medium => (64 * MB, 256 * KB, 1.0, 8 * MB),
            Self::High => (160 * MB, 512 * KB, 1.0, 16 * MB),
        };
        StreamingConfig {
            settings: Settings { memory_budget, texels_per_pixel, ..Settings::default() },
            upload_bytes_per_frame,
            file_cache_bytes,
            ..StreamingConfig::default()
        }
    }
}

/// The list that `benskin-bake` writes beside the textures.
const MANIFEST: &str = "textures/manifest.toml";

/// Goes beside the `WorldAssetRoot` of a model whose texture streams. Until its files are there,
/// and in a build without them, the model keeps the small texture that it holds itself.
#[derive(Component, Clone, Copy, Debug)]
pub struct ModelTexture {
    /// The name of the model, which is also the folder of its texture.
    pub name: &'static str,
    /// The radius of a ball that holds the model, in metres.
    pub radius: f32,
}

/// The parts of this model are in the world.
#[derive(Component)]
struct Loaded;

/// What the manifest says of one texture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Baked {
    largest: u32,
    transparent: bool,
}

/// The textures of this build. It is empty for a build without them.
#[derive(Resource, Debug, Default)]
struct Manifest(BTreeMap<String, Baked>);

#[derive(Resource)]
struct Reading(Task<Manifest>);

/// Streams the texture of each [`ModelTexture`].
pub struct ModelTexturesPlugin;

impl Plugin for ModelTexturesPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(mark_loaded).add_systems(Startup, read_manifest).add_systems(
            Update,
            (
                finish_reading.run_if(resource_exists::<Reading>),
                stream.run_if(resource_exists::<Manifest>),
            )
                .chain(),
        );
        app.add_systems(
            Update,
            follow_quality.run_if(resource_exists_and_changed::<QualityChoice>),
        );
    }
}

/// Gives the textures the limits of the quality, when the game starts and when the player picks
/// another one.
fn follow_quality(choice: Res<QualityChoice>, mut streams: ResMut<TextureStreams>) {
    streams.set_limits(&TextureTier::of(choice.level()).config());
}

/// Reads the manifest without the asset server, which would log an error in a build without one.
fn read_manifest(mut commands: Commands, assets: Res<AssetServer>) {
    let assets = assets.clone();
    let task = IoTaskPool::get().spawn(async move {
        let mut bytes = Vec::new();
        let Ok(source) = assets.get_source(AssetSourceId::Default) else {
            return Manifest::default();
        };
        let Ok(mut file) = source.reader().read(Path::new(MANIFEST)).await else {
            return Manifest::default();
        };
        if let Err(error) = file.read_to_end(&mut bytes).await {
            warn!("cannot read {MANIFEST}: the models keep their small textures. {error}");
            return Manifest::default();
        }
        parse(&String::from_utf8_lossy(&bytes)).unwrap_or_else(|error| {
            warn!("cannot read {MANIFEST}: the models keep their small textures. {error}");
            Manifest::default()
        })
    });
    commands.insert_resource(Reading(task));
}

fn parse(text: &str) -> Result<Manifest, toml::de::Error> {
    let all: toml::Table = text.parse()?;
    let textures = all.get("textures").and_then(toml::Value::as_table);
    let baked = textures.into_iter().flatten().filter_map(|(name, texture)| {
        let largest = u32::try_from(texture.get("largest")?.as_integer()?).ok()?;
        let transparent = texture.get("transparent").and_then(toml::Value::as_bool);
        Some((name.clone(), Baked { largest, transparent: transparent.unwrap_or(false) }))
    });
    Ok(Manifest(baked.collect()))
}

fn finish_reading(mut commands: Commands, mut reading: ResMut<Reading>) {
    if let Some(manifest) = check_ready(&mut reading.0) {
        commands.insert_resource(manifest);
        commands.remove_resource::<Reading>();
    }
}

fn mark_loaded(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    models: Query<(), With<ModelTexture>>,
) {
    if models.contains(ready.entity) {
        commands.entity(ready.entity).insert(Loaded);
    }
}

/// Every part of a model is drawn with the one texture of the model.
fn stream(
    mut commands: Commands,
    manifest: Res<Manifest>,
    mut streams: ResMut<TextureStreams>,
    models: Query<(Entity, &ModelTexture), With<Loaded>>,
    children: Query<&Children>,
    extras: Query<&GltfExtras>,
    drawn: Query<(), With<Mesh3d>>,
) {
    for (model, &ModelTexture { name, radius }) in &models {
        commands.entity(model).remove::<Loaded>();
        let Some(&baked) = manifest.0.get(name) else { continue };
        let parts = || children.iter_descendants(model);
        let Some(span) = parts().find_map(|part| span_in(&extras.get(part).ok()?.value)) else {
            warn!("{name} does not say how many metres its texture covers: it keeps the small one");
            continue;
        };
        let texture = if baked.transparent {
            streams.add_transparent(name, baked.largest)
        } else {
            streams.add(name, baked.largest)
        };
        for part in parts().filter(|&part| drawn.contains(part)) {
            commands.entity(part).insert(StreamedTexture { texture, span, radius });
        }
    }
}

/// Finds the metres that the texture covers in the extra values of a model, which are JSON.
fn span_in(extras: &str) -> Option<f32> {
    let (_, after) = extras.split_once("\"texture_span_m\"")?;
    let number = after.trim_start().strip_prefix(':')?;
    let number = number.split([',', '}']).next()?.trim();
    number.parse().ok().filter(|span: &f32| span.is_finite() && *span > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_span_is_read_from_the_extra_values_of_a_model() {
        assert_eq!(span_in(r#"{"texture_span_m":2.312}"#), Some(2.312));
        assert_eq!(span_in(r#"{"other": 1, "texture_span_m" : 5.5, "last": 2}"#), Some(5.5));
    }

    #[test]
    fn a_missing_or_impossible_span_is_refused() {
        for extras in ["{}", r#"{"texture_span_m":0}"#, r#"{"texture_span_m":"wide"}"#] {
            assert_eq!(span_in(extras), None, "{extras}");
        }
    }

    #[test]
    fn the_manifest_gives_the_largest_size_and_the_transparency_of_each_texture() {
        let text = "[textures.\"bike\"]\nlargest = 1024\n\n[textures.\"net\"]\nlargest = 512\ntransparent = true\n";
        let manifest = parse(text).unwrap().0;
        assert_eq!(manifest["bike"], Baked { largest: 1024, transparent: false });
        assert_eq!(manifest["net"], Baked { largest: 512, transparent: true });
    }

    /// The memory of the whole game, from `docs/reference/budgets.md`.
    const GAME_MEMORY: usize = 400 * MB;

    #[test]
    fn higher_tier_never_gets_less_memory() {
        let budgets = TextureTier::ALL.map(|tier| tier.config().settings.memory_budget);
        assert!(budgets.is_sorted(), "{budgets:?}");
    }

    #[test]
    fn textures_and_kept_files_take_at_most_half_the_memory_of_the_game() {
        for tier in TextureTier::ALL {
            let config = tier.config();
            let used = config.settings.memory_budget + config.file_cache_bytes;
            assert!(used <= GAME_MEMORY / 2, "{tier:?} takes {used} bytes");
        }
    }

    #[test]
    fn only_a_computer_on_high_gets_the_highest_tier() {
        use benskin_sim::quality::{Platform, Quality};

        let of = |platform| {
            [Quality::Low, Quality::Medium, Quality::High]
                .map(|tier: Quality| TextureTier::of(tier.on(platform)))
        };
        use TextureTier::{High, Low, Medium};
        assert_eq!(of(Platform::Browser), [Low, Medium, Medium]);
        assert_eq!(of(Platform::Phone), [Low, Medium, Medium]);
        assert_eq!(of(Platform::Computer), [Medium, Medium, High]);
    }

    #[test]
    fn lowest_tier_sends_at_most_128_kb_in_a_frame() {
        assert_eq!(TextureTier::Low.config().upload_bytes_per_frame, 128 * KB);
    }

    #[test]
    fn every_tier_always_loads_64_px() {
        assert!(TextureTier::ALL.iter().all(|tier| tier.config().settings.smallest == 64));
    }
}
