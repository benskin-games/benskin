//! The files of each look: their names, how they open, and what they hold.

use std::{collections::HashMap, f32::consts::FRAC_PI_2};

use bevy::{
    asset::RenderAssetUsages,
    ecs::system::SystemParam,
    gltf::{Gltf, GltfLoaderSettings, GltfMaterial, GltfMesh, GltfNode},
    prelude::*,
};

use super::copies::light_copy;
use crate::town_look::{Look, Part};

/// The files of one look, on their way.
pub(super) type Files = Vec<(&'static str, Handle<Gltf>)>;

/// Pieces of a model, and where each one stands in it.
pub(super) type Pieces = Vec<(Mesh, Transform)>;

/// What the files of a look hold. Nothing of it is made yet.
#[derive(Default)]
pub(super) struct Raw {
    /// The models that it is made of, each with the picture that holds its colours.
    pub(super) models: HashMap<&'static str, (Pieces, Image)>,
    pub(super) textured: Option<RawTextured>,
}

/// The whole model and the light copy of something with a texture, and that texture.
pub(super) struct RawTextured {
    pub(super) whole: Pieces,
    pub(super) light: Pieces,
    pub(super) texture: Handle<Image>,
    pub(super) rolling: Option<RawRolling>,
}

/// The parts of a vehicle whose wheels turn.
pub(super) struct RawRolling {
    pub(super) frame: Pieces,
    pub(super) wheel: Mesh,
    /// The middle of each wheel.
    pub(super) at: Vec<Vec3>,
}

/// The files of the models that `look` is made of, without a texture of its own.
fn painted(look: Look) -> impl Iterator<Item = &'static str> {
    // The game grows a plant by itself.
    let parts = if look.is_plant() { Vec::new() } else { look.parts() };
    parts.into_iter().filter_map(|part| match part {
        Part::Model(name, _) => Some(name),
        Part::Plain(..) => None,
    })
}

/// The names of all the files of `look`.
#[cfg(test)]
pub(super) fn names(look: Look) -> impl Iterator<Item = &'static str> {
    let painted = painted(look).flat_map(|name| [Some(name), light_copy(name)]).flatten();
    painted.chain(look.textured().into_iter().flatten())
}

/// Starts to load the files of `look`.
pub(super) fn open(look: Look, assets: &AssetServer) -> Files {
    let open = |name, materials| {
        // The graphics chip never needs these meshes: only what is made of them.
        let file = assets
            .load_builder()
            .with_settings(move |settings: &mut GltfLoaderSettings| {
                settings.load_meshes = RenderAssetUsages::MAIN_WORLD;
                settings.load_materials = materials;
            })
            .load(format!("models/{name}.glb"));
        (name, file)
    };
    let painted = painted(look).flat_map(|name| [Some(name), light_copy(name)]).flatten();
    let painted = painted.map(|name| open(name, RenderAssetUsages::MAIN_WORLD));
    let textured = look.textured().into_iter().flatten();
    // `mipmaps.rs` reads these pictures.
    let textured = textured.map(|name| open(name, RenderAssetUsages::default()));
    painted.chain(textured).collect()
}

/// Whether each of these files is there, or never comes.
pub(super) fn are_settled(files: &Files, assets: &AssetServer) -> bool {
    files.iter().all(|(_, file)| {
        let state = assets.recursive_dependency_load_state(file);
        state.is_loaded() || state.is_failed()
    })
}

/// Everything that a file brings.
#[derive(SystemParam)]
pub(super) struct Shelf<'w> {
    scenes: Res<'w, Assets<Gltf>>,
    nodes: Res<'w, Assets<GltfNode>>,
    shapes: Res<'w, Assets<GltfMesh>>,
    materials: Res<'w, Assets<GltfMaterial>>,
    meshes: Res<'w, Assets<Mesh>>,
    images: Res<'w, Assets<Image>>,
}

