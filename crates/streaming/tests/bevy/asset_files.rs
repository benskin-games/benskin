//! Files through the asset server.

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
    assert!(matches!(load("wrong-size"), Err(FileError::Mismatch(_))), "{:?}", load("wrong-size"));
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
    assert_eq!(state.path(TextureId(1), 256).as_deref(), Some("textures/etc2/sign-bar/256.ktx2"));
}

#[test]
fn path_names_the_format_the_texture_and_the_size() {
    let mut state = AssetFilesState::new("textures", Encoding::Etc2);
    state.name(TextureId(1), "prop-bench");
    assert_eq!(state.path(TextureId(1), 256).as_deref(), Some("textures/etc2/prop-bench/256.ktx2"));
}
