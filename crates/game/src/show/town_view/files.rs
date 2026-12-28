//! The files of each look: their names, how they open, and what they hold.

use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages,
    ecs::system::SystemParam,
    gltf::{Gltf, GltfLoaderSettings},
    prelude::*,
};

use super::{
    Rolling, afar,
    dusty::dusty,
    food,
    light_copies::{is_food, light_copy},
    parts::{BEFORE, Models},
    pictures::Pictures,
};
use crate::town_look::{Look, Part, Worn};

/// The files of one look, on their way.
pub(super) type Files = Vec<(&'static str, Handle<Gltf>)>;

/// What the files of a look hold. Nothing of it is made yet.
#[derive(Default)]
pub(super) struct Raw {
    /// The models that it is made of, each with the picture that holds its colours.
    pub(super) models: HashMap<&'static str, (Mesh, Image)>,
    pub(super) textured: Option<RawTextured>,
    /// What shows from far.
    pub(super) afar: Option<afar::Copy>,
    /// What its food wears.
    pub(super) skin: Option<StandardMaterial>,
}

/// The whole model and the light copy of something with a texture, and what both look like.
pub(super) struct RawTextured {
    pub(super) whole: Mesh,
    pub(super) light: Mesh,
    pub(super) paint: StandardMaterial,
    /// The picture that it wears, if it has one of its own.
    pub(super) picture: Option<Image>,
    /// Its wheels and its lamps, when it has some.
    pub(super) rolling: Option<Rolling<Mesh>>,
}

impl RawTextured {
    fn moved(self, place: Transform) -> Self {
        let [whole, light] = [self.whole, self.light].map(|mesh| mesh.transformed_by(place));
        Self { whole, light, ..self }
    }

    /// The same vehicle with the dust of the roads on it.
    pub(super) fn dusty(self) -> Self {
        let [whole, light] = [self.whole, self.light].map(dusty);
        let rolling = self.rolling.map(|it| Rolling { frame: dusty(it.frame), ..it });
        Self { whole, light, rolling, ..self }
    }

    /// Adds another model with the same texture.
    fn add(&mut self, other: &Self) {
        for (mesh, more) in [(&mut self.whole, &other.whole), (&mut self.light, &other.light)] {
            if let Err(problem) = mesh.merge(more) {
                error!("cannot join two models with the same texture: {problem}");
            }
        }
    }
}

/// The files of the models that `look` is made of, without a texture of its own.
fn painted(look: Look) -> impl Iterator<Item = &'static str> {
    // The game grows a plant by itself, and `textured` names the goods with a picture.
    let has_no_parts = look.is_plant() || look.is_spread_goods();
    let parts = if has_no_parts { Vec::new() } else { look.parts() };
    parts.into_iter().filter_map(|part| match part {
        Part::Model(name, _) => Some(name),
        Part::Plain(..) => None,
    })
}

/// The models of the town that something else also draws, straight from their files: `alone.rs`, the
/// police checks and the bars. Their light copies count too.
const ALSO_DRAWN: [&str; 13] = [
    "prop-basket-peppers",
    "prop-basket-tomatoes",
    "prop-branch",
    "prop-chair-blue",
    "prop-chair-white",
    "prop-cooking-fire",
    "prop-cooking-pot",
    "prop-crate-mangoes",
    "prop-crate-oranges",
    "prop-parasol-yellow",
    "prop-plastic-table",
    "prop-traffic-cone",
    "prop-crate-tomatoes",
];

/// Whether something else draws this file as it is.
pub(super) fn is_also_drawn(file: &str) -> bool {
    ALSO_DRAWN.iter().any(|&whole| file == whole || light_copy(whole) == Some(file))
}

/// Starts to load a file.
///
/// The graphics chip never needs its meshes: only what is made of them. But whoever loads a file last
/// decides for all who use it. So a file that something else draws stays on the chip, or that thing
/// would vanish from the street.
fn load(file: &str, materials: RenderAssetUsages, assets: &AssetServer) -> Handle<Gltf> {
    let (meshes, materials) = if is_also_drawn(file) {
        (RenderAssetUsages::default(), RenderAssetUsages::default())
    } else {
        (RenderAssetUsages::MAIN_WORLD, materials)
    };
    assets
        .load_builder()
        .with_settings(move |settings: &mut GltfLoaderSettings| {
            settings.load_meshes = meshes;
            settings.load_materials = materials;
        })
        .load(format!("models/{file}.glb"))
}

