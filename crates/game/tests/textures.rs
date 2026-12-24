//! Looks for the streamed textures of the models, without a window.

use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use benskin::{
    SimulationPlugin,
    adapters::MemoryStore,
    bike_view::{BikeModel, BikeViewPlugin},
    props::{Bench, PropsViewPlugin},
    quality::{QualityChoice, QualityPlugin},
    textures::{ModelTexturesPlugin, TextureTier},
    view::ViewPlugin,
};
use benskin_sim::quality::{Platform, Quality};
use benskin_streaming::plugin::{StreamedTexture, TextureStreams};
use bevy::{
    log::LogPlugin,
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    winit::WinitPlugin,
};

const LONGEST_LOAD: Duration = Duration::from_secs(20);

/// The models of the game, with `manifest` as the list of the baked textures.
fn assets(name: &str, manifest: Option<&str>) -> std::io::Result<PathBuf> {
    let folder =
        std::env::temp_dir().join(format!("benskin-textures-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("models"))?;
    fs::create_dir_all(folder.join("textures"))?;
    let models = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/models");
    for model in ["bike.glb", "prop-bench.glb"] {
        fs::copy(models.join(model), folder.join("models").join(model))?;
    }
    if let Some(manifest) = manifest {
        fs::write(folder.join("textures/manifest.toml"), manifest)?;
    }
    Ok(folder)
}

fn game(folder: &Path) -> App {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(AssetPlugin { file_path: folder.display().to_string(), ..default() })
            .set(RenderPlugin {
                render_creation: WgpuSettings { backends: None, ..default() }.into(),
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<LogPlugin>(),
        SimulationPlugin,
        ViewPlugin,
        BikeViewPlugin,
        PropsViewPlugin,
        ModelTexturesPlugin,
        QualityPlugin::new(MemoryStore::default()).on(Platform::Computer),
    ));
    app.finish();
    app.cleanup();
    app
}

/// For each drawn part below the model marked `M`: how its texture streams.
fn parts<M: Component>(app: &mut App) -> Vec<Option<StreamedTexture>> {
    let world = app.world_mut();
    let Ok(model) = world.query_filtered::<Entity, With<M>>().single(world) else {
        return Vec::new();
    };
    let mut children = world.query::<&Children>();
    let mut drawn = world.query_filtered::<Option<&StreamedTexture>, With<Mesh3d>>();
    let (children, drawn) = (children.query(world), drawn.query(world));
    children
        .iter_descendants(model)
        .filter_map(|part| drawn.get(part).ok())
        .map(|it| it.copied())
        .collect()
}

/// Runs the game until both models show, and a little longer.
fn load(app: &mut App) {
    let start = Instant::now();
    while parts::<BikeModel>(app).is_empty() || parts::<Bench>(app).is_empty() {
        assert!(start.elapsed() < LONGEST_LOAD, "the models do not load");
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
    for _ in 0..20 {
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn every_part_of_a_model_streams_the_texture_that_the_build_holds() {
    let manifest =
        "[textures.\"bike\"]\nlargest = 1024\n[textures.\"prop-bench\"]\nlargest = 512\n";
    let folder = assets("baked", Some(manifest)).unwrap();
    let mut app = game(&folder);
    load(&mut app);
    let (bike, bench) = (parts::<BikeModel>(&mut app), parts::<Bench>(&mut app));
    fs::remove_dir_all(folder).unwrap();
    // The bike is 6.3 m wide in its texture. Some of its parts are coarser than others.
    for (parts, metres) in [(&bike, 4.0..9.0), (&bench, 1.5..3.0)] {
        for part in parts {
            let span = part.expect("a part has no streamed texture").span;
            assert!(metres.contains(&span), "the texture covers {span} m");
        }
        assert!(parts.iter().all(|part| part.unwrap().texture == parts[0].unwrap().texture));
    }
    assert_ne!(bike[0].unwrap().texture, bench[0].unwrap().texture);
}

#[test]
fn a_build_without_textures_keeps_those_of_the_models() {
    let folder = assets("none", None).unwrap();
    let mut app = game(&folder);
    load(&mut app);
    let parts = [parts::<BikeModel>(&mut app), parts::<Bench>(&mut app)].concat();
    fs::remove_dir_all(folder).unwrap();
    assert!(parts.iter().all(Option::is_none), "a part waits for a texture that no file holds");
}

#[test]
fn textures_follow_the_quality_that_the_player_picks_during_a_ride() {
    let folder = assets("quality", None).unwrap();
    let mut app = game(&folder);
    let limits = [Quality::High, Quality::Low].map(|tier| {
        app.world_mut().resource_mut::<QualityChoice>().tier = tier;
        app.update();
        app.world().resource::<TextureStreams>().config().settings
    });
    fs::remove_dir_all(folder).unwrap();
    let expected = [TextureTier::High, TextureTier::Medium].map(|tier| tier.config().settings);
    assert_eq!(limits, expected);
}
