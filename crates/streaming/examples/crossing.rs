//! The test scene of texture streaming: a street with one object for each baked texture,
//! crossed at 14 m/s. It prints one line of numbers, to compare streaming with every texture
//! loaded at one fixed size.
//!
//! ```sh
//! benskin-bake sample target/proof/originals 67
//! benskin-bake bake target/proof/originals target/proof/assets/textures --formats bc7
//! MODE=stream ASSETS=$PWD/target/proof/assets cargo run --release -p benskin-streaming \
//!     --features testkit --example crossing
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

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, atomic::Ordering},
    time::{Duration, Instant},
};

use benskin_streaming::{
    adapters::{
        asset_files::{AssetFiles, AssetFilesState},
        texture_format,
    },
    domain::{
        encoding::Encoding,
        levels::{level_count, sizes},
        streams::{Settings, TextureId},
    },
    plugin::{StreamedTexture, StreamingConfig, StreamingPlugin, StreamingViewer, TextureStreams},
    ports::Files,
};
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormatSupport, CompressedImageFormats},
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_resource::{Extent3d, TextureDimension},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    time::TimeUpdateStrategy,
    window::PresentMode,
};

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

/// The textures of the `fixed` mode while they load.
#[derive(Resource)]
struct Fixed {
    files: AssetFilesState,
    asked: bool,
    built: bool,
}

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
        commands.insert_resource(Fixed {
            files: AssetFilesState::new("textures", Encoding::Bc7),
            asked: false,
            built: false,
        });
    }
}

/// The `fixed` mode: loads every size up to `FIXED` px of every texture, then gives each
/// object one whole texture, the way a game without streaming does.
fn load_fixed(
    fixed: Option<ResMut<Fixed>>,
    (ask, models): (Res<Ask>, Res<Models>),
    support: Res<CompressedImageFormatSupport>,
    server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    things: Query<&Thing>,
) {
    let Some(mut fixed) = fixed else {
        return;
    };
    if fixed.built {
        return;
    }
    assert!(support.0.contains(CompressedImageFormats::BC), "the fixed mode reads BC7 files");
    let wanted = || sizes(64, ask.fixed);
    if !fixed.asked {
        fixed.asked = true;
        for (index, (name, _)) in models.0.iter().enumerate() {
            fixed.files.name(TextureId(index as u32), name.clone());
            let mut files = AssetFiles { state: &mut fixed.files, server: &server };
            wanted().for_each(|size| files.request(TextureId(index as u32), size));
        }
    }
    fixed.files.collect(&server, &mut images);
    let mut files = AssetFiles { state: &mut fixed.files, server: &server };
    for ended in files.poll() {
        ended
            .result
            .unwrap_or_else(|error| panic!("{:?} at {} px: {error}", ended.texture, ended.size));
    }
    let all = (0..models.0.len() as u32)
        .all(|index| wanted().all(|size| files.bytes(TextureId(index), size).is_some()));
    if !all {
        return;
    }
    for (index, thing) in things.iter().enumerate() {
        let mut data = Vec::new();
        let mut parts: Vec<u32> = wanted().collect();
        parts.reverse();
        for size in parts {
            data.extend_from_slice(&files.bytes(TextureId(index as u32), size).unwrap());
        }
        let mut image = Image::new_uninit(
            Extent3d { width: ask.fixed, height: ask.fixed, depth_or_array_layers: 1 },
            TextureDimension::D2,
            texture_format(Encoding::Bc7),
            RenderAssetUsages::RENDER_WORLD,
        );
        image.texture_descriptor.mip_level_count = level_count(ask.fixed);
        image.data = Some(data);
        materials.get_mut(&thing.0).unwrap().base_color_texture = Some(images.add(image));
    }
    fixed.built = true;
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

fn measure(
    mut ride: ResMut<Ride>,
    streams: Option<Res<TextureStreams>>,
    (models, ask): (Res<Models>, Res<Ask>),
    stages: Res<Stages>,
    render_times: Res<RenderTimes>,
    looked: Res<Looked>,
    mut exits: MessageReader<AppExit>,
) {
    let now = Instant::now();
    let riding = ride.started.is_some_and(|started| ride.frame >= started);
    if let (true, Some(last)) = (riding, ride.last) {
        let frame = now.duration_since(last).as_secs_f32() * 1e3;
        let update =
            ride.update_started.map_or(0.0, |started| started.elapsed().as_secs_f32() * 1e3);
        let sent = streams
            .as_ref()
            .map_or(0, |streams| streams.uploads().last_frame.load(Ordering::Relaxed));
        ride.frames_ms.push(frame);
        ride.detail.push((frame, update, sent));
    }
    ride.last = Some(now);
    if !riding {
        stages.0.lock().unwrap().clear();
        render_times.0.lock().unwrap().clear();
    }
    if let Some(streams) = &streams {
        if riding {
            ride.memory.push(streams.memory());
        }
        for index in 0..models.0.len() as u32 {
            let shown = streams.shown(TextureId(index));
            let before = ride.shown.insert(index, shown);
            if riding && before.is_some_and(|before| before != shown) {
                ride.changes += 1;
            }
            ride.largest_shown = ride.largest_shown.max(shown);
        }
    }
    if exits.read().next().is_some() {
        let times = render_times.0.lock().unwrap();
        let most = |pick: fn(&(f32, f32)) -> f32| times.iter().map(pick).fold(0.0, f32::max);
        println!(
            "RENDER the longest time before drawing: {:.1} ms; the longest time to draw and hand over: {:.1} ms",
            most(|time| time.0),
            most(|time| time.1)
        );
        report(&ride, streams.as_deref(), &models, &ask, &stages, &looked);
    }
}

fn percentile(sorted: &[f32], share: f32) -> f32 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f32 * share).round() as usize]
}

