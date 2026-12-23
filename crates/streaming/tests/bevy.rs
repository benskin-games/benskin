//! The Bevy adapters and the plugin, without a graphics chip: the files are read from memory
//! by Bevy's own asset server and KTX2 reader, and every upload ends at once.
#![expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "the helpers of these tests stop at the first surprise, as the tests do"
)]

use std::{path::Path, time::Duration};

use benskin_bake::{Format, bake, sample};
use benskin_streaming::{
    adapters::asset_files::{AssetFiles, AssetFilesState},
    domain::{encoding::Encoding, streams::TextureId},
    plugin::{
        StreamedTexture, StreamingConfig, StreamingPlugin, StreamingViewer, TextureStreams,
        Viewpoints,
    },
    ports::{
        FileError, Files,
        testkit::{self, FilesCase},
    },
};
use bevy::{
    asset::{
        AssetApp, AssetPlugin, AssetServer, Assets, RenderAssetUsages,
        io::{
            AssetSourceBuilder, AssetSourceId,
            memory::{Dir, MemoryAssetReader},
        },
    },
    image::{CompressedImageFormats, Image, ImageLoader, ImageSampler, ImageType},
    prelude::*,
};

/// An app that reads its assets from memory: two textures baked up to 512 px, one of them
/// without its 512 px file.
fn app() -> App {
    let files = Dir::default();
    for (index, name) in ["whole", "short"].into_iter().enumerate() {
        for file in bake(&sample::texture(index as u32, 512), 512, Format::Bc7).unwrap() {
            if (name, file.size) != ("short", 512) {
                let path = format!("textures/bc7/{name}/{}.ktx2", file.size);
                files.insert_asset(Path::new(&path), file.bytes);
            }
        }
    }
    let uncompressed = bake(&sample::texture(0, 128), 128, Format::Rgba8).unwrap().remove(1);
    files.insert_asset(Path::new("textures/bc7/wrong-format/128.ktx2"), uncompressed.bytes);
    let large = bake(&sample::texture(0, 256), 256, Format::Bc7).unwrap().remove(2);
    files.insert_asset(Path::new("textures/bc7/wrong-size/128.ktx2"), large.bytes);

    for (name, original) in
        [("solid", sample::texture(3, 128)), ("cut-out", sample::cut_out(3, 128))]
    {
        for file in bake(&original, 128, Format::Etc2).unwrap() {
            let path = format!("textures/etc2/{name}/{}.ktx2", file.size);
            files.insert_asset(Path::new(&path), file.bytes);
        }
    }

    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || Box::new(MemoryAssetReader { root: files.clone() })),
    )
    .add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
    .init_asset::<Image>()
    .init_asset::<StandardMaterial>()
    .register_asset_loader(ImageLoader::new(
        CompressedImageFormats::BC | CompressedImageFormats::ETC2,
    ));
    app
}

/// Runs frames until `done`, with time for the asset server to read in the background.
fn run_until(app: &mut App, mut done: impl FnMut(&mut App) -> bool) -> bool {
    for _ in 0..2000 {
        app.update();
        if done(app) {
            return true;
        }
        std::thread::sleep(Duration::from_micros(200));
    }
    false
}

mod asset_files {
    use super::*;

