//! The files of the models, and which are loaded.

use std::sync::{Mutex, PoisonError};

use bevy::{
    gltf::Gltf,
    platform::collections::{HashMap, HashSet},
    prelude::*,
};

use super::{Model, Ready};

/// The files, and what is made of them once.
#[derive(Resource, Default)]
pub(crate) struct Models {
    pub(super) files: HashMap<Model, Handle<Gltf>>,
    /// Asked for, and not loading yet.
    pub(super) wanted: Mutex<HashSet<Model>>,
    pub(super) ready: HashMap<Model, Ready>,
    pub(super) coats: HashMap<(Model, usize), Handle<StandardMaterial>>,
}

impl Models {
    /// Whether the file of this model is loaded. The first ask starts to load it: a browser must not
    /// download, or keep in memory, someone whom the player never meets.
    pub(crate) fn ask_for(&self, model: Model) -> bool {
        let is_ready = self.ready.contains_key(&model);
        if !is_ready && !self.files.contains_key(&model) {
            self.wanted.lock().unwrap_or_else(PoisonError::into_inner).insert(model);
        }
        is_ready
    }

    /// The place of a movement in the graph of a model.
    pub(crate) fn movement(&self, model: Model, name: &str) -> Option<AnimationNodeIndex> {
        self.ready.get(&model)?.movements.get(name).copied()
    }
}
