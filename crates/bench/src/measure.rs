//! The run itself: load, warm up, measure, report, stop.

use std::{fs, io, path::Path, time::Duration};

use bevy::{
    app::{RunFixedMainLoop, RunFixedMainLoopSystems},
    platform::time::Instant,
    prelude::*,
    render::{ExtractSchedule, RenderApp, renderer::RenderAdapterInfo},
    time::TimeSystems,
    window::{ExitSystems, Monitor, PrimaryWindow},
    winit::WinitSettings,
};

use crate::{
    budget::{BudgetError, Budgets, this_platform},
    counts::{Drawn, count_what_is_drawn},
    machine,
    memory::MemoryWatch,
    options::BenchOptions,
    report::{QualityTier, Report},
    stats::{Summary, follows_the_screen, percent_over},
};

/// Complete frames in a row before the scene counts as loaded.
const SETTLED: u32 = 5;
/// A scene that takes longer to load is broken.
const LONGEST_LOADING: Duration = Duration::from_secs(120);
/// Starts the line of the log that holds the JSON.
const LOG_MARK: &str = "BENCH_JSON";

/// What the report says about the scene. The scene fills it in, before or during the run.
#[derive(Resource, Debug, Clone, Default)]
pub struct Scene {
    /// A short name, in lower case.
    pub name: String,
    /// What a reader must know, such as what is missing.
    pub notes: Vec<String>,
    /// The seed, when the scene uses one.
    pub seed: Option<u64>,
    /// The quality tier, when the scene has one.
    pub quality_tier: Option<QualityTier>,
    /// A digest of the path, filled in by [`Scene::passes_through`].
    pub path: Option<u64>,
}

impl Scene {
    /// Adds a place to the digest of the path. Call it once in each fixed step, before
    /// `FixedLast`.
    pub fn passes_through(&mut self, place: Vec3) {
        // FNV-1a: the same digest on every system and in every version of the compiler.
        const START: u64 = 0xcbf2_9ce4_8422_2325;
        const PRIME: u64 = 0x0100_0000_01b3;
        let bytes = place.to_array().into_iter().flat_map(f32::to_le_bytes);
        let digest = bytes.fold(self.path.unwrap_or(START), |digest, byte| {
            (digest ^ u64::from(byte)).wrapping_mul(PRIME)
        });
        self.path = Some(digest);
    }
}

/// Holds the run back while it exists: the scene is still loading something.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct StillLoading;

/// The report of a finished run.
#[derive(Resource, Debug, Clone)]
pub struct Finished(pub Report);

/// Measures the scene of an app, then stops the app.
///
/// The time of the scene stands still while it loads, so each run starts from the same state.
#[derive(Debug, Clone)]
pub struct BenchPlugin {
    options: BenchOptions,
    platform: String,
    budgets: Budgets,
}

impl BenchPlugin {
    /// A plugin that measures as `options` say, against the budgets of this platform.
    ///
    /// # Errors
    ///
    /// When the budgets page cannot be read.
    pub fn new(options: BenchOptions) -> Result<Self, BudgetError> {
        Self::for_platform(options, this_platform())
    }

    /// The same, against the budgets of `platform`: a scene can show what another one draws.
    ///
    /// # Errors
    ///
    /// When the budgets page cannot be read, or has no such platform.
    pub fn for_platform(options: BenchOptions, platform: &str) -> Result<Self, BudgetError> {
        Ok(Self { options, platform: platform.to_owned(), budgets: Budgets::read(platform)? })
    }
}

impl Plugin for BenchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Scene>()
            .insert_resource(Run::new(self))
            .insert_resource(MemoryWatch::start())
            // Without this, a window in the background slows down to 60 frames per second.
            .insert_resource(WinitSettings::continuous())
            .add_systems(PreStartup, hold_the_scene)
            .add_systems(First, record_frame.after(TimeSystems))
            .add_systems(
                RunFixedMainLoop,
                (
                    start_physics_clock
                        .after(RunFixedMainLoopSystems::BeforeFixedMainLoop)
                        .before(RunFixedMainLoopSystems::FixedMainLoop),
                    stop_physics_clock
                        .after(RunFixedMainLoopSystems::FixedMainLoop)
                        .before(RunFixedMainLoopSystems::AfterFixedMainLoop),
                ),
            )
            .add_systems(FixedLast, ride_on)
            .add_systems(
                Last,
                (
                    finish_loading.run_if(|run: Res<Run>| run.stage == Stage::Loading),
                    finish.run_if(|run: Res<Run>| run.stage == Stage::Over),
                    // After Bevy closes the window, or the end would pass for a success.
                    refuse_an_early_end.after(ExitSystems),
                )
                    .chain(),
            );
        count_what_is_drawn(app);
        self.slow_down(app);
    }
}