    fn pump<'app>(app: &'app mut App) -> impl FnMut(&mut AssetFiles<'_>) + 'app {
        |files| {
            app.update();
            std::thread::sleep(Duration::from_micros(200));
            let mut images = app.world_mut().resource_mut::<Assets<Image>>();
            files.state.collect(files.server, &mut images);
        }
    }

    fn level_of_128_px() -> Vec<u8> {
        let file = bake(&sample::texture(0, 512), 512, Format::Bc7).unwrap().remove(1);
        Image::from_buffer(
            &file.bytes,
            ImageType::Extension("ktx2"),
            CompressedImageFormats::BC,
            true,
            ImageSampler::Default,
            RenderAssetUsages::MAIN_WORLD,
        )
        .unwrap()
        .data
        .unwrap()
    }

    #[test]
    fn asset_files_follow_the_port() {
        let mut app = app();
        let server = app.world().resource::<AssetServer>().clone();
        let mut state = AssetFilesState::new("textures", Encoding::Bc7);
        state.name(TextureId(1), "whole");
        let mut files = AssetFiles { state: &mut state, server: &server };
        testkit::files(
            &mut files,
            FilesCase {
                pump: &mut pump(&mut app),
                present: (TextureId(1), 128, level_of_128_px()),
                absent: (TextureId(1), 4096),
            },
        );
    }

    fn load(name: &str) -> Result<(), FileError> {
        let mut app = app();
        let server = app.world().resource::<AssetServer>().clone();
        let mut state = AssetFilesState::new("textures", Encoding::Bc7);
        state.name(TextureId(1), name);
        let mut files = AssetFiles { state: &mut state, server: &server };
        files.request(TextureId(1), 128);
        let mut pump = pump(&mut app);
        for _ in 0..2000 {
            pump(&mut files);
            if let Some(ended) = files.poll().pop() {
                return ended.result;
            }
        }
        panic!("the load never ended");
    }

    #[test]
    fn file_in_another_format_is_a_mismatch() {
        assert!(
            matches!(load("wrong-format"), Err(FileError::Mismatch(_))),
            "{:?}",
            load("wrong-format")
        );
    }

    #[test]
    fn file_of_another_size_is_a_mismatch() {
        assert!(
            matches!(load("wrong-size"), Err(FileError::Mismatch(_))),
            "{:?}",
            load("wrong-size")
        );
    }

    #[test]
    fn texture_without_a_folder_is_unreadable() {
        let app = app();
        let server = app.world().resource::<AssetServer>().clone();
        let mut state = AssetFilesState::new("textures", Encoding::Bc7);
        let mut files = AssetFiles { state: &mut state, server: &server };
        files.request(TextureId(9), 128);
        assert!(matches!(
            files.poll().pop().map(|ended| ended.result),
            Some(Err(FileError::Unreadable(_)))
        ));
    }

    #[test]
    fn transparent_texture_is_in_the_same_folder_as_the_others() {
        let mut state = AssetFilesState::new("textures", Encoding::Etc2);
        state.name(TextureId(1), "sign-bar");
        state.encode(TextureId(1), Encoding::Etc2Opacity);
        assert_eq!(
            state.path(TextureId(1), 256).as_deref(),
            Some("textures/etc2/sign-bar/256.ktx2")
        );
    }

    #[test]
    fn path_names_the_format_the_texture_and_the_size() {
        let mut state = AssetFilesState::new("textures", Encoding::Etc2);
        state.name(TextureId(1), "prop-bench");
        assert_eq!(
            state.path(TextureId(1), 256).as_deref(),
            Some("textures/etc2/prop-bench/256.ktx2")
        );
    }
}

mod render_chip {
    use std::collections::BTreeMap;

    use benskin_streaming::{
        adapters::{
            render_chip::{Link, RenderChip, RenderChipState, ToRender, answer_whole},
            texture_format,
        },
        ports::{
            Chip,
            testkit::{ChipCase, chip, parts},
        },
    };

    use super::*;

    /// The main world's half of the adapter, with a render world that answers at once.
    #[test]
    fn render_chip_follows_the_port() {
        let blocks = Encoding::Bc7.blocks();
        let link = Link::new();
        let mut state = RenderChipState::new(blocks, texture_format(Encoding::Bc7), 64, link.main);
        let (mut images, mut materials) =
            (Assets::<Image>::default(), Assets::<StandardMaterial>::default());
        let users = BTreeMap::new();
        let mut adapter = RenderChip {
            state: &mut state,
            images: &mut images,
            materials: &mut materials,
            users: &users,
        };
        let (from_main, to_main) = link.render;
        chip(
            &mut adapter,
            ChipCase { pump: &mut |_| answer_whole(&from_main, &to_main), blocks, smallest: 64 },
        );
    }