/// Starts to load the files of `look`.
pub(super) fn open(look: Look, assets: &AssetServer) -> Files {
    let load = |file: &str, materials| load(file, materials, assets);
    let open = |name: &'static str, materials| (name, load(name, materials));
    let painted = painted(look).flat_map(|name| [Some(name), light_copy(name)]).flatten();
    let painted = painted.map(|name| open(name, RenderAssetUsages::MAIN_WORLD));
    let mut textured: Vec<_> = look.textured().into_iter().flat_map(|it| it.files).collect();
    textured.sort_unstable();
    textured.dedup();
    // `mipmaps.rs` reads these pictures.
    let textured = textured.into_iter().map(|name| open(name, RenderAssetUsages::default()));
    let afar =
        afar::file_of(look).map(|file| (afar::NAME, load(&file, RenderAssetUsages::default())));
    painted.chain(textured).chain(afar).collect()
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
    models: Models<'w>,
    images: Res<'w, Assets<Image>>,
    pictures: ResMut<'w, Pictures>,
    colours: Res<'w, food::Colours>,
}

impl Shelf<'_> {
    /// Takes what `look` needs out of its files. What is missing is left out, and the log says so.
    pub(super) fn read(&mut self, look: Look, files: &Files) -> Raw {
        let file = |name: &str| files.iter().find(|it| it.0 == name).map(|it| &it.1);
        let mut raw = Raw::default();
        for Worn { files: [whole, light], place } in look.textured() {
            let new = file(whole).zip(file(light)).and_then(|it| self.textured(it.0, it.1));
            let Some(new) = new.map(|it| it.moved(place)) else {
                missing(whole);
                continue;
            };
            match &mut raw.textured {
                Some(all) => all.add(&new),
                None => raw.textured = Some(new),
            }
        }
        for name in painted(look) {
            if raw.models.contains_key(name) {
                continue;
            }
            let Some((model, image)) = file(name).and_then(|file| self.painted(name, file)) else {
                missing(name);
                continue;
            };
            if let Some(light) = light_copy(name) {
                // Without a texture of its own, it wears that of the whole model.
                let borrowed = |file| Some((self.models.join(file, |_| true)?, image.clone()));
                match file(light).and_then(|it| self.painted(name, it).or_else(|| borrowed(it))) {
                    Some(copy) => drop(raw.models.insert(light, copy)),
                    None => missing(light),
                }
            }
            raw.models.insert(name, (model, image));
        }
        raw.afar = afar::read(look, files, &self.models);
        if painted(look).any(is_food) {
            raw.skin = Some(food::skin(self.pictures.paint(food::PICTURE, &self.images)));
        }
        raw
    }

    /// The first mesh of a file and the picture with its colours.
    fn painted(&self, name: &str, file: &Handle<Gltf>) -> Option<(Mesh, Image)> {
        if is_food(name) {
            return Some((self.models.join(file, |_| true)?, self.colours.of_the_skins()));
        }
        let (mesh, material) = self.models.single(file)?;
        Some((mesh.clone(), self.images.get(material.base_color_texture.as_ref()?)?.clone()))
    }

    /// A model without a picture of its own wears the one that its material is named after.
    fn textured(&mut self, whole: &Handle<Gltf>, light: &Handle<Gltf>) -> Option<RawTextured> {
        let own = self.models.paint_of(whole);
        let shared = || Some(self.pictures.paint(self.models.named(whole)?, &self.images));
        let picture = own.as_ref().and_then(|it| it.base_color_texture.as_ref());
        let picture = picture.and_then(|it| self.images.get(it)).cloned();
        Some(RawTextured {
            picture,
            whole: self.models.join(whole, |_| true)?,
            light: self.models.join(light, |_| true)?,
            paint: own.or_else(shared)?,
            rolling: self.models.rolling(whole, BEFORE[0]),
        })
    }
}

fn missing(name: &str) {
    error!(
        "cannot load models/{name}.glb: a plain box stands in for it. Install the game again, or restore the file from git."
    );
}
