//! The material of everything that grows.

use bevy::{
    asset::{AssetPath, embedded_asset, embedded_path},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use super::{
    room::{Shapes, Solid, measure},
    sheet,
};
use crate::travel::{MapStage, OnEachMap};
use benskin_sim::quality::Platform;

/// Leaves, grass and bark.
pub(crate) type Leafy = ExtendedMaterial<StandardMaterial, Wind>;

/// Moves the corners of a plant, and darkens what lies in the shade. `leafy.wesl` does it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub(crate) struct Wind {
    /// The share of the sunlight that the shade takes away, from 0 to 1, then nothing.
    #[uniform(100)]
    pub(crate) shade: Vec4,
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
}

/// The one material of all plants.
#[derive(Resource)]
pub(crate) struct PlantPaint(pub(crate) Handle<Leafy>);

/// Paints the picture of the leaves.
pub(crate) struct FloraPlugin;

impl Plugin for FloraPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            embedded_asset!(app, "leafy.wesl");
            app.add_plugins(MaterialPlugin::<Leafy>::default());
        } else {
            app.init_resource::<Assets<Leafy>>();
        }
        app.init_resource::<PlantPaint>()
            .init_resource::<Shapes>()
            .init_resource::<Solid>()
            .on_each_map(MapStage::Now, || measure);
    }
}

impl FromWorld for PlantPaint {
    fn from_world(world: &mut World) -> Self {
        let side = match Platform::of_this_build() {
            Platform::Computer => 2048,
            Platform::Phone | Platform::Browser => 1024,
        };
        let picture = world.get_resource_mut::<Assets<Image>>();
        let picture = picture.map(|mut images| images.add(sheet::picture(side)));
        let base = StandardMaterial {
            base_color_texture: picture,
            alpha_mode: AlphaMode::AlphaToCoverage,
            perceptual_roughness: 0.85,
            reflectance: 0.2,
            // Both sides of a leaf take the light of its crown.
            cull_mode: None,
            ..default()
        };
        let paint = Leafy { base, extension: Wind::default() };
        Self(world.resource_mut::<Assets<Leafy>>().add(paint))
    }
}
