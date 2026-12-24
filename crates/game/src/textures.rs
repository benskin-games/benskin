//! Which textures stream, and how much each quality tier gives to them. Every texture of a model that
//! the build has in large streams by itself. The streaming is in `benskin-streaming`, which knows
//! nothing about the game.

use std::{collections::BTreeMap, path::Path};

use benskin_sim::quality::Level;
use benskin_streaming::{
    domain::streams::{Settings, TextureId},
    plugin::{StreamedTexture, StreamingConfig, TextureStreams},
};
use bevy::{
    asset::io::AssetSourceId,
    mesh::VertexAttributeValues,
    platform::collections::HashMap,
    prelude::*,
    tasks::{IoTaskPool, Task, futures::check_ready},
    transform::TransformSystems,
};

use crate::quality::QualityChoice;

/// Seconds ahead of the camera that count as already there. At 14 m/s, a size that the bike
/// reaches within a second is loaded before it is needed.
pub const LOOKAHEAD: f32 = 1.0;

const MB: usize = 1024 * 1024;
const KB: usize = 1024;

/// A quality tier, as far as textures go. The maintainer approved the limits of memory on 2026-12-23.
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

    /// How much finer than usual the camera reads the textures. The texels for each pixel leave room
    /// for it. At -1.0, small patterns would start to flicker.
    #[must_use]
    pub fn mip_bias(self) -> f32 {
        if self == Self::High { -0.5 } else { 0.0 }
    }

    /// The limits of this tier.
    #[must_use]
    pub fn config(self) -> StreamingConfig {
        let (memory_budget, upload_bytes_per_frame, texels_per_pixel, file_cache_bytes) = match self
        {
            Self::Low => (24 * MB, 128 * KB, 0.75, 4 * MB),
            Self::Medium => (64 * MB, 256 * KB, 1.0, 8 * MB),
            Self::High => (160 * MB, 512 * KB, 1.5, 16 * MB),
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

/// Streams the large texture of everything that the manifest names. Until its files are there, and in a
/// build without them, a model keeps the small texture that it came with.
pub struct ModelTexturesPlugin;

impl Plugin for ModelTexturesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, read_manifest)
            .add_systems(Update, finish_reading.run_if(resource_exists::<Reading>))
            .add_systems(
                PostUpdate,
                stream.after(TransformSystems::Propagate).run_if(resource_exists::<Manifest>),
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

/// What is known of the materials and the meshes that something showed so far.
#[derive(Default)]
struct Known {
    /// The large texture of each material. Once it streams, the material forgets which file it had.
    materials: HashMap<AssetId<StandardMaterial>, Option<TextureId>>,
    textures: HashMap<String, TextureId>,
    meshes: HashMap<AssetId<Mesh>, Option<Cover>>,
}

/// How the texture lies on a mesh, in the units of the mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Cover {
    /// How much of the surface the whole width of the texture covers.
    span: f32,
    /// How far the mesh reaches from its origin.
    radius: f32,
}

type Painted<'a> = (
    Entity,
    &'a MeshMaterial3d<StandardMaterial>,
    &'a Mesh3d,
    &'a GlobalTransform,
    Has<StreamedTexture>,
);
type Repainted = Or<(Changed<MeshMaterial3d<StandardMaterial>>, Changed<Mesh3d>)>;

/// Streams the texture of whatever shows a material whose file the manifest names, also when it gets
/// another coat.
fn stream(
    mut commands: Commands,
    manifest: Res<Manifest>,
    mut streams: ResMut<TextureStreams>,
    (materials, meshes): (Res<Assets<StandardMaterial>>, Res<Assets<Mesh>>),
    (changed, painted): (Query<Entity, Repainted>, Query<Painted>),
    (mut known, mut waiting): (Local<Known>, Local<Vec<Entity>>),
) {
    if manifest.0.is_empty() {
        return;
    }
    let known = &mut *known;
    let asked: Vec<_> = waiting.drain(..).chain(&changed).collect();
    for entity in asked {
        let Ok((_, paint, mesh, place, streams_now)) = painted.get(entity) else { continue };
        let texture = if let Some(&texture) = known.materials.get(&paint.id()) {
            texture
        } else {
            let Some(material) = materials.get(&paint.0) else {
                waiting.push(entity);
                continue;
            };
            let file = material.base_color_texture.as_ref().and_then(Handle::path);
            let name = file.and_then(|file| name_in(file.path()));
            let texture = name.and_then(|name| {
                let &Baked { largest, transparent } = manifest.0.get(name)?;
                Some(*known.textures.entry(name.to_owned()).or_insert_with(|| {
                    if transparent {
                        streams.add_transparent(name, largest)
                    } else {
                        streams.add(name, largest)
                    }
                }))
            });
            known.materials.insert(paint.id(), texture);
            texture
        };
        let cover = if texture.is_none() {
            None
        } else if let Some(&cover) = known.meshes.get(&mesh.id()) {
            cover
        } else {
            let Some(shape) = meshes.get(&mesh.0) else {
                waiting.push(entity);
                continue;
            };
            let cover = cover(shape);
            known.meshes.insert(mesh.id(), cover);
            cover
        };
        if let (Some(texture), Some(Cover { span, radius })) = (texture, cover) {
            let scale = place.compute_transform().scale.max_element();
            let (span, radius) = (span * scale, radius * scale);
            commands.entity(entity).insert(StreamedTexture { texture, span, radius });
        } else if streams_now {
            commands.entity(entity).remove::<StreamedTexture>();
        }
    }
}

