//! Water on the ground and in the air: what makes a wet street shine, and the drops next to
//! the camera fade out.

use std::path::PathBuf;

use benskin_sim::soil::MOST_SOILS;
use bevy::{
    asset::{AssetPath, embedded_asset, embedded_path},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    },
    shader::{ShaderRef, load_shader_library},
};

use crate::{
    show::{beams::Beams, dry_ground::Dry, dull_light::Dull},
    soil_look::Look,
};

/// Any ground that can be wet.
pub(crate) type Wet = ExtendedMaterial<StandardMaterial, Water>;

/// WebGL2 allows 16 pictures in one shader. Bevy takes the others, so none is free here: a new
/// picture must be a layer of one of these.
///
/// The water on top of a material, and what covers the ground below it. `wet.wesl` reads it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
#[bind_group_data(Kind)]
pub(crate) struct Water {
    /// Whether it has the cheaper light of a phone: `dull_light.rs`.
    pub(crate) dull: Dull,
    #[uniform(100)]
    pub(crate) sheet: Sheet,
    #[uniform(100)]
    pub(crate) land: Land,
    /// What covers the ground at each metre of the map, then the paint of the roads and the grass.
    #[texture(101, dimension = "2d_array")]
    #[sampler(102)]
    pub(crate) cover: Option<Handle<Image>>,
    /// Small stones, cracks and stains, which repeat.
    #[texture(103)]
    #[sampler(104)]
    pub(crate) grain: Option<Handle<Image>>,
    #[uniform(100)]
    pub(crate) gloss: Gloss,
    /// The lamps that light it.
    #[uniform(100)]
    pub(crate) beams: Beams,
    /// The waves around the player.
    #[texture(105)]
    #[sampler(106)]
    pub(crate) waves: Option<Handle<Image>>,
    /// What the camera under the water sees.
    #[texture(107)]
    #[sampler(108)]
    pub(crate) mirror: Option<Handle<Image>>,
    /// How much of each kind of earth lies where.
    #[texture(110)]
    pub(crate) soils: Option<Handle<Image>>,
    /// Photos of real ground, one on each layer.
    #[texture(111, dimension = "2d_array")]
    pub(crate) photos: Option<Handle<Image>>,
}

/// The colours of the ground, and the part of the map that the cover shows.
#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Land {
    pub(crate) dust: LinearRgba,
    pub(crate) asphalt: LinearRgba,
    /// The grey of concrete. In place of its alpha: 1 once the photos are there, else 0.
    pub(crate) paving: LinearRgba,
    pub(crate) paint: LinearRgba,
    pub(crate) sand: LinearRgba,
    pub(crate) grass: LinearRgba,
    /// The kinds of earth of the map.
    pub(crate) soils: [Look; MOST_SOILS],
    /// The place of the first texel, along `x` and `z`.
    pub(crate) from: Vec2,
    /// How many texels the cover has along `x` and `z`: 0 for a material without a cover.
    pub(crate) size: Vec2,
}

/// The browser needs the size of a uniform to be a multiple of 16 bytes: here, four numbers.
#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Sheet {
    /// How wet the ground is, from 0 when dry to 1 when soaked.
    pub(crate) film: f32,
    /// How hard it rains, from 0 to 1.
    pub(crate) rain: f32,
    /// How strong the wind is, from 0 to 1.
    pub(crate) wind: f32,
    /// The share of the sunlight that the shade takes away, from 0 to 1: `sun_map.rs`.
    pub(crate) shade: f32,
}

/// The waves and the mirror on any water. `water.rs` sets it.
#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Gloss {
    /// Width of the square around the player where the water moves, in metres: 0 without one.
    pub(crate) span: f32,
    /// 1 when the picture of the mirror is there, else 0.
    pub(crate) mirrors: f32,
    /// The height of the water that the picture is right for.
    pub(crate) level: f32,
    /// 1 for the finest ground, which only a graphics card can pay for, else 0.
    pub(crate) rich: f32,
}

impl MaterialExtension for Water {
    fn fragment_shader() -> ShaderRef {
        embedded(embedded_path!("wet.wesl"))
    }

    fn specialize(
        _: &MaterialExtensionPipeline,
        pipeline: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        key.bind_group_data.dull.tell(pipeline);
        key.bind_group_data.dry.tell(pipeline);
        Ok(())
    }
}

/// Which of its shaders a ground needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Kind {
    dull: Dull,
    dry: Dry,
}

impl From<&Water> for Dull {
    fn from(it: &Water) -> Self {
        it.dull
    }
}

impl From<&Water> for Kind {
    fn from(it: &Water) -> Self {
        Self { dull: it.dull, dry: it.into() }
    }
}

/// Rain or dust in the air.
pub(crate) type InTheAir = ExtendedMaterial<StandardMaterial, FadesNear>;

/// Hides what is next to the camera, and some of the drops of a light rain. `shower.wesl` does it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub(crate) struct FadesNear {
    /// The share of the streaks that show, from 0 to 1, then nothing. A browser needs four numbers.
    #[uniform(100)]
    pub(crate) shown: Vec4,
}

impl MaterialExtension for FadesNear {
    fn fragment_shader() -> ShaderRef {
        embedded(embedded_path!("shower.wesl"))
    }
}

pub(crate) fn embedded(path: PathBuf) -> ShaderRef {
    ShaderRef::Path(AssetPath::from_path_buf(path).with_source("embedded"))
}

/// Ground of this material that no water covers yet.
pub(crate) fn dry(base: StandardMaterial, land: Land) -> Wet {
    Wet { base, extension: Water { land, ..default() } }
}

/// Draws wet ground, and rain and dust in the air.
pub(crate) struct WetPlugin;

impl Plugin for WetPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            // The test of the settings page loads assets, but it has no shaders.
            if app.world().contains_resource::<Assets<Shader>>() {
                load_shader_library!(app, "country.wesl");
                load_shader_library!(app, "street_water.wesl");
                load_shader_library!(app, "beams.wesl");
                load_shader_library!(app, "ground_parts.wesl");
                load_shader_library!(app, "ground_stones.wesl");
                load_shader_library!(app, "ground.wesl");
                load_shader_library!(app, "plain_ground.wesl");
                load_shader_library!(app, "runoff.wesl");
            }
            embedded_asset!(app, "wet.wesl");
            embedded_asset!(app, "shower.wesl");
            app.add_plugins(MaterialPlugin::<Wet>::default())
                .add_plugins(MaterialPlugin::<InTheAir>::default());
        } else {
            app.init_resource::<Assets<Wet>>().init_resource::<Assets<InTheAir>>();
        }
    }
}