impl BenchPlugin {
    /// Slows down the moment when the game and the renderer wait for each other. Anywhere else,
    /// the other half would hide the delay.
    fn slow_down(&self, app: &mut App) {
        let delay = self.options.slow_by;
        if delay.is_zero() {
            return;
        }
        // It takes the whole world, so no other system can run during the delay and hide it.
        let wait = move |_: &mut World| {
            let start = Instant::now();
            while start.elapsed() < delay {
                std::hint::spin_loop();
            }
        };
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app.add_systems(ExtractSchedule, wait);
        } else {
            app.add_systems(Last, wait);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Loading,
    WarmingUp,
    Measuring,
    Over,
}

#[derive(Resource)]
struct Run {
    options: BenchOptions,
    platform: String,
    budgets: Budgets,
    stage: Stage,
    started: Instant,
    /// The first of the complete frames in a row, and how many there are.
    complete: Option<(Instant, u32)>,
    loading: Duration,
    /// Time in the scene since it was loaded.
    ridden: Duration,
    /// The path at the last step of the run.
    path: Option<u64>,
    physics_clock: Option<Instant>,
    physics_ran: bool,
    frames: Vec<f64>,
    physics: Vec<f64>,
    triangles: Vec<f64>,
    draw_calls: Vec<f64>,
}

impl Run {
    fn new(plugin: &BenchPlugin) -> Self {
        Self {
            options: plugin.options.clone(),
            platform: plugin.platform.clone(),
            budgets: plugin.budgets,
            stage: Stage::Loading,
            started: Instant::now(),
            complete: None,
            loading: Duration::ZERO,
            ridden: Duration::ZERO,
            path: None,
            physics_clock: None,
            physics_ran: false,
            frames: Vec::new(),
            physics: Vec::new(),
            triangles: Vec::new(),
            draw_calls: Vec::new(),
        }
    }
}

fn milliseconds(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000.0
}

fn hold_the_scene(mut time: ResMut<Time<Virtual>>) {
    time.pause();
}

fn record_frame(mut run: ResMut<Run>, time: Res<Time<Real>>, drawn: Option<Res<Drawn>>) {
    if run.stage != Stage::Measuring {
        return;
    }
    run.frames.push(milliseconds(time.delta()));
    if let Some(drawn) = drawn {
        run.triangles.push(drawn.triangles());
        run.draw_calls.push(drawn.draw_calls());
    }
}

fn start_physics_clock(mut run: ResMut<Run>) {
    run.physics_ran = false;
    run.physics_clock = (run.stage == Stage::Measuring).then(Instant::now);
}

/// Keeps only the frames that ran a step: a fast game has many frames without one.
fn stop_physics_clock(mut run: ResMut<Run>) {
    if let Some(clock) = run.physics_clock.take()
        && run.physics_ran
    {
        run.physics.push(milliseconds(clock.elapsed()));
    }
}

/// Counts the time of the scene, not of the clock, so every run covers the same part.
fn ride_on(mut run: ResMut<Run>, time: Res<Time>, scene: Res<Scene>) {
    run.physics_ran = true;
    if run.stage == Stage::Over {
        // A slow last frame has more steps. They are not part of the run.
        return;
    }
    run.ridden += time.delta();
    if run.ridden >= run.options.warm_up + run.options.measured {
        run.stage = Stage::Over;
        run.path = scene.path;
    } else if run.ridden >= run.options.warm_up {
        run.stage = Stage::Measuring;
    }
}

fn finish_loading(
    mut run: ResMut<Run>,
    mut time: ResMut<Time<Virtual>>,
    mut exits: MessageWriter<AppExit>,
    waiting: Option<Res<StillLoading>>,
    drawn: Option<Res<Drawn>>,
) {
    if waiting.is_none() && drawn.is_none_or(|drawn| drawn.is_complete()) {
        let (since, frames) = run.complete.unwrap_or_else(|| (Instant::now(), 0));
        run.complete = Some((since, frames + 1));
        if frames + 1 >= SETTLED {
            run.loading = since.duration_since(run.started);
            run.stage = Stage::WarmingUp;
            time.unpause();
        }
        return;
    }
    run.complete = None;
    if run.started.elapsed() > LONGEST_LOADING {
        error!("the scene is not loaded after {} s", LONGEST_LOADING.as_secs());
        exits.write(AppExit::error());
    }
}

/// Writes the report, then stops the app.
fn finish(world: &mut World) {
    if world.contains_resource::<Finished>() {
        return;
    }
    let report = report(world);
    let json = report.json();
    info!("\n{}", report.table());
    info!("{LOG_MARK} {json}");
    let output = world.resource::<Run>().options.output.clone();
    let exit = match output.map(|path| (save(&path, &json), path)) {
        Some((Err(error), path)) => {
            error!("cannot write {}: {error}", path.display());
            AppExit::error()
        }
        Some((Ok(()), path)) => {
            info!("the report is in {}", path.display());
            AppExit::Success
        }
        None => AppExit::Success,
    };
    world.insert_resource(Finished(report));
    world.write_message(exit);
}

fn save(path: &Path, json: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, format!("{json}\n"))
}

