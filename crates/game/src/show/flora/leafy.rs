//! The material of everything that grows.

use bevy::{
    asset::{AssetPath, embedded_asset, embedded_path},
    light::NotShadowCaster,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline},
    prelude::*,
    render::{
        render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
        renderer::RenderDevice,
    },
    shader::{ShaderRef, load_shader_library},
};

use super::{
    clear::ClearPlugin,
    hidden::{Draws, HiddenPlugin, Way},
    portrait,
    room::{Shapes, Solid, measure},
    sheet::{self, Sheet},
    touch::{PLACES, TouchPlugin},
};
use crate::{
    ground::Town,
    quality::{self, QualityChoice},
    show::dull_light::Dull,
    town_look::Look,
    travel::{MapStage, OnEachMap},
    work::Work,
};
use benskin_sim::quality::{Level, Platform};

/// Leaves, grass and bark.
pub(crate) type Leafy = ExtendedMaterial<StandardMaterial, Wind>;

/// Moves the corners of a plant in the wind and where somebody touches it, and darkens what lies in the
/// shade. `leafy.wesl` does it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
#[bind_group_data(Way)]
pub(crate) struct Wind {
    /// Whether it has the cheaper light of a phone: `dull_light.rs`.
    pub(crate) dull: Dull,
    /// Whether it draws shapes and light together: `hidden.rs`.
    pub(super) draws: Draws,
    /// The share of the sunlight that the shade takes away, from 0 to 1. Then how the map lies in the
    /// country, as in [`Laid`](benskin_sim::country::Laid): how far it is turned, and where its zero is.
    #[uniform(100)]
    pub(crate) shade: Vec4,
    /// 1 where bark has a relief. Then how far the player is from a camera that follows them, or 0:
    /// `clear.rs`.
    #[uniform(100)]
    pub(super) bark: Vec4,
    /// The middle of what the player bends, how far it reaches, and how far a plant is that still bends.
    #[uniform(100)]
    pub(super) around: Vec4,
    /// Where the player was, and how far a plant is bent there: `touch.rs`.
    #[uniform(100)]
    pub(super) trail: [Vec4; PLACES],
}

impl MaterialExtension for Wind {
    fn fragment_shader() -> ShaderRef {
        Self::vertex_shader()
    }

    fn vertex_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("leafy.wesl")).with_source("embedded"),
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

impl From<&Wind> for Dull {
    fn from(it: &Wind) -> Self {
        it.dull
    }
}

/// The pictures of plants that stand far away.
pub(crate) type Portrait = ExtendedMaterial<StandardMaterial, Turning>;

/// Turns a picture of a plant to the camera, and darkens it in the shade. `portrait.wesl` does it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
#[bind_group_data(Dull)]
pub(crate) struct Turning {
    /// Whether it has the cheaper light of a phone: `dull_light.rs`.
    pub(crate) dull: Dull,
    /// As in [`Wind`].
    #[uniform(100)]
    pub(crate) shade: Vec4,
}

impl MaterialExtension for Turning {
    fn vertex_shader() -> ShaderRef {
        Self::fragment_shader()
    }

    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("portrait.wesl")).with_source("embedded"),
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

impl From<&Turning> for Dull {
    fn from(it: &Turning) -> Self {
        it.dull
    }
}

/// The two materials of all plants.
#[derive(Resource, Clone)]
pub(crate) struct PlantPaint {
    pub(crate) leaves: Handle<Leafy>,
    pub(crate) portraits: Handle<Portrait>,
}

/// Paints the picture of the leaves.
pub(crate) struct FloraPlugin;

impl Plugin for FloraPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            embedded_asset!(app, "leafy.wesl");
            embedded_asset!(app, "portrait.wesl");
            load_shader_library!(app, "breeze.wesl");
            load_shader_library!(app, "wood.wesl");
            app.add_plugins((
                MaterialPlugin::<Leafy>::default(),
                MaterialPlugin::<Portrait>::default(),
            ));
        } else {
            app.init_resource::<Assets<Leafy>>().init_resource::<Assets<Portrait>>();
        }
        app.init_resource::<PlantPaint>()
            .add_plugins((TouchPlugin, ClearPlugin, HiddenPlugin))
            .init_resource::<Shapes>()
            .init_resource::<Solid>()
            .add_systems(PreUpdate, hang_pictures.run_if(|it: Res<Album>| !it.is_painted()))
            .add_systems(Update, carve)
            .on_each_map(MapStage::Now, || (measure, lay_the_wind));
    }
}