/// The name of the model or of the coat that a texture file belongs to: `zebu-black` for
/// `models/zebu-black-small.png`, and `prop-taxi` for `models/prop-taxi.glb`.
fn name_in(file: &Path) -> Option<&str> {
    let name = file.file_stem()?.to_str()?;
    Some(name.strip_suffix("-small").unwrap_or(name))
}

/// Compares the surface of the mesh with its surface in the texture.
fn cover(mesh: &Mesh) -> Option<Cover> {
    let corners = mesh.try_attribute(Mesh::ATTRIBUTE_POSITION).ok()?.as_float3()?;
    let Ok(VertexAttributeValues::Float32x2(places)) = mesh.try_attribute(Mesh::ATTRIBUTE_UV_0)
    else {
        return None;
    };
    let order: Vec<usize> = match mesh.try_indices() {
        Ok(order) => order.iter().collect(),
        Err(_) => (0..corners.len()).collect(),
    };
    let (mut surface, mut in_texture) = (0.0, 0.0);
    for &[a, b, c] in order.as_chunks().0 {
        let [from, to, other] = [a, b, c].map(|it| corners.get(it).copied().map(Vec3::from));
        surface += (to? - from?).cross(other? - from?).length();
        let [from, to, other] = [a, b, c].map(|it| places.get(it).copied().map(Vec2::from));
        in_texture += (to? - from?).perp_dot(other? - from?).abs();
    }
    let span = (surface / in_texture).sqrt();
    let radius = corners.iter().map(|&it| Vec3::from(it).length()).fold(0.0, f32::max);
    (span.is_finite() && span > 0.0).then_some(Cover { span, radius })
}

#[cfg(test)]
mod tests {
    use benskin_streaming::plugin::StreamingPlugin;

    use super::*;

    #[test]
    fn a_texture_has_the_name_of_its_model_or_its_coat() {
        let name = |file| name_in(Path::new(file));
        assert_eq!(name("models/zebu-black-small.png"), Some("zebu-black"));
        assert_eq!(name("models/prop-taxi.glb"), Some("prop-taxi"));
    }

    #[test]
    fn the_span_is_the_surface_that_the_whole_texture_covers() {
        // Each side of 4 square metres shows the whole texture.
        let side = Mesh::from(Rectangle::new(2.0, 2.0));
        let Cover { span, radius } = cover(&side).unwrap();
        assert!((span - 2.0).abs() < 1e-5 && (radius - 2.0_f32.sqrt()).abs() < 1e-5);
        assert_eq!(cover(&side.with_removed_attribute(Mesh::ATTRIBUTE_UV_0)), None);
    }

    /// A model that gets a coat streams the texture of the coat, and one that gets plain paint none.
    #[test]
    fn what_changes_its_material_changes_its_texture() {
        let mut app = App::new();
        app.add_plugins((
            TaskPoolPlugin::default(),
            bevy::time::TimePlugin,
            AssetPlugin::default(),
        ))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .add_plugins(StreamingPlugin::<StandardMaterial>::default())
        .add_systems(Update, stream);
        let text =
            "[textures.\"zebu\"]\nlargest = 2048\n\n[textures.\"zebu-black\"]\nlargest = 2048\n";
        app.insert_resource(parse(text).unwrap());
        let assets = app.world().resource::<AssetServer>().clone();
        let [zebu, black, plain] = ["zebu-small", "zebu-black-small", "goat-small"].map(|file| {
            let texture = assets.load(format!("models/{file}.png"));
            let material = StandardMaterial { base_color_texture: Some(texture), ..default() };
            app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(material)
        });
        let mesh = app.world_mut().resource_mut::<Assets<Mesh>>().add(Rectangle::default());
        let body = app.world_mut().spawn((Mesh3d(mesh), MeshMaterial3d(zebu.clone()))).id();
        let mut wears = |paint: &Handle<StandardMaterial>| {
            app.world_mut().entity_mut(body).insert(MeshMaterial3d(paint.clone()));
            app.update();
            app.world().get::<StreamedTexture>(body).map(|it| it.texture)
        };
        let first = wears(&zebu);
        assert!(first.is_some());
        let second = wears(&black);
        assert!(second.is_some() && second != first);
        assert_eq!(wears(&plain), None);
        assert_eq!(wears(&zebu), first);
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

    /// A camera that reads finer than the size that is loaded gains nothing.
    #[test]
    fn the_size_that_loads_is_as_fine_as_the_camera_reads() {
        for tier in TextureTier::ALL {
            assert!(tier.config().settings.texels_per_pixel >= 0.75 * (-tier.mip_bias()).exp2());
        }
    }

    #[test]
    fn every_tier_always_loads_64_px() {
        assert!(TextureTier::ALL.iter().all(|tier| tier.config().settings.smallest == 64));
    }
}
