//! How every model takes the light, whoever made it: round things look round, and what people built
//! has fine detail.

use std::collections::HashMap;

use benskin_sim::{quality::Level, soil::Soil};
use bevy::{
    asset::{AssetPath, RenderAssetUsages, embedded_asset, embedded_path},
    mesh::{MeshVertexAttribute, MeshVertexBufferLayoutRef},
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline},
    prelude::*,
    render::{
        RenderApp,
        mesh::allocator::MeshAllocatorSettings,
        render_resource::{
            AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
        },
    },
    shader::{ShaderRef, load_shader_library},
};

use crate::{
    ground::Town,
    quality::{self, QualityChoice},
    round,
    show::dull_light::Dull,
    smooth, soil_look,
    travel::{MapStage, OnEachMap},
    wall_photos::{self, WallPhotos},
};

/// Two faces of a round thing turn less than this from one to the next, in radians: 50 degrees.
pub(crate) const ROUND: f32 = 0.87;

/// The graphics chip keeps many models in one buffer, no larger than this, in bytes. The models of one
/// buffer are one thing to draw. Phones have less memory, and OpenGL on them allows no more than 256 MB.
const MOST_BYTES: u64 = if cfg!(target_os = "android") { 128 } else { 512 } * 1024 * 1024;

/// What a triangle of the town is made of. `finish.wesl` reads its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Stuff {
    /// Nothing that needs detail, such as cloth, plastic or a tyre.
    #[default]
    Plain = 0,
    /// A corrugated metal sheet.
    Sheet = 1,
    /// A board or a post.
    Wood = 2,
    /// A painted or an earth wall.
    Wall = 3,
    /// Leaves.
    Leaves = 4,
    /// Bare concrete.
    Concrete = 5,
    /// Corrugated iron whose ribs are in its file.
    RibbedSheet = 6,
    /// A wall of blocks of concrete without plaster.
    Blocks = 7,
    /// A wall of bricks of red earth.
    Bricks = 8,
    /// A red roof of tiles, or of sheets that look like them.
    Tiles = 9,
    /// A wall of boards that lie on each other.
    Boards = 10,
    /// A pane of glass.
    Glass = 11,
    /// The galvanised steel of a pole.
    Steel = 12,
    /// Painted iron, such as a gate, a drum or the bars of a window.
    Iron = 13,
    /// A window, a shutter or a door that is only painted: `pane.wesl`.
    Pane = 14,
}

/// What the player chose of the detail of the models. The level of the picture decides what is `None`.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ModelDetail {
    /// The ribs, the grain and the stains of what people built.
    pub relief: Option<bool>,
    /// More triangles on round things.
    pub round: Option<bool>,
}

impl ModelDetail {
    /// Whether the relief shows on this level.
    #[must_use]
    pub fn has_relief(self, level: Level) -> bool {
        self.relief.unwrap_or(level >= Level::Light)
    }

    /// Whether round things have more triangles on this level.
    #[must_use]
    pub fn is_round(self, level: Level) -> bool {
        self.round.unwrap_or(level >= Level::Strong)
    }
}

/// The place of a corner on its surface, in metres.
pub(crate) const PLACE: MeshVertexAttribute = Mesh::ATTRIBUTE_UV_0;

/// The material of the town.
pub(crate) type Finished = ExtendedMaterial<StandardMaterial, Finish>;

/// The dust on the walls of a town, linear, where its earth is not black.
const RED_DUST: Vec3 = Vec3::new(0.45, 0.19, 0.08);

/// The fine detail on top of a material.
///
/// Each detailed house has a picture of its own. A strong graphics chip gets all these pictures in one
/// list, so that the houses are one thing to draw and not one each. `finish_parts.wesl` has the same
/// numbers. The standard material has the numbers below 50.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
#[bind_group_data(Dull)]
#[data(50, Show, binding_array(101))]
// The town of a phone has no such pictures, so a list would only cost it time.
#[cfg_attr(not(target_os = "android"), bindless(index_table(range(50..54), binding(100))))]
pub(crate) struct Finish {
    /// Whether it has the cheaper light of a phone: `dull_light.rs`.
    pub(crate) dull: Dull,
    pub(crate) show: Show,
    /// Photos of real walls, roofs and boards, one on each layer: `wall_photos.rs`.
    #[texture(51, dimension = "2d_array")]
    #[sampler(52)]
    pub(crate) photos: Option<Handle<Image>>,
    /// The sides of the models that show from afar: `town_view/facades.rs`.
    #[texture(53, dimension = "2d_array")]
    pub(crate) facades: Option<Handle<Image>>,
}