    /// The texture of the port's tests is transparent, on a chip where the others are solid.
    #[test]
    fn render_chip_follows_the_port_for_a_transparent_texture() {
        let link = Link::new();
        let (solid, clear) = (Encoding::Etc2, Encoding::Etc2Opacity);
        let mut state = RenderChipState::new(solid.blocks(), texture_format(solid), 64, link.main);
        state.pack(TextureId(1), clear.blocks(), texture_format(clear));
        let (mut images, mut materials) =
            (Assets::<Image>::default(), Assets::<StandardMaterial>::default());
        let users = BTreeMap::new();
        let mut adapter = RenderChip {
            state: &mut state,
            images: &mut images,
            materials: &mut materials,
            users: &users,
        };
        let (from_main, to_main) = link.render;
        chip(
            &mut adapter,
            ChipCase {
                pump: &mut |_| answer_whole(&from_main, &to_main),
                blocks: clear.blocks(),
                smallest: 64,
            },
        );
    }

    #[test]
    fn removed_texture_stops_the_upload_on_its_way() {
        let blocks = Encoding::Bc7.blocks();
        let link = Link::new();
        let mut state = RenderChipState::new(blocks, texture_format(Encoding::Bc7), 64, link.main);
        let (mut images, mut materials) =
            (Assets::<Image>::default(), Assets::<StandardMaterial>::default());
        let users = BTreeMap::new();
        let mut adapter = RenderChip {
            state: &mut state,
            images: &mut images,
            materials: &mut materials,
            users: &users,
        };
        adapter.begin(TextureId(1), 256, parts(blocks, 64, 256)).unwrap();
        adapter.remove(TextureId(1));
        let told: Vec<ToRender> = link.render.0.try_iter().collect();
        assert!(matches!(told.as_slice(), [ToRender::Begin(_), ToRender::Cancel(_)]), "{told:?}");
    }

    #[test]
    fn shown_texture_reaches_every_material_that_uses_it() {
        let blocks = Encoding::Bc7.blocks();
        let link = Link::new();
        let mut state = RenderChipState::new(blocks, texture_format(Encoding::Bc7), 64, link.main);
        let (mut images, mut materials) =
            (Assets::<Image>::default(), Assets::<StandardMaterial>::default());
        let handles = [
            materials.add(StandardMaterial::default()),
            materials.add(StandardMaterial::default()),
        ];
        let users = BTreeMap::from([(TextureId(1), handles.iter().map(Handle::id).collect())]);
        let mut adapter = RenderChip {
            state: &mut state,
            images: &mut images,
            materials: &mut materials,
            users: &users,
        };
        adapter.begin(TextureId(1), 64, parts(blocks, 64, 64)).unwrap();
        answer_whole(&link.render.0, &link.render.1);
        adapter.poll();
        adapter.show(TextureId(1), 64).unwrap();
        let drawn =
            handles.map(|handle| materials.get(&handle).unwrap().base_color_texture.is_some());
        assert_eq!(drawn, [true, true]);
    }
}

mod plugin {
    use super::*;

    struct Scene {
        app: App,
        viewer: Entity,
        material: Handle<StandardMaterial>,
        texture: TextureId,
    }

    /// One object 2 m wide at the origin, drawn with the texture `name`, and a viewer far away.
    fn scene(name: &str) -> Scene {
        scene_on(Encoding::Bc7, |streams| streams.add(name, 512))
    }

    /// The same, on a chip that uses `encoding`, with the texture that `add` adds.
    fn scene_on(encoding: Encoding, add: impl FnOnce(&mut TextureStreams) -> TextureId) -> Scene {
        let mut app = app();
        app.add_plugins(StreamingPlugin::<StandardMaterial>::new(StreamingConfig {
            encoding: Some(encoding),
            ..StreamingConfig::default()
        }));
        let texture = add(&mut app.world_mut().resource_mut::<TextureStreams>());
        let material = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        app.world_mut().spawn((
            Transform::IDENTITY,
            MeshMaterial3d(material.clone()),
            StreamedTexture { texture, span: 2.0, radius: 0.0 },
        ));
        let viewer = app
            .world_mut()
            .spawn((Transform::from_xyz(0.0, 0.0, 500.0), StreamingViewer::new(0.0)))
            .id();
        Scene { app, viewer, material, texture }
    }