fn report(world: &mut World) -> Report {
    let resolution = world
        .query_filtered::<&Window, With<PrimaryWindow>>()
        .iter(world)
        .next()
        .map(|window| [window.physical_width(), window.physical_height()]);
    let refresh_rates: Vec<f64> = world
        .query::<&Monitor>()
        .iter(world)
        .filter_map(|monitor| monitor.refresh_rate_millihertz)
        .map(|rate| f64::from(rate) / 1_000.0)
        .collect();
    let scene = world.resource::<Scene>().clone();
    let run = world.resource::<Run>();
    let frame_ms = Summary::of(&run.frames);
    let paced = |median| refresh_rates.iter().any(|rate| follows_the_screen(median, *rate));
    Report {
        scene: scene.name,
        notes: scene.notes,
        seed: scene.seed,
        path: run.path,
        commit: machine::COMMIT.unwrap_or("unknown").into(),
        optimised: !cfg!(debug_assertions),
        system: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        processor: machine::processor(),
        graphics: world.get_resource::<RenderAdapterInfo>().map(machine::graphics),
        resolution,
        platform: run.platform.clone(),
        quality_tier: scene.quality_tier,
        refresh_limit: run.options.refresh_limit,
        follows_the_screen: !run.options.refresh_limit
            && frame_ms.is_some_and(|frame_ms| paced(frame_ms.median)),
        slowed_by_ms: milliseconds(run.options.slow_by),
        loading_s: run.loading.as_secs_f64(),
        warm_up_s: run.options.warm_up.as_secs_f64(),
        measured_s: run.frames.iter().sum::<f64>() / 1_000.0,
        frames: run.frames.len(),
        frame_ms,
        over_limit_percent: percent_over(&run.frames, run.budgets.frame_ms),
        physics_ms: Summary::of(&run.physics),
        triangles: Summary::of(&run.triangles),
        draw_calls: Summary::of(&run.draw_calls),
        memory_mb: world.get_resource::<MemoryWatch>().and_then(MemoryWatch::peak_mb),
        budgets: run.budgets,
    }
}

/// A run that somebody closes has no report, so it must not look like a success.
fn refuse_an_early_end(mut exits: ResMut<Messages<AppExit>>, finished: Option<Res<Finished>>) {
    if finished.is_none() && !exits.is_empty() {
        error!("the run stopped before its end: there is no report");
        exits.write(AppExit::error());
    }
}

#[cfg(test)]
mod tests {
    use bevy::app::SubApp;

    use super::*;

    /// An app whose renderer has a schedule, but draws nothing.
    fn app_with_a_renderer() -> App {
        let mut app = App::new();
        app.insert_sub_app(RenderApp, SubApp::new());
        app
    }

    #[test]
    fn the_game_waits_where_it_meets_the_renderer() {
        let slow_by = Duration::from_millis(5);
        let options = BenchOptions { slow_by, ..default() };
        let mut app = app_with_a_renderer();
        BenchPlugin::new(options).unwrap().slow_down(&mut app);

        let start = Instant::now();
        app.sub_app_mut(RenderApp).world_mut().run_schedule(ExtractSchedule);
        assert!(start.elapsed() >= slow_by, "{:?}", start.elapsed());
    }

    #[test]
    fn a_scene_with_a_renderer_is_not_loaded_before_it_draws() {
        let mut app = app_with_a_renderer();
        app.add_plugins(BenchPlugin::new(BenchOptions::default()).unwrap());
        assert!(!app.world().resource::<Drawn>().is_complete());
    }

    #[test]
    fn a_window_in_the_background_keeps_its_speed() {
        let mut app = App::new();
        app.add_plugins(BenchPlugin::new(BenchOptions::default()).unwrap());
        let settings = app.world().resource::<WinitSettings>();
        assert_eq!(settings.unfocused_mode, WinitSettings::continuous().unfocused_mode);
    }
}