/// The browser needs the size of a uniform to be a multiple of 16 bytes: here, four numbers.
#[derive(ShaderType, Debug, Clone, Copy)]
pub(crate) struct Show {
    /// How much of the detail shows, from 0 to 1, then the dust on the walls, linear.
    both: Vec4,
    /// The share of the sunlight that the shade takes away, from 0 to 1, then whether the rust and the
    /// dirt have all their detail, then nothing.
    pub(crate) shade: Vec4,
}

impl Default for Show {
    fn default() -> Self {
        Self { both: RED_DUST.extend(0.0).wxyz(), shade: Vec4::ZERO }
    }
}

impl From<&Finish> for Show {
    fn from(finish: &Finish) -> Self {
        finish.show
    }
}

impl MaterialExtension for Finish {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("finish.wesl")).with_source("embedded"),
        )
    }

    fn specialize(
        _: &MaterialExtensionPipeline,
        pipeline: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        key.bind_group_data.tell(pipeline);
        Ok(())
    }
}

impl From<&Finish> for Dull {
    fn from(it: &Finish) -> Self {
        it.dull
    }
}

/// The one material of the whole town.
#[derive(Resource)]
pub(crate) struct TownPaint(pub(crate) Handle<Finished>);

impl FromWorld for TownPaint {
    fn from_world(world: &mut World) -> Self {
        let base = StandardMaterial { perceptual_roughness: 1.0, ..default() };
        let paint = Finished { base, extension: Finish::default() };
        Self(world.resource_mut::<Assets<Finished>>().add(paint))
    }
}

/// Rounds off the models, and holds the material of the town.
pub struct FinishPlugin;

impl Plugin for FinishPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            load_shader_library!(app, "aged.wesl");
            load_shader_library!(app, "finish_parts.wesl");
            load_shader_library!(app, "moss.wesl");
            load_shader_library!(app, "pane.wesl");
            load_shader_library!(app, "patterns.wesl");
            embedded_asset!(app, "finish.wesl");
            app.add_plugins(MaterialPlugin::<Finished>::default());
        } else {
            app.init_resource::<Assets<Finished>>();
        }
        super::sent_probe::build(app);
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            let mut settings = MeshAllocatorSettings::default();
            settings.slab_allocator_settings.max_slab_size = MOST_BYTES;
            render.insert_resource(settings);
        }
        app.init_resource::<TownPaint>()
            .init_resource::<Drawn>()
            .init_resource::<ModelDetail>()
            .init_resource::<WallPhotos>()
            .on_each_map(MapStage::After, || splash_the_earth.run_if(resource_exists::<Town>))
            .add_systems(
                Update,
                (
                    (round_off_the_models, add_triangles)
                        .chain()
                        .run_if(resource_exists::<AssetServer>),
                    wall_photos::show.run_if(
                        resource_exists::<AssetServer>.and_then(resource_exists::<Assets<Image>>),
                    ),
                    show_the_detail.after(wall_photos::show),
                ),
            );
    }
}

/// The parts of the models that no skeleton moves come with flat triangles.
fn round_off_the_models(
    mut added: MessageReader<AssetEvent<Mesh>>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: ResMut<Drawn>,
) {
    for event in added.read() {
        let AssetEvent::Added { id } = event else { continue };
        let is_a_file = assets.get_path(*id).is_some();
        // The town reads its own files: nobody draws them.
        let is_drawn = |mesh: &Mesh| mesh.asset_usage.contains(RenderAssetUsages::RENDER_WORLD);
        if is_a_file
            && meshes.get(*id).is_some_and(is_drawn)
            && let Some(mut mesh) = meshes.get_mut(*id)
        {
            smooth::round_off(&mut mesh, ROUND);
            drawn.new.push(*id);
        }
    }
}

