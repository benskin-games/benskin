//! Water on the ground and in the air: what makes a wet street shine, a puddle mirror the sky, and
//! the drops next to the camera fade out.

use std::path::PathBuf;

use bevy::{
    asset::{AssetPath, embedded_asset, embedded_path},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

/// How rough the water of a puddle is, from 0 for a mirror to 1. A mirror would show each lamp as
/// one bright dot.
const PUDDLE_ROUGHNESS: f32 = 0.2;
/// The water of a puddle, without the sky in it. It differs from every ground, so that a rider sees
/// it at any hour.
const PUDDLE: Color = Color::srgb(0.2, 0.32, 0.43);

/// Any ground that can be wet.
pub(crate) type Wet = ExtendedMaterial<StandardMaterial, Water>;

/// The water on top of a material, and what covers the ground below it. `wet.wesl` reads it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub(crate) struct Water {
    #[uniform(100)]
    pub(crate) sheet: Sheet,
    #[uniform(100)]
    pub(crate) land: Land,
    /// What covers the ground at each metre of the map.
    #[texture(101)]
    #[sampler(102)]
    pub(crate) cover: Option<Handle<Image>>,
    /// Small stones, cracks and stains, which repeat.
    #[texture(103)]
    #[sampler(104)]
    pub(crate) grain: Option<Handle<Image>>,
}

/// The colours of the ground, and the part of the map that the cover shows.
#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Land {
    pub(crate) dust: LinearRgba,
    pub(crate) red_earth: LinearRgba,
    pub(crate) wet_earth: LinearRgba,
    pub(crate) asphalt: LinearRgba,
    pub(crate) paint: LinearRgba,
    pub(crate) sand: LinearRgba,
    pub(crate) grass: LinearRgba,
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
    /// 1 for a puddle, 0 for the ground.
    pub(crate) puddle: f32,
    pub(crate) unused: f32,
}

impl Sheet {
    /// A puddle without rain.
    pub(crate) const PUDDLE: Self = Self { film: 1.0, rain: 0.0, puddle: 1.0, unused: 0.0 };
}

impl MaterialExtension for Water {
    fn fragment_shader() -> ShaderRef {
        embedded(embedded_path!("wet.wesl"))
    }
}

/// Rain or dust in the air.
pub(crate) type InTheAir = ExtendedMaterial<StandardMaterial, FadesNear>;

/// Hides what is next to the camera. `shower.wesl` does it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub(crate) struct FadesNear {}

impl MaterialExtension for FadesNear {
    fn fragment_shader() -> ShaderRef {
        embedded(embedded_path!("shower.wesl"))
    }
}

fn embedded(path: PathBuf) -> ShaderRef {
    ShaderRef::Path(AssetPath::from_path_buf(path).with_source("embedded"))
}

/// Ground of this material that no water covers yet.
pub(crate) fn dry(base: StandardMaterial, land: Land) -> Wet {
    Wet { base, extension: Water { land, ..default() } }
}

/// The water of a puddle.
pub(crate) fn puddle() -> Wet {
    let base = StandardMaterial {
        base_color: PUDDLE,
        perceptual_roughness: PUDDLE_ROUGHNESS,
        ..default()
    };
    Wet { base, extension: Water { sheet: Sheet::PUDDLE, ..default() } }
}

/// Draws wet ground, and rain and dust in the air.
pub(crate) struct WetPlugin;

impl Plugin for WetPlugin {
    fn build(&self, app: &mut App) {
        // A test has nothing to draw with.
        if app.world().contains_resource::<AssetServer>() {
            embedded_asset!(app, "wet.wesl");
            embedded_asset!(app, "shower.wesl");
            app.add_plugins(MaterialPlugin::<Wet>::default())
                .add_plugins(MaterialPlugin::<InTheAir>::default());
        } else {
            app.init_resource::<Assets<Wet>>().init_resource::<Assets<InTheAir>>();
        }
    }
}
