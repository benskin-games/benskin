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

/// Any ground that can be wet.
pub(crate) type Wet = ExtendedMaterial<StandardMaterial, Water>;

/// The water on top of a material. `wet.wesl` reads it.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub(crate) struct Water {
    #[uniform(100)]
    pub(crate) sheet: Sheet,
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

pub(crate) fn embedded(path: PathBuf) -> ShaderRef {
    ShaderRef::Path(AssetPath::from_path_buf(path).with_source("embedded"))
}

/// Ground of this material that no water covers yet.
pub(crate) fn dry(base: StandardMaterial) -> Wet {
    Wet { base, extension: Water::default() }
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