    impl Scene {
        /// The size of the image the material draws with, if it has one.
        fn drawn(&mut self) -> Option<u32> {
            let world = self.app.world();
            let material = world.resource::<Assets<StandardMaterial>>().get(&self.material)?;
            let image = material.base_color_texture.as_ref()?;
            world.resource::<Assets<Image>>().get(image).map(Image::width)
        }

        fn move_viewer(&mut self, distance: f32) {
            let mut viewer = self.app.world_mut().entity_mut(self.viewer);
            viewer.insert(Transform::from_xyz(0.0, 0.0, distance));
        }

        fn wait_for(&mut self, size: u32) -> Option<u32> {
            let material = self.material.clone();
            run_until(&mut self.app, |app| {
                let world = app.world();
                let image = world
                    .resource::<Assets<StandardMaterial>>()
                    .get(&material)
                    .and_then(|material| material.base_color_texture.clone());
                image.and_then(|image| {
                    world.resource::<Assets<Image>>().get(&image).map(Image::width)
                }) == Some(size)
            });
            self.drawn()
        }
    }

    /// The size drawn from close, the format on the chip, and the bytes the rules count.
    fn on_a_phone(add: impl FnOnce(&mut TextureStreams) -> TextureId) -> (u32, String, usize) {
        let mut scene = scene_on(Encoding::Etc2, add);
        scene.move_viewer(4.0);
        let size = scene.wait_for(128).unwrap_or(0);
        let world = scene.app.world();
        let format = world
            .resource::<Assets<StandardMaterial>>()
            .get(&scene.material)
            .and_then(|material| material.base_color_texture.as_ref())
            .and_then(|image| world.resource::<Assets<Image>>().get(image))
            .map_or(String::new(), |image| format!("{:?}", image.texture_descriptor.format));
        (size, format, world.resource::<TextureStreams>().memory())
    }

    fn bytes_of_64_and_128_px(encoding: Encoding) -> usize {
        encoding.blocks().chain_bytes(64) + encoding.blocks().chain_bytes(128)
    }

    #[test]
    fn solid_texture_takes_4_bits_a_texel_on_a_phone() {
        assert_eq!(
            on_a_phone(|streams| streams.add("solid", 128)),
            (128, "Etc2Rgb8UnormSrgb".into(), bytes_of_64_and_128_px(Encoding::Etc2))
        );
    }

    #[test]
    fn transparent_texture_keeps_its_opacity_on_a_phone() {
        assert_eq!(
            on_a_phone(|streams| streams.add_transparent("cut-out", 128)),
            (128, "Etc2Rgba8UnormSrgb".into(), bytes_of_64_and_128_px(Encoding::Etc2Opacity))
        );
    }

    #[test]
    fn transparent_texture_on_a_computer_loads_as_any_other() {
        let mut scene = scene_on(Encoding::Bc7, |streams| streams.add_transparent("whole", 512));
        assert_eq!(scene.wait_for(64), Some(64));
    }

    #[test]
    fn transparent_texture_added_as_solid_is_never_drawn_wrong() {
        let (size, format, _) = on_a_phone(|streams| streams.add("cut-out", 128));
        assert_eq!((size, format), (0, String::new()));
    }

    #[test]
    fn far_object_is_drawn_with_its_smallest_size() {
        assert_eq!(scene("whole").wait_for(64), Some(64));
    }

    #[test]
    fn close_object_is_drawn_with_the_size_it_needs() {
        let mut scene = scene("whole");
        scene.move_viewer(4.0);
        assert_eq!(scene.wait_for(512), Some(512));
    }

    #[test]
    fn far_again_object_is_drawn_with_its_smallest_size_again() {
        let mut scene = scene("whole");
        scene.move_viewer(4.0);
        scene.wait_for(512);
        scene.move_viewer(500.0);
        assert_eq!(scene.wait_for(64), Some(64));
    }

    #[test]
    fn object_with_a_missing_file_is_drawn_with_the_size_under_it() {
        let mut scene = scene("short");
        scene.move_viewer(4.0);
        assert_eq!(scene.wait_for(256), Some(256));
    }