impl Shelf<'_> {
    /// Takes what `look` needs out of its files. What is missing is left out, and the log says so.
    pub(super) fn read(&self, look: Look, files: &Files) -> Raw {
        let file = |name: &str| files.iter().find(|it| it.0 == name).map(|it| &it.1);
        let mut raw = Raw::default();
        if let Some([whole, light]) = look.textured() {
            raw.textured = file(whole).zip(file(light)).and_then(|it| self.textured(it.0, it.1));
            if raw.textured.is_none() {
                missing(whole);
            }
        }
        for name in painted(look) {
            if raw.models.contains_key(name) {
                continue;
            }
            let Some((model, image)) = file(name).and_then(|file| self.painted(file)) else {
                missing(name);
                continue;
            };
            if let Some(light) = light_copy(name) {
                // It has no texture of its own.
                let copy = file(light).map(|file| self.pieces(file, |_| true));
                match copy.filter(|it| !it.is_empty()) {
                    Some(copy) => drop(raw.models.insert(light, (copy, image.clone()))),
                    None => missing(light),
                }
            }
            raw.models.insert(name, (model, image));
        }
        raw
    }

    /// The first mesh of a file and the picture with its colours.
    fn painted(&self, file: &Handle<Gltf>) -> Option<(Pieces, Image)> {
        let shape = self.shapes.get(self.scenes.get(file)?.meshes.first()?)?.primitives.first()?;
        let mesh = self.meshes.get(&shape.mesh)?.clone();
        let image = self.images.get(&self.texture(file)?)?.clone();
        Some((vec![(mesh, Transform::IDENTITY)], image))
    }

    fn textured(&self, whole: &Handle<Gltf>, light: &Handle<Gltf>) -> Option<RawTextured> {
        let [near, far] = [whole, light].map(|file| self.pieces(file, |_| true));
        let texture = self.texture(whole)?;
        let is_whole = !near.is_empty() && !far.is_empty();
        let rolling = self.rolling(whole);
        is_whole.then_some(RawTextured { whole: near, light: far, texture, rolling })
    }

    fn texture(&self, file: &Handle<Gltf>) -> Option<Handle<Image>> {
        let shape = self.shapes.get(self.scenes.get(file)?.meshes.first()?)?.primitives.first()?;
        self.materials.get(shape.material.as_ref()?)?.base_color_texture.clone()
    }

    fn named(&self, file: &Handle<Gltf>) -> impl Iterator<Item = &GltfNode> {
        let nodes = self.scenes.get(file).into_iter().flat_map(|scene| &scene.nodes);
        nodes.filter_map(|node| self.nodes.get(node))
    }

    fn mesh_of(&self, node: &GltfNode) -> Option<Mesh> {
        let shape = self.shapes.get(node.mesh.as_ref()?)?.primitives.first()?;
        self.meshes.get(&shape.mesh).cloned()
    }

    fn pieces(&self, file: &Handle<Gltf>, has: impl Fn(&str) -> bool) -> Pieces {
        let nodes = self.named(file).filter(|node| has(&node.name));
        nodes.filter_map(|node| Some((self.mesh_of(node)?, node.transform))).collect()
    }

    fn rolling(&self, file: &Handle<Gltf>) -> Option<RawRolling> {
        let is_wheel = |name: &str| name.starts_with("wheel");
        let wheels: Vec<_> = self.named(file).filter(|node| is_wheel(&node.name)).collect();
        let left = wheels.iter().find(|node| node.name == "wheel_rear_left")?;
        let turn = turned();
        let at = wheels.iter().map(|node| turn * node.transform.translation).collect();
        let frame = self.pieces(file, |name| !is_wheel(name));
        Some(RawRolling { frame, wheel: self.mesh_of(left)?, at })
    }
}

/// The front of a vehicle is at `-x` in its file.
pub(super) fn turned() -> Quat {
    Quat::from_rotation_y(FRAC_PI_2)
}

fn missing(name: &str) {
    error!(
        "cannot load models/{name}.glb: a plain box stands in for it. Install the game again, or restore the file from git."
    );
}
