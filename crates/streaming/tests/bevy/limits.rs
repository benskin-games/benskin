//! Other limits while the plugin runs.

use super::*;
use benskin_streaming::domain::streams::Settings;

/// An object close to the viewer, on a plugin with room for its smallest size only.
fn close_object() -> (App, TextureId) {
    let mut app = app();
    app.add_plugins(StreamingPlugin::<StandardMaterial>::new(small()));
    let texture = app.world_mut().resource_mut::<TextureStreams>().add("whole", 512);
    let material =
        app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
    app.world_mut().spawn((
        Transform::IDENTITY,
        MeshMaterial3d(material),
        StreamedTexture { texture, span: 2.0, radius: 0.0 },
    ));
    app.world_mut().spawn((Transform::from_xyz(0.0, 0.0, 2.0), StreamingViewer::new(0.0)));
    (app, texture)
}

fn small() -> StreamingConfig {
    StreamingConfig {
        settings: Settings { memory_budget: 8 * 1024, ..Settings::default() },
        encoding: Some(Encoding::Bc7),
        ..StreamingConfig::default()
    }
}

fn wait_for(app: &mut App, texture: TextureId, size: u32) -> u32 {
    let shown = |app: &App| app.world().resource::<TextureStreams>().shown(texture);
    run_until(app, |app| shown(app) == size);
    shown(app)
}

#[test]
fn textures_follow_new_limits_both_ways() {
    let (mut app, texture) = close_object();
    let before = wait_for(&mut app, texture, 64);
    app.world_mut().resource_mut::<TextureStreams>().set_limits(&StreamingConfig::default());
    let sharp = wait_for(&mut app, texture, 512);
    app.world_mut().resource_mut::<TextureStreams>().set_limits(&small());
    let after = wait_for(&mut app, texture, 64);
    assert_eq!((before, sharp, after), (64, 512, 64));
}

#[test]
fn new_limits_keep_the_folder_the_format_and_the_smallest_size() {
    let (mut app, _) = close_object();
    let mut streams = app.world_mut().resource_mut::<TextureStreams>();
    streams.set_limits(&StreamingConfig {
        settings: Settings { smallest: 128, ..Settings::default() },
        root: "elsewhere".into(),
        encoding: None,
        upload_bytes_per_frame: 1,
        ..StreamingConfig::default()
    });
    let config = streams.config();
    assert_eq!(
        (config.settings.smallest, config.root.as_str(), config.encoding),
        (64, "textures", Some(Encoding::Bc7))
    );
    assert_eq!(config.upload_bytes_per_frame, 1);
}