    #[test]
    fn object_keeps_a_texture_in_every_frame_once_it_has_one() {
        let mut scene = scene("whole");
        scene.wait_for(64);
        for frame in 0..400 {
            scene.move_viewer(if frame % 100 < 50 { 4.0 } else { 300.0 });
            scene.app.update();
            assert!(scene.drawn().is_some(), "no texture in frame {frame}");
        }
    }

    #[test]
    fn textures_are_ready_once_each_has_its_smallest_size() {
        let mut scene = scene("whole");
        let before = scene.app.world().resource::<TextureStreams>().is_ready();
        scene.wait_for(64);
        assert_eq!(
            (before, scene.app.world().resource::<TextureStreams>().is_ready()),
            (false, true)
        );
    }

    #[test]
    fn size_shown_follows_what_is_drawn() {
        let mut scene = scene("whole");
        scene.move_viewer(4.0);
        scene.wait_for(512);
        assert_eq!(scene.app.world().resource::<TextureStreams>().shown(scene.texture), 512);
    }

    #[test]
    fn object_added_later_is_drawn_with_the_size_shown_now() {
        let mut scene = scene("whole");
        scene.move_viewer(4.0);
        scene.wait_for(512);
        let late = scene
            .app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        scene.app.world_mut().spawn((
            Transform::from_xyz(0.0, 0.0, -900.0),
            MeshMaterial3d(late.clone()),
            StreamedTexture { texture: scene.texture, span: 2.0, radius: 0.0 },
        ));
        scene.app.update();
        scene.material = late;
        assert_eq!(scene.drawn(), Some(512));
    }

    #[test]
    fn removed_texture_takes_no_memory() {
        let mut scene = scene("whole");
        scene.wait_for(64);
        scene.app.world_mut().resource_mut::<TextureStreams>().remove(scene.texture);
        scene.app.update();
        assert_eq!(scene.app.world().resource::<TextureStreams>().memory(), 0);
    }