/// The gusts cross the country, so that no leaf jumps when the next map takes over.
fn lay_the_wind(
    town: Res<Town>,
    paint: Res<PlantPaint>,
    mut leaves: ResMut<Assets<Leafy>>,
    mut portraits: ResMut<Assets<Portrait>>,
) {
    let laid = town.0.region.laid();
    let lie = |shade: &mut Vec4| *shade = Vec4::new(shade.x, laid.turn, laid.at.0, laid.at.1);
    if let Some(mut paint) = leaves.get_mut(&paint.leaves) {
        lie(&mut paint.extension.shade);
    }
    if let Some(mut paint) = portraits.get_mut(&paint.portraits) {
        lie(&mut paint.extension.shade);
    }
}

/// Gives the bark a relief on a computer, on the levels that can pay for it.
fn carve(
    choice: Option<Res<QualityChoice>>,
    paint: Res<PlantPaint>,
    mut leaves: ResMut<Assets<Leafy>>,
) {
    // The bench can stand for a phone, so ask the choice first.
    let platform = choice.as_ref().map_or_else(Platform::of_this_build, |it| it.platform);
    let has_room = platform.is_computer();
    let carved = f32::from(u8::from(has_room && quality::now(choice) >= Level::Strong));
    let is_new = |leaf: &Leafy| leaf.extension.bark.x.to_bits() != carved.to_bits();
    if leaves.get(&paint.leaves).is_some_and(is_new)
        && let Some(mut leaf) = leaves.get_mut(&paint.leaves)
    {
        leaf.extension.bark.x = carved;
    }
}

/// The pictures of whole plants. Another thread paints them while the first plants grow.
#[derive(Resource)]
pub(crate) enum Album {
    /// What to paint them with.
    Planned(Sheet),
    InWork(Work<Image>),
    Done,
}

impl Album {
    pub(crate) fn is_painted(&self) -> bool {
        matches!(self, Self::Done)
    }
}

/// Until the pictures are there, nothing of them shows. Without a graphics chip, as in a test, nobody
/// paints them.
fn hang_pictures(
    mut album: ResMut<Album>,
    chip: Option<Res<RenderDevice>>,
    paint: Res<PlantPaint>,
    mut images: ResMut<Assets<Image>>,
    mut portraits: ResMut<Assets<Portrait>>,
) {
    let is_ready = match &*album {
        Album::Planned(_) => true,
        Album::InWork(work) => work.is_ready(),
        Album::Done => false,
    };
    if !is_ready {
        return;
    }
    let work = match std::mem::replace(&mut *album, Album::Done) {
        Album::InWork(work) => work,
        Album::Planned(sheet) => {
            if let Some(chip) = chip {
                let largest = chip.limits().max_texture_dimension_2d;
                *album = Album::InWork(Work::start(move || portrait::album(&sheet, largest)));
            }
            return;
        }
        Album::Done => return,
    };
    let picture = images.add(work.finish());
    if let Some(mut portrait) = portraits.get_mut(&paint.portraits) {
        portrait.base.base_color = Color::WHITE;
        portrait.base.base_color_texture = Some(picture);
    }
}

impl PlantPaint {
    /// Gives a plant of the town its material. From far, that is the one of the pictures, if this plant
    /// has some.
    pub(crate) fn put_on<'a, 'w>(
        &self,
        thing: &'a mut EntityCommands<'w>,
        look: Look,
        is_far: bool,
    ) -> &'a mut EntityCommands<'w> {
        if is_far && portrait::frame(look).is_some() {
            thing.insert((MeshMaterial3d(self.portraits.clone()), NotShadowCaster))
        } else {
            thing.insert(MeshMaterial3d(self.leaves.clone()))
        }
    }
}

impl FromWorld for PlantPaint {
    fn from_world(world: &mut World) -> Self {
        let side = match Platform::of_this_build() {
            Platform::BuiltInChip | Platform::Computer => 2048,
            Platform::Phone | Platform::Browser => 1024,
        };
        let picture = world.get_resource_mut::<Assets<Image>>().map(|mut images| {
            let picture = sheet::picture(side);
            (Sheet::of(&picture), images.add(picture))
        });
        let (sheet, picture) = picture.unzip();
        world.insert_resource(sheet.map_or(Album::Done, Album::Planned));
        let base = |color: Color, picture: Option<Handle<Image>>| StandardMaterial {
            base_color: color,
            base_color_texture: picture,
            alpha_mode: AlphaMode::AlphaToCoverage,
            perceptual_roughness: 0.85,
            reflectance: 0.2,
            // Both sides of a leaf take the light of its crown.
            cull_mode: None,
            ..default()
        };
        let leaves = Leafy { base: base(Color::WHITE, picture), extension: Wind::default() };
        let portraits = Portrait { base: base(Color::NONE, None), extension: Turning::default() };
        Self {
            leaves: world.resource_mut::<Assets<Leafy>>().add(leaves),
            portraits: world.resource_mut::<Assets<Portrait>>().add(portraits),
        }
    }
}