/// The meshes of the models that are drawn.
#[derive(Resource, Default)]
struct Drawn {
    /// Not looked at yet.
    new: Vec<AssetId<Mesh>>,
    /// What they were before they got more triangles, or nothing for those without a round part.
    plain: HashMap<AssetId<Mesh>, Option<Mesh>>,
}

/// Gives round things more triangles, when the tier or the player asks for them. One mesh in each
/// frame, so that no frame takes long.
fn add_triangles(
    tier: Option<Res<QualityChoice>>,
    asked: Res<ModelDetail>,
    mut drawn: ResMut<Drawn>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if asked.is_round(quality::now(tier)) {
        let Some(id) = drawn.new.pop() else { return };
        let Some(plain) = meshes.get(id) else { return };
        let rounder = round::rounder(plain);
        let before = rounder.is_some().then(|| plain.clone());
        drawn.plain.insert(id, before);
        if let (Some(rounder), Some(mut mesh)) = (rounder, meshes.get_mut(id)) {
            *mesh = rounder;
        }
    } else if !drawn.plain.is_empty() {
        for (id, plain) in std::mem::take(&mut drawn.plain) {
            if let (Some(plain), Some(mut mesh)) = (plain, meshes.get_mut(id)) {
                *mesh = plain;
            }
            drawn.new.push(id);
        }
    }
}

/// Without the relief, the town shows plain colours. The same until the photos of the walls are there.
fn show_the_detail(
    tier: Option<Res<QualityChoice>>,
    asked: Res<ModelDetail>,
    paint: Res<TownPaint>,
    mut paints: ResMut<Assets<Finished>>,
) {
    let Some(shown) = paints.get(&paint.0).map(|it| &it.extension) else { return };
    let level = quality::now(tier);
    let has_relief = asked.has_relief(level) && shown.photos.is_some();
    let detail = if has_relief { 1.0 } else { 0.0 };
    // The chip of a phone draws the rust and the dirt with fewer patterns.
    let aged = if level.is_light() { 0.0 } else { 1.0 };
    // The detailed buildings have a material of their own, for the moss on their roofs.
    let others = paints.iter().filter(|(_, it)| {
        let Show { both, shade } = it.extension.show;
        (both.x, shade.y) != (detail, aged)
    });
    for id in others.map(|(id, _)| id).collect::<Vec<_>>() {
        if let Some(mut paint) = paints.get_mut(id) {
            paint.extension.show.both.x = detail;
            paint.extension.show.shade.y = aged;
        }
    }
}

/// The rain splashes the earth of a town up its walls.
fn splash_the_earth(town: Res<Town>, paint: Res<TownPaint>, mut paints: ResMut<Assets<Finished>>) {
    let soils = town.0.soils();
    let is_black = soils.kinds().first() == Some(&Soil::BlackEarth);
    let dust =
        if is_black { soil_look::dust(&soils, Vec2::ZERO).to_linear().to_vec3() } else { RED_DUST };
    if let Some(mut paint) = paints.get_mut(&paint.0) {
        let detail = paint.extension.show.both.x;
        paint.extension.show.both = dust.extend(detail).wxyz();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_level_decides_the_detail_until_the_player_does() {
        let usual = ModelDetail::default();
        assert!(!usual.has_relief(Level::Least) && usual.has_relief(Level::Light));
        assert!(!usual.is_round(Level::Medium) && usual.is_round(Level::Strong));
        let asked = ModelDetail { relief: Some(true), round: Some(false) };
        assert!(asked.has_relief(Level::Least) && !asked.is_round(Level::Full));
    }

    #[test]
    #[cfg(not(target_os = "android"))]
    fn houses_with_their_own_pictures_share_one_list() {
        let list = Finished::bindless_descriptor().map(|it| it.index_tables.into_owned());
        let places: Vec<_> = list.iter().flatten().map(|it| it.indices.clone()).collect();
        // The first is that of the standard material, and the other that of the finish.
        assert_eq!(places.len(), 2, "each house would be a group of its own: {places:?}");
        assert!(places[0].end <= places[1].start, "the lists cover each other: {places:?}");
    }
}
