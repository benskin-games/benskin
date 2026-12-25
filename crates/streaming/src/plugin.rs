//! The Bevy plugin: it puts the adapters behind the ports and runs one frame of streaming in
//! each frame of the game.

mod limits;
mod viewer;

use std::{
    collections::BTreeMap,
    marker::PhantomData,
    sync::{
        Mutex, PoisonError,
        mpsc::{Receiver, Sender},
    },
};

use bevy::{
    app::{App, Plugin, PostUpdate, SubApp},
    asset::{AssetId, AssetServer, Assets},
    ecs::{
        resource::Resource,
        schedule::IntoScheduleConfigs,
        system::{Query, Res, ResMut},
    },
    image::{CompressedImageFormatSupport, CompressedImageFormats, Image},
    pbr::{MeshMaterial3d, StandardMaterial},
    render::{Render, RenderApp, RenderSystems, render_asset::prepare_assets, texture::GpuImage},
    time::{Real, Time},
    transform::TransformSystems,
};
pub use viewer::{StreamedTexture, StreamingViewer, Viewpoints};
use viewer::{find_viewpoints, see_textures};

use crate::{
    adapters::{
        asset_files::{AssetFiles, AssetFilesState},
        render_chip::{
            FromRender, Link, NoRenderWorld, RenderChip, RenderChipState, TextureSlot, ToRender,
            UploadCount, UploadLimit, Uploads, answer_at_once, write_pieces,
        },
        texture_format,
    },
    cache::{CachedFiles, FileCache},
    domain::{
        encoding::Encoding,
        streams::{Settings, Streams, TextureId},
    },
    usecase::step,
};

/// The limits of one quality tier, for the rules and for the adapters.
#[derive(Clone, Debug, PartialEq)]
pub struct StreamingConfig {
    /// The limits the rules follow.
    pub settings: Settings,
    /// The most bytes sent to the graphics chip in one frame.
    pub upload_bytes_per_frame: usize,
    /// The most bytes of dropped files kept in memory for the next ask.
    pub file_cache_bytes: usize,
    /// The folder of the files, under Bevy's asset folder.
    pub root: String,
    /// The format of the files. Without one, the plugin picks it from what the chip reads.
    pub encoding: Option<Encoding>,
}

impl Default for StreamingConfig {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            upload_bytes_per_frame: 256 * 1024,
            file_cache_bytes: 8 * 1024 * 1024,
            root: "textures".into(),
            encoding: None,
        }
    }
}

/// Streams the textures of materials of kind `M`.
pub struct StreamingPlugin<M: TextureSlot = StandardMaterial> {
    /// The limits of the quality tier.
    pub config: StreamingConfig,
    material: PhantomData<fn() -> M>,
}

impl<M: TextureSlot> StreamingPlugin<M> {
    /// A plugin with these limits.
    #[must_use]
    pub fn new(config: StreamingConfig) -> Self {
        Self { config, material: PhantomData }
    }
}

impl Default for StreamingPlugin<StandardMaterial> {
    fn default() -> Self {
        Self::new(StreamingConfig::default())
    }
}

impl<M: TextureSlot> Plugin for StreamingPlugin<M> {
    fn build(&self, app: &mut App) {
        let link = Link::new();
        let count = UploadCount::default();
        let limit = UploadLimit::new(self.config.upload_bytes_per_frame);
        app.insert_resource(TextureStreams {
            config: self.config.clone(),
            next: 0,
            names: BTreeMap::new(),
            added: Vec::new(),
            removed: Vec::new(),
            link: Some(Mutex::new(link.main)),
            running: None,
            uploads: count.clone(),
            upload_limit: limit.clone(),
        })
        .init_resource::<Viewpoints>()
        .add_systems(
            PostUpdate,
            (find_viewpoints, see_textures, run_one_frame::<M>)
                .chain()
                .after(TransformSystems::Propagate),
        );

        app.add_systems(PostUpdate, answer_at_once.after(run_one_frame::<M>));
        match app.get_sub_app_mut(RenderApp) {
            Some(render) => write_in(render, Uploads::new(link.render, limit, count)),
            // Without a render world, as in a test, every texture is whole at once. `finish`
            // looks again, for an app that adds its render world after this plugin.
            None => {
                app.insert_resource(NoRenderWorld::new(link.render));
            }
        }
    }

