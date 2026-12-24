//! The test scene of texture streaming: a street with one object for each baked texture,
//! crossed at 14 m/s. It prints one line of numbers, to compare streaming with every texture
//! loaded at one fixed size.
//!
//! ```sh
//! benskin-bake sample target/proof/originals 67
//! benskin-bake bake target/proof/originals target/proof/assets/textures --formats bc7
//! MODE=stream ASSETS=$PWD/target/proof/assets cargo run --release -p benskin-streaming \
//!     --example crossing
//! ```
//!
//! | Variable | Meaning | Default |
//! |---|---|---|
//! | `ASSETS` | The folder that holds `textures/` | `target/proof/assets` |
//! | `MODE` | `stream`, or `fixed` to load every texture at `FIXED` px | `stream` |
//! | `FIXED` | The size of every texture in the `fixed` mode | `512` |
//! | `BUDGET_MB` | The memory budget of streaming | `32` |
//! | `UPLOAD_KB` | The most kilobytes sent to the chip in a frame | `256` |
//! | `AS_IF_HEIGHT` | Choose sizes as if the screen had this many pixels of height | the window |
//! | `WIDTH`, `HEIGHT` | The window | `320`, `180` |
//! | `CAP` | No texture streams over this size | `2048` |
//! | `LAPS` | How many times the street is crossed. Only the last crossing is measured | `1` |
//! | `CHECK` | Set it to look at every frame for a missing texture | not set |
//! | `SHOT` | A folder for three pictures of the ride | not set |
#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "a measuring tool stops at the first surprise"
)]

mod fixed;
mod measure;

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use benskin_streaming::{
    domain::streams::Settings,
    plugin::{StreamedTexture, StreamingConfig, StreamingPlugin, StreamingViewer, TextureStreams},
};
use bevy::{
    prelude::*,
    render::{Render, RenderApp, RenderSystems},
    time::TimeUpdateStrategy,
    window::PresentMode,
};
use fixed::{Fixed, load_fixed};
use measure::{look, measure};

const SPEED: f32 = 14.0;
const SPACING: f32 = 6.0;
const FRAME: f32 = 1.0 / 60.0;
const OBJECT: f32 = 1.5;

/// What the command line asked for, read once.
#[derive(Resource, Clone)]
struct Ask {
    assets: String,
    streaming: bool,
    fixed: u32,
    budget: usize,
    upload: usize,
    as_if_height: Option<f32>,
    window: (u32, u32),
    check: bool,
    shots: Option<String>,
    cap: u32,
    laps: u32,
}

impl Ask {
    fn read() -> Self {
        let text =
            |name: &str, default: &str| std::env::var(name).unwrap_or_else(|_| default.into());
        let number = |name: &str, default: &str| text(name, default).parse::<u32>().expect(name);
        Self {
            assets: text("ASSETS", "target/proof/assets"),
            streaming: text("MODE", "stream") == "stream",
            fixed: number("FIXED", "512"),
            budget: number("BUDGET_MB", "32") as usize * 1024 * 1024,
            upload: number("UPLOAD_KB", "256") as usize * 1024,
            as_if_height: std::env::var("AS_IF_HEIGHT").ok().map(|height| height.parse().unwrap()),
            window: (number("WIDTH", "320"), number("HEIGHT", "180")),
            check: std::env::var("CHECK").is_ok(),
            shots: std::env::var("SHOT").ok(),
            cap: number("CAP", "2048"),
            laps: number("LAPS", "1"),
        }
    }
}

