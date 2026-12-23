//! [`Files`] through Bevy's asset server: the same code reads a folder on a computer, the
//! package on a phone and a web server in a browser.

use std::{collections::BTreeMap, sync::Arc};

use bevy::{
    asset::{AssetServer, Assets, Handle, LoadState, RenderAssetUsages},
    image::{Image, ImageLoaderSettings},
};

use super::texture_format;
use crate::{
    domain::{encoding::Encoding, streams::TextureId},
    ports::{FileBytes, FileError, FileResult, Files},
};

type Key = (TextureId, u32);

/// What the adapter remembers between two frames.
#[derive(Debug)]
pub struct AssetFilesState {
    root: String,
    encoding: Encoding,
    names: BTreeMap<TextureId, String>,
    /// The textures whose files are not in `encoding`.
    others: BTreeMap<TextureId, Encoding>,
    loading: BTreeMap<Key, Handle<Image>>,
    loaded: BTreeMap<Key, FileBytes>,
    ended: Vec<FileResult>,
}

impl AssetFilesState {
    /// Files under `root`, in the folder of `encoding`.
    #[must_use]
    pub fn new(root: impl Into<String>, encoding: Encoding) -> Self {
        Self {
            root: root.into(),
            encoding,
            names: BTreeMap::new(),
            others: BTreeMap::new(),
            loading: BTreeMap::new(),
            loaded: BTreeMap::new(),
            ended: Vec::new(),
        }
    }

    /// Says in which folder the files of a texture are.
    pub fn name(&mut self, texture: TextureId, name: impl Into<String>) {
        self.names.insert(texture, name.into());
    }

    /// Says that the files of a texture are in `encoding`, and not in the one of the others.
    pub fn encode(&mut self, texture: TextureId, encoding: Encoding) {
        self.others.insert(texture, encoding);
    }

    fn encoding(&self, texture: TextureId) -> Encoding {
        self.others.get(&texture).copied().unwrap_or(self.encoding)
    }

    /// Where the file of one size of a texture is, if the texture has a name.
    #[must_use]
    pub fn path(&self, texture: TextureId, size: u32) -> Option<String> {
        let name = self.names.get(&texture)?;
        Some(format!("{}/{}/{name}/{size}.ktx2", self.root, self.encoding(texture).name()))
    }
}

impl AssetFilesState {
    /// Takes the files that finished loading out of Bevy. Call it once a frame, before the
    /// port is used.
    pub fn collect(&mut self, server: &AssetServer, images: &mut Assets<Image>) {
        let loading: Vec<(Key, Handle<Image>)> =
            self.loading.iter().map(|(key, handle)| (*key, handle.clone())).collect();
        for (key @ (texture, size), handle) in loading {
            let result = match server.load_state(&handle) {
                LoadState::NotLoaded | LoadState::Loading => continue,
                LoadState::Failed(error) => Err(FileError::Unreadable(error.to_string())),
                LoadState::Loaded => self.accept(key, &handle, images).map(|bytes| {
                    self.loaded.insert(key, bytes);
                }),
            };
            self.loading.remove(&key);
            self.ended.push(FileResult { texture, size, result });
        }
    }

    /// Takes a loaded image out of Bevy, and gives its bytes if it is the file that was asked.
    fn accept(
        &self,
        (texture, size): Key,
        handle: &Handle<Image>,
        images: &mut Assets<Image>,
    ) -> Result<FileBytes, FileError> {
        let image = images
            .remove(handle)
            .ok_or_else(|| FileError::Unreadable("the image left the asset server".into()))?;
        let wanted = texture_format(self.encoding(texture));
        let found = image.texture_descriptor.format;
        if found != wanted {
            return Err(FileError::Mismatch(format!("its format is {found:?}, not {wanted:?}")));
        }
        if (image.width(), image.height()) != (size, size) {
            let (width, height) = (image.width(), image.height());
            return Err(FileError::Mismatch(format!("it is {width} by {height} px, not {size}")));
        }
        image.data.map(Arc::new).ok_or_else(|| FileError::Mismatch("it holds no texels".into()))
    }
}

/// [`Files`] for one frame: the state, with the asset server.
pub struct AssetFiles<'frame> {
    /// What the adapter remembers.
    pub state: &'frame mut AssetFilesState,
    /// Bevy's asset server.
    pub server: &'frame AssetServer,
}

impl Files for AssetFiles<'_> {
    fn request(&mut self, texture: TextureId, size: u32) {
        let key = (texture, size);
        if self.state.loaded.contains_key(&key) || self.state.loading.contains_key(&key) {
            return;
        }
        let Some(path) = self.state.path(texture, size) else {
            let result = Err(FileError::Unreadable("the texture has no folder".into()));
            self.state.ended.push(FileResult { texture, size, result });
            return;
        };
        // The file stays out of the graphics chip: its bytes go there in pieces, later.
        let handle = self
            .server
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.asset_usage = RenderAssetUsages::MAIN_WORLD;
                settings.is_srgb = true;
            })
            .load(path);
        self.state.loading.insert(key, handle);
    }

    fn forget(&mut self, texture: TextureId, size: u32) {
        let key = (texture, size);
        self.state.loading.remove(&key);
        self.state.loaded.remove(&key);
        self.state.ended.retain(|ended| (ended.texture, ended.size) != key);
    }

    fn poll(&mut self) -> Vec<FileResult> {
        core::mem::take(&mut self.state.ended)
    }

    fn bytes(&self, texture: TextureId, size: u32) -> Option<FileBytes> {
        self.state.loaded.get(&(texture, size)).cloned()
    }
}