    fn finish(&self, app: &mut App) {
        if app.get_sub_app(RenderApp).is_none() {
            return;
        }
        let Some(waiting) = app.world_mut().remove_resource::<NoRenderWorld>() else {
            return;
        };
        let TextureStreams { uploads, upload_limit, .. } = app.world().resource();
        let uploads = Uploads::new(waiting.into_link(), upload_limit.clone(), uploads.clone());
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            write_in(render, uploads);
        }
    }
}

/// Gives the render world the textures to write, and the system that writes them.
fn write_in(render: &mut SubApp, uploads: Uploads) {
    render.insert_resource(uploads).add_systems(
        Render,
        write_pieces.in_set(RenderSystems::PrepareAssets).after(prepare_assets::<GpuImage>),
    );
}

/// Every streamed texture. Add a texture here, then put [`StreamedTexture`] on what uses it.
#[derive(Resource)]
pub struct TextureStreams {
    config: StreamingConfig,
    next: u32,
    /// Each folder that was added, with its texture and how many times it was added.
    names: BTreeMap<String, (TextureId, u32)>,
    added: Vec<Added>,
    removed: Vec<TextureId>,
    link: Option<Mutex<(Sender<ToRender>, Receiver<FromRender>)>>,
    running: Option<Running>,
    uploads: UploadCount,
    upload_limit: UploadLimit,
}

/// A texture that waits for the next frame to join the others.
struct Added {
    texture: TextureId,
    name: String,
    largest: u32,
    transparent: bool,
}

/// The rules and the adapters, once the format of the files is known.
struct Running {
    encoding: Encoding,
    streams: Streams,
    files: AssetFilesState,
    cache: FileCache,
    chip: RenderChipState,
}

impl TextureStreams {
    /// Adds the texture whose files are in the folder `name`, up to `largest` pixels. For a
    /// texture that the manifest calls transparent, use [`TextureStreams::add_transparent`].
    ///
    /// A folder that is added again gives the same texture, with the largest size of the
    /// first time. It then stays until it is removed as many times as it was added.
    pub fn add(&mut self, name: impl Into<String>, largest: u32) -> TextureId {
        self.add_as(name.into(), largest, false)
    }

    /// Adds a texture as [`TextureStreams::add`] does, with transparency. On a phone its files
    /// take 8 bits a texel, not 4. Its material must also ask Bevy to draw transparency, with
    /// its alpha mode.
    ///
    /// The manifest that `benskin-bake` writes says which textures are transparent. A texture
    /// added the wrong way does not load on a phone: its files are not in the format expected.
    pub fn add_transparent(&mut self, name: impl Into<String>, largest: u32) -> TextureId {
        self.add_as(name.into(), largest, true)
    }

    fn add_as(&mut self, name: String, largest: u32, transparent: bool) -> TextureId {
        if let Some((texture, uses)) = self.names.get_mut(&name) {
            *uses += 1;
            return *texture;
        }
        let texture = TextureId(self.next);
        self.next += 1;
        self.names.insert(name.clone(), (texture, 1));
        self.added.push(Added { texture, name, largest, transparent });
        texture
    }

    /// Removes a texture, and frees what it holds once every [`TextureStreams::add`] of it
    /// has its remove.
    pub fn remove(&mut self, texture: TextureId) {
        let Some((name, uses)) = self
            .names
            .iter_mut()
            .find_map(|(name, (id, uses))| (*id == texture).then_some((name, uses)))
        else {
            return;
        };
        *uses -= 1;
        if *uses > 0 {
            return;
        }
        let name = name.clone();
        self.names.remove(&name);
        self.added.retain(|added| added.texture != texture);
        self.removed.push(texture);
    }

    /// The size a texture is drawn with, in pixels. It is 0 before its smallest size is on
    /// the graphics chip.
    #[must_use]
    pub fn shown(&self, texture: TextureId) -> u32 {
        self.running.as_ref().map_or(0, |running| running.streams.shown(texture))
    }