    fn new_material(scene: &mut Scene) -> Handle<StandardMaterial> {
        scene
            .app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default())
    }

    fn frames(scene: &mut Scene, count: u32) {
        for _ in 0..count {
            scene.app.update();
            std::thread::sleep(Duration::from_micros(200));
        }
    }

    #[test]
    fn material_put_on_the_object_later_gets_the_texture() {
        let mut scene = scene("whole");
        scene.wait_for(64);
        let later = new_material(&mut scene);
        let object = scene
            .app
            .world_mut()
            .query_filtered::<Entity, With<StreamedTexture>>()
            .single(scene.app.world())
            .unwrap();
        scene.app.world_mut().entity_mut(object).insert(MeshMaterial3d(later.clone()));
        frames(&mut scene, 3);
        scene.material = later;
        assert_eq!(scene.drawn(), Some(64));
    }

    #[test]
    fn object_that_gets_its_material_after_its_texture_is_drawn_with_it() {
        let mut scene = scene("whole");
        scene.wait_for(64);
        let later = new_material(&mut scene);
        let object = scene
            .app
            .world_mut()
            .spawn((
                Transform::IDENTITY,
                StreamedTexture { texture: scene.texture, span: 2.0, radius: 0.0 },
            ))
            .id();
        frames(&mut scene, 3);
        scene.app.world_mut().entity_mut(object).insert(MeshMaterial3d(later.clone()));
        frames(&mut scene, 3);
        scene.material = later;
        assert_eq!(scene.drawn(), Some(64));
    }

    #[test]
    fn material_that_arrives_after_the_object_gets_the_texture() {
        let mut scene = scene("whole");
        scene.wait_for(64);
        let reserved = scene.app.world().resource::<Assets<StandardMaterial>>().reserve_handle();
        scene.app.world_mut().spawn((
            Transform::IDENTITY,
            MeshMaterial3d(reserved.clone()),
            StreamedTexture { texture: scene.texture, span: 2.0, radius: 0.0 },
        ));
        frames(&mut scene, 3);
        scene
            .app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .insert(&reserved, StandardMaterial::default())
            .unwrap();
        frames(&mut scene, 3);
        scene.material = reserved;
        assert_eq!(scene.drawn(), Some(64));
    }

    #[test]
    fn object_pointed_at_another_texture_is_drawn_with_that_one() {
        let mut scene = scene("whole");
        scene.move_viewer(4.0);
        scene.wait_for(512);
        let other = scene.app.world_mut().resource_mut::<TextureStreams>().add("short", 512);
        let object = scene
            .app
            .world_mut()
            .query_filtered::<Entity, With<StreamedTexture>>()
            .single(scene.app.world())
            .unwrap();
        scene.app.world_mut().entity_mut(object).insert(StreamedTexture {
            texture: other,
            span: 2.0,
            radius: 0.0,
        });
        assert_eq!(scene.wait_for(256), Some(256));
    }

    #[test]
    fn same_name_added_twice_is_one_texture() {
        let mut scene = scene("whole");
        let again = scene.app.world_mut().resource_mut::<TextureStreams>().add("whole", 512);
        assert_eq!(again, scene.texture);
    }

    #[test]
    fn texture_added_twice_stays_until_it_is_removed_twice() {
        let mut scene = scene("whole");
        scene.app.world_mut().resource_mut::<TextureStreams>().add("whole", 512);
        scene.wait_for(64);
        scene.app.world_mut().resource_mut::<TextureStreams>().remove(scene.texture);
        frames(&mut scene, 3);
        let after_one = scene.app.world().resource::<TextureStreams>().memory();
        scene.app.world_mut().resource_mut::<TextureStreams>().remove(scene.texture);
        frames(&mut scene, 3);
        let after_two = scene.app.world().resource::<TextureStreams>().memory();
        assert!(after_one > 0 && after_two == 0, "{after_one} then {after_two}");
    }

    #[test]
    fn textures_are_ready_when_one_has_no_smallest_file() {
        let mut scene = scene("whole");
        scene.app.world_mut().resource_mut::<TextureStreams>().add("no-such-texture", 512);
        scene.wait_for(64);
        let ready =
            run_until(&mut scene.app, |app| app.world().resource::<TextureStreams>().is_ready());
        assert!(ready);
    }

    #[test]
    fn textures_are_not_ready_just_after_one_is_added() {
        let mut scene = scene("whole");
        scene.wait_for(64);
        scene.app.world_mut().resource_mut::<TextureStreams>().add("short", 512);
        assert!(!scene.app.world().resource::<TextureStreams>().is_ready());
    }

    #[test]
    fn object_that_moves_away_a_little_is_drawn_with_a_middle_size() {
        let mut scene = scene("whole");
        scene.move_viewer(4.0);
        scene.wait_for(512);
        scene.move_viewer(12.0);
        assert_eq!(scene.wait_for(256), Some(256));
    }

    #[test]
    fn viewpoints_tell_how_fast_the_viewer_moves() {
        let mut scene = scene("whole");
        scene.app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(100),
        ));
        scene.app.update();
        scene.app.update();
        scene.move_viewer(499.0);
        scene.app.update();
        let viewpoints = scene.app.world().resource::<Viewpoints>();
        let velocity = viewpoints.0[0].0.velocity;
        assert!((velocity - Vec3::new(0.0, 0.0, -10.0)).length() < 0.01, "{velocity}");
    }

    #[test]
    fn app_without_assets_runs_and_streams_nothing() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin)).add_plugins(StreamingPlugin::<
            StandardMaterial,
        >::new(
            StreamingConfig::default(),
        ));
        app.world_mut().resource_mut::<TextureStreams>().add("whole", 512);
        app.update();
        app.update();
        assert_eq!(app.world().resource::<TextureStreams>().memory(), 0);
    }

    #[test]
    fn viewpoints_tell_where_the_viewer_is() {
        let mut scene = scene("whole");
        scene.app.update();
        let viewpoints = scene.app.world().resource::<Viewpoints>();
        assert_eq!(
            viewpoints.0.first().map(|(viewpoint, _)| viewpoint.position),
            Some(Vec3::new(0.0, 0.0, 500.0))
        );
    }
}