fn report(
    ride: &Ride,
    streams: Option<&TextureStreams>,
    models: &Models,
    ask: &Ask,
    stages: &Stages,
    looked: &Looked,
) {
    let mut frames = ride.frames_ms.clone();
    frames.sort_by(f32::total_cmp);
    let mut stage: Vec<f32> = stages.0.lock().unwrap().clone();
    stage.sort_by(f32::total_cmp);
    let blocks = Encoding::Bc7.blocks();
    let (peak, mean, most_upload, total_upload) = match streams {
        Some(streams) => {
            let uploads = streams.uploads();
            (
                ride.memory.iter().copied().max().unwrap_or(0),
                ride.memory.iter().sum::<usize>() / ride.memory.len().max(1),
                uploads.most_in_a_frame.load(Ordering::Relaxed),
                uploads.total.load(Ordering::Relaxed),
            )
        }
        None => {
            let all = models.0.len() * blocks.chain_bytes(ask.fixed);
            (all, all, all, all)
        }
    };
    let mut slowest: Vec<(usize, &(f32, f32, usize))> = ride.detail.iter().enumerate().collect();
    slowest.sort_by(|left, right| right.1.0.total_cmp(&left.1.0));
    for (frame, (whole, update, sent)) in slowest.into_iter().take(5) {
        println!(
            "SLOW frame {frame}: {whole:.1} ms, of which the main world {update:.1} ms; {sent} bytes sent"
        );
    }
    let looked = looked.0.lock().unwrap();
    let missing = looked.iter().filter(|count| count[0] > 0 || count[1] > 0).count();
    println!(
        "RESULT {{\"mode\":\"{}\",\"textures\":{},\"frames\":{},\"frame_ms\":{{\"p50\":{:.2},\"p99\":{:.2},\"max\":{:.2}}},\"assets_stage_ms\":{{\"p50\":{:.3},\"p99\":{:.3},\"max\":{:.3}}},\"chip_bytes\":{{\"peak\":{peak},\"mean\":{mean}}},\"upload_bytes\":{{\"most_in_a_frame\":{most_upload},\"total\":{total_upload}}},\"size_changes\":{},\"largest_shown\":{},\"load_ms\":{:.0},\"frames_looked_at\":{},\"frames_with_a_missing_texture\":{missing}}}",
        if ask.streaming { "stream".to_string() } else { format!("fixed-{}", ask.fixed) },
        models.0.len(),
        frames.len(),
        percentile(&frames, 0.5),
        percentile(&frames, 0.99),
        percentile(&frames, 1.0),
        percentile(&stage, 0.5),
        percentile(&stage, 0.99),
        percentile(&stage, 1.0),
        ride.changes,
        ride.largest_shown,
        ride.load_ms,
        looked.len(),
    );
}

/// Looks at the frame that was drawn. An object without a texture is white, and a texture
/// that is not whole on the chip is black. The test textures have neither colour.
fn look(mut commands: Commands, ask: Res<Ask>, ride: Res<Ride>, looked: Res<Looked>) {
    let Some(started) = ride.started.filter(|&started| ride.frame >= started) else {
        return;
    };
    let since = ride.frame - started;
    let shot = ask.shots.clone().filter(|_| [120, 600, 1200].contains(&since));
    if !ask.check && shot.is_none() {
        return;
    }
    let looked = looked.clone();
    commands.spawn(Screenshot::primary_window()).observe(
        move |captured: On<ScreenshotCaptured>| {
            let data = captured.image.data.as_ref().unwrap();
            let mut count = [0; 2];
            for pixel in data.chunks_exact(4) {
                if pixel[..3].iter().all(|&channel| channel > 250) {
                    count[0] += 1;
                } else if pixel[..3].iter().all(|&channel| channel < 5) {
                    count[1] += 1;
                }
            }
            looked.0.lock().unwrap().push(count);
            if let Some(folder) = &shot {
                let image = captured.image.clone().try_into_dynamic().unwrap();
                image.to_rgb8().save(format!("{folder}/frame-{since}.png")).unwrap();
            }
        },
    );
}