    /// Whether nothing is left to wait for: every texture has at least its smallest size on the
    /// graphics chip, or failed to load it. A game shows its loading screen until then. A
    /// texture that failed has [`TextureStreams::shown`] at 0, and is tried again later.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.added.is_empty()
            && self.running.as_ref().is_some_and(|running| running.streams.is_ready())
    }

    /// The bytes that textures take on the graphics chip, with those on their way to it.
    #[must_use]
    pub fn memory(&self) -> usize {
        self.running.as_ref().map_or(0, |running| running.streams.memory())
    }

    /// The format of the files, once the plugin knows what the chip reads. A transparent
    /// texture uses [`Encoding::with_transparency`] of it.
    #[must_use]
    pub fn encoding(&self) -> Option<Encoding> {
        self.running.as_ref().map(|running| running.encoding)
    }

    /// How many bytes went to the graphics chip.
    #[must_use]
    pub fn uploads(&self) -> &UploadCount {
        &self.uploads
    }

    /// The limits these textures follow.
    #[must_use]
    pub fn config(&self) -> &StreamingConfig {
        &self.config
    }
}

/// What the adapters need from Bevy. An app may lack any of them.
type BevyAssets<'world, M> = (
    Option<Res<'world, AssetServer>>,
    Option<ResMut<'world, Assets<Image>>>,
    Option<ResMut<'world, Assets<M>>>,
);

fn run_one_frame<M: TextureSlot>(
    mut streams: ResMut<TextureStreams>,
    time: Res<Time<Real>>,
    support: Option<Res<CompressedImageFormatSupport>>,
    assets: BevyAssets<M>,
    users: Query<(&StreamedTexture, &MeshMaterial3d<M>)>,
) {
    // An app without assets, as in a test of something else, streams nothing.
    let (Some(server), Some(mut images), Some(mut materials)) = assets else {
        return;
    };
    let streams = &mut *streams;
    if streams.running.is_none() {
        let encoding = streams.config.encoding.or_else(|| {
            let reads = support.as_ref()?.0;
            Some(Encoding::for_chip(
                reads.contains(CompressedImageFormats::BC),
                reads.contains(CompressedImageFormats::ETC2),
            ))
        });
        let Some(encoding) = encoding else {
            return;
        };
        let Some(link) = streams.link.take() else {
            return;
        };
        let link = link.into_inner().unwrap_or_else(PoisonError::into_inner);
        let settings = streams.config.settings;
        streams.running = Some(Running {
            encoding,
            streams: Streams::new(settings, encoding.blocks()),
            files: AssetFilesState::new(streams.config.root.clone(), encoding),
            cache: FileCache::new(streams.config.file_cache_bytes),
            chip: RenderChipState::new(
                encoding.blocks(),
                texture_format(encoding),
                settings.smallest,
                link,
            ),
        });
    }
    let Some(running) = &mut streams.running else {
        return;
    };
    for Added { texture, name, largest, transparent } in streams.added.drain(..) {
        running.files.name(texture, name);
        let encoding =
            if transparent { running.encoding.with_transparency() } else { running.encoding };
        if encoding != running.encoding {
            running.files.encode(texture, encoding);
            running.chip.pack(texture, encoding.blocks(), texture_format(encoding));
        }
        running.streams.add_packed(texture, largest, encoding.blocks());
    }
    for texture in streams.removed.drain(..) {
        running.streams.remove(texture);
    }

    let mut by_texture: BTreeMap<TextureId, Vec<AssetId<M>>> = BTreeMap::new();
    for (streamed, material) in &users {
        by_texture.entry(streamed.texture).or_default().push(material.0.id());
    }
    running.files.collect(&server, &mut images);
    let mut files = CachedFiles {
        cache: &mut running.cache,
        inner: AssetFiles { state: &mut running.files, server: &server },
    };
    let mut chip = RenderChip {
        state: &mut running.chip,
        images: &mut images,
        materials: &mut materials,
        users: &by_texture,
    };
    step(&mut running.streams, &mut files, &mut chip, time.elapsed_secs_f64());

    // A material may arrive after its object, change, or move to another texture. Each one
    // that does not draw with the size shown now is pointed at it.
    for (streamed, material) in &users {
        let Some(image) = running.chip.image(streamed.texture) else {
            continue;
        };
        let behind = materials.get(&material.0).is_some_and(|material| {
            let has = material.streamed();
            has != Some(&image) && !running.chip.keeps_its_own(streamed.texture, has)
        });
        if behind && let Some(mut material) = materials.get_mut(&material.0) {
            material.set_streamed(image);
        }
    }
}