/// The largest size of each texture, from the manifest that `benskin-bake` wrote.
fn manifest(assets: &str) -> Vec<(String, u32)> {
    let path = format!("{assets}/textures/manifest.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let table: toml::Table = text.parse().unwrap();
    table["textures"]
        .as_table()
        .unwrap()
        .iter()
        .map(|(name, entry)| (name.clone(), entry["largest"].as_integer().unwrap() as u32))
        .collect()
}

#[derive(Resource)]
struct Models(Vec<(String, u32)>);

/// One object of the street and its material.
#[derive(Component)]
struct Thing(Handle<StandardMaterial>);

#[derive(Resource, Default)]
struct Ride {
    started: Option<u32>,
    frame: u32,
    last: Option<Instant>,
    frames_ms: Vec<f32>,
    memory: Vec<usize>,
    shown: BTreeMap<u32, u32>,
    changes: u32,
    largest_shown: u32,
    start_at: Option<Instant>,
    load_ms: f32,
    update_started: Option<Instant>,
    lap: u32,
    /// For each frame of the ride: the whole frame, the main world's part, bytes sent.
    detail: Vec<(f32, f32, usize)>,
}

/// For each frame looked at: white pixels, black pixels.
#[derive(Resource, Clone, Default)]
struct Looked(Arc<Mutex<Vec<[u32; 2]>>>);

/// How long the render world spent on its assets in each frame.
#[derive(Resource, Clone, Default)]
struct Stages(Arc<Mutex<Vec<f32>>>);

#[derive(Resource)]
struct StageClock(Instant);

/// For each frame of the render world: the time before drawing, and the time to draw and hand
/// the frame to the driver.
#[derive(Resource, Clone, Default)]
struct RenderTimes(Arc<Mutex<Vec<(f32, f32)>>>);

#[derive(Resource)]
struct RenderClock {
    frame: Instant,
    draw: Instant,
}

fn main() {
    let ask = Ask::read();
    let models = manifest(&ask.assets);
    let (width, height) = ask.window;
    let stages = Stages::default();

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                file_path: ask.assets.clone(),
                meta_check: bevy::asset::AssetMetaCheck::Never,
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Texture streaming: crossing".into(),
                    resolution: (width, height).into(),
                    present_mode: PresentMode::AutoNoVsync,
                    ..default()
                }),
                ..default()
            }),
    );
    if ask.streaming {
        let texels_per_pixel = ask.as_if_height.map_or(1.0, |as_if| as_if / height as f32);
        app.add_plugins(StreamingPlugin::<StandardMaterial>::new(StreamingConfig {
            settings: Settings {
                memory_budget: ask.budget,
                texels_per_pixel,
                ..Settings::default()
            },
            upload_bytes_per_frame: ask.upload,
            ..StreamingConfig::default()
        }));
    }
    app.insert_resource(ClearColor(Color::srgb(0.62, 0.78, 0.88)))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(FRAME)))
        .insert_resource(Models(models))
        .insert_resource(ask)
        .insert_resource(stages.clone())
        .init_resource::<Ride>()
        .init_resource::<Looked>()
        .add_systems(First, |mut ride: ResMut<Ride>| ride.update_started = Some(Instant::now()))
        .add_systems(Startup, build_street)
        .add_systems(Update, (load_fixed, drive).chain())
        .add_systems(Last, (measure, look).chain());
    let render_times = RenderTimes::default();
    app.insert_resource(render_times.clone());
    app.sub_app_mut(RenderApp)
        .insert_resource(render_times)
        .insert_resource(RenderClock { frame: Instant::now(), draw: Instant::now() })
        .add_systems(
            Render,
            (
                (|mut clock: ResMut<RenderClock>| clock.frame = Instant::now())
                    .before(RenderSystems::ExtractCommands),
                (|mut clock: ResMut<RenderClock>| clock.draw = Instant::now())
                    .after(RenderSystems::PrepareBindGroups)
                    .before(RenderSystems::Render),
                (|clock: Res<RenderClock>, times: Res<RenderTimes>| {
                    let before = clock.draw.duration_since(clock.frame).as_secs_f32() * 1e3;
                    times
                        .0
                        .lock()
                        .unwrap()
                        .push((before, clock.draw.elapsed().as_secs_f32() * 1e3));
                })
                .after(RenderSystems::Render)
                .before(RenderSystems::Cleanup),
            ),
        )
        .insert_resource(stages)
        .insert_resource(StageClock(Instant::now()))
        .add_systems(
            Render,
            (
                (|mut clock: ResMut<StageClock>| clock.0 = Instant::now())
                    .after(RenderSystems::ExtractCommands)
                    .before(RenderSystems::PrepareAssets),
                stage_end.after(RenderSystems::PrepareAssets).before(RenderSystems::PrepareMeshes),
            ),
        );
    app.run();
}

fn stage_end(clock: Res<StageClock>, stages: Res<Stages>) {
    stages.0.lock().unwrap().push(clock.0.elapsed().as_secs_f32() * 1e3);
}

fn build_street(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    models: Res<Models>,
    ask: Res<Ask>,
    streams: Option<ResMut<TextureStreams>>,
) {
    commands.spawn((
        Camera3d::default(),
        Msaa::Off,
        Transform::from_xyz(0.0, 1.5, 20.0).looking_to(Vec3::NEG_Z, Vec3::Y),
        StreamingViewer::new(1.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(40.0, 1000.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.55, 0.4, 0.3),
            unlit: true,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, -300.0),
    ));
    let mesh = meshes.add(Cuboid::new(OBJECT, OBJECT, OBJECT));
    let mut streams = streams;
    for (index, (name, largest)) in models.0.iter().enumerate() {
        // Most objects stand back from the road. Every seventh one is right beside it.
        let side = if index % 2 == 0 { -1.0 } else { 1.0 };
        let back = if index % 7 == 3 { 1.6 } else { 3.0 + (index % 5) as f32 * 2.0 };
        let material = materials.add(StandardMaterial { unlit: true, ..default() });
        let mut thing = commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(side * back, OBJECT / 2.0, -(index as f32) * SPACING),
            Thing(material),
        ));
        if let Some(streams) = &mut streams {
            let texture = streams.add(name.clone(), (*largest).min(ask.cap));
            thing.insert(StreamedTexture { texture, span: OBJECT, radius: OBJECT * 0.87 });
        }
    }
    if !ask.streaming {
        commands.insert_resource(Fixed::new());
    }
}

/// Starts the ride once every object has a texture, then moves the camera at 14 m/s.
fn drive(
    mut ride: ResMut<Ride>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    streams: Option<Res<TextureStreams>>,
    fixed: Option<Res<Fixed>>,
    models: Res<Models>,
    ask: Res<Ask>,
    mut exit: MessageWriter<AppExit>,
) {
    ride.frame += 1;
    let start_at = *ride.start_at.get_or_insert_with(Instant::now);
    let ready = streams.as_ref().is_some_and(|streams| streams.is_ready())
        || fixed.as_ref().is_some_and(|fixed| fixed.built);
    if ride.started.is_none() && ready {
        // A few frames more, so that the last texture is drawn before the ride is measured.
        ride.started = Some(ride.frame + 30);
        ride.load_ms = start_at.elapsed().as_secs_f32() * 1e3;
    }
    let Some(started) = ride.started.filter(|&started| ride.frame >= started) else {
        return;
    };
    let seconds = (ride.frame - started) as f32 * FRAME;
    camera.translation.z = 20.0 - seconds * SPEED;
    if camera.translation.z < -(models.0.len() as f32) * SPACING - 10.0 {
        ride.lap += 1;
        if ride.lap == ask.laps {
            exit.write(AppExit::Success);
        } else {
            // The next crossing starts once the textures have followed the camera back.
            camera.translation.z = 20.0;
            ride.started = Some(ride.frame + 120);
            ride.last = None;
            ride.frames_ms.clear();
            ride.detail.clear();
            ride.memory.clear();
            ride.changes = 0;
        }
    }
}
