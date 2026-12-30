//! Frame times for debug and test builds, in the log and on the screen.

use bevy::{
    camera::RenderTarget, diagnostic::DiagnosticsStore, ecs::system::SystemParam,
    platform::time::Instant, prelude::*, render::renderer::RenderAdapterInfo, time::Real,
    window::PrimaryWindow,
};

use crate::{
    mirror::Eye, photo::takes_pictures, play::one_thread::wants_few_threads,
    quality::QualityChoice, settings_page::Page, ui::SMALL,
};

mod computer;
mod drawing;

use drawing::{DrawingTimesPlugin, Drawn, chip_ms};

const FRAME_BUDGET_MS: f32 = 16.7;
const LOG_EVERY_SECONDS: f32 = 10.0;
/// How often the numbers on the screen change, in seconds.
const SHOW_EVERY_SECONDS: f32 = 2.0;

/// Frame time summary for one run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameSummary {
    /// Number of frames measured.
    pub frames: usize,
    /// Middle frame time, in milliseconds.
    pub median_ms: f32,
    /// 99th percentile frame time, in milliseconds.
    pub p99_ms: f32,
    /// Share of frames over 16.7 ms, from 0 to 1.
    pub over_budget: f32,
}

/// Summarises frame times in milliseconds.
///
/// The input slice is sorted in place.
#[must_use]
pub fn summarize(samples: &mut [f32]) -> Option<FrameSummary> {
    if samples.is_empty() {
        return None;
    }
    samples.sort_by(f32::total_cmp);
    let over =
        samples.iter().filter(|&&ms| ms > FRAME_BUDGET_MS).count() as f32 / samples.len() as f32;
    Some(FrameSummary {
        frames: samples.len(),
        median_ms: percentile(samples, 0.5),
        p99_ms: percentile(samples, 0.99),
        over_budget: over,
    })
}

fn percentile(sorted: &[f32], fraction: f32) -> f32 {
    let len = sorted.len();
    let rank = ((fraction * len as f32).ceil() as usize).clamp(1, len);
    sorted[rank - 1]
}

/// Logs the renderer and frame times, and shows the frame rate on the screen. Only debug and
/// `android-test` builds add it: a player never sees it.
pub struct FrameLogPlugin;

impl Plugin for FrameLogPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(DrawingTimesPlugin)
            .init_resource::<FrameLog>()
            .add_systems(Startup, add_readout)
            .add_systems(First, start_work)
            .add_systems(Update, (log_adapter, record_frame, show_readout))
            .add_systems(Last, end_work);
    }
}

/// The frame times that the screen shows.
#[derive(Component, Default)]
struct Readout {
    samples: Vec<f32>,
    seconds: f32,
    work_started: Option<Instant>,
    work: Vec<f32>,
}

fn start_work(mut readout: Single<&mut Readout>) {
    readout.work_started = Some(Instant::now());
}

/// Notes how long the rules, the physics and the scene took, without the drawing and the waiting.
fn end_work(mut readout: Single<&mut Readout>) {
    if let Some(started) = readout.work_started.take() {
        readout.work.push(started.elapsed().as_secs_f32() * 1000.0);
    }
}

/// Puts the numbers at the bottom, between the thumbs.
fn add_readout(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(4),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(i32::MAX),
        ))
        .with_child((
            Readout::default(),
            Text::default(),
            TextFont { font_size: FontSize::Px(SMALL), ..default() },
            TextShadow::default(),
        ));
}

/// Changes the numbers every [`SHOW_EVERY_SECONDS`], from the frames since the last change.
fn show_readout(
    time: Res<Time<Real>>,
    info: Option<Res<RenderAdapterInfo>>,
    quality: Option<Res<QualityChoice>>,
    page: Option<Res<Page>>,
    drawing: Drawing,
    readout: Single<(&mut Readout, &mut Text, &mut Visibility)>,
) {
    let (mut readout, mut text, mut visibility) = readout.into_inner();
    // Nothing lies over a picture.
    let shown = if takes_pictures(page) { Visibility::Hidden } else { Visibility::Inherited };
    visibility.set_if_neq(shown);
    let seconds = time.delta_secs();
    readout.seconds += seconds;
    readout.samples.push(seconds * 1000.0);
    if readout.seconds < SHOW_EVERY_SECONDS {
        return;
    }
    if let Some(summary) = summarize(&mut readout.samples) {
        let quality = quality.map_or("", |quality| quality.tier.name());
        let backend = info.map(|info| info.backend.to_string()).unwrap_or_default();
        let work = summarize(&mut readout.work).map_or(0.0, |work| work.median_ms);
        text.0 = readout_line(&summary, work, quality, &backend);
        if let Some(more) = drawing.describe() {
            text.0 = format!("{}\n{more}", text.0);
        }
    }
    readout.samples.clear();
    readout.work.clear();
    readout.seconds = 0.0;
}

/// What the drawing costs, and how many pixels the street has.
#[derive(SystemParam)]
struct Drawing<'w, 's> {
    drawn: Option<Res<'w, Drawn>>,
    times: Option<Res<'w, DiagnosticsStore>>,
    choice: Option<Res<'w, QualityChoice>>,
    images: Option<Res<'w, Assets<Image>>>,
    window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    street: Query<'w, 's, &'static RenderTarget, Eye>,
}

impl Drawing<'_, '_> {
    fn describe(&self) -> Option<String> {
        let mut took = self.drawn.as_ref()?.take();
        let drawing = summarize(&mut took)?.median_ms;
        let chip = self.times.as_ref().and_then(|times| chip_ms(times));
        let screen = self.window.single().map(Window::physical_size).unwrap_or_default();
        let smaller = match self.street.single() {
            Ok(RenderTarget::Image(image)) => self.images.as_ref()?.get(&image.handle),
            _ => None,
        };
        let size = smaller.map_or(screen, Image::size);
        let platform = self.choice.as_ref().map_or("", |choice| choice.platform.name());
        let line = drawing_line(drawing, chip, size, platform);
        let threads = if wants_few_threads() { ", few threads" } else { "" };
        Some(line + &clock_words(computer::clock_ghz()) + threads)
    }
}

/// Such as `drawing 9 ms, chip 14 ms, 1280x720, built-in-chip`. `drawing` is the work of the processor for the
/// picture, beside the game. The longest of the game, the drawing and the chip sets the frame rate.
fn drawing_line(drawing: f32, chip: Option<f64>, size: UVec2, platform: &str) -> String {
    let chip = chip.map_or("unknown".into(), |chip| format!("{chip:.0} ms"));
    format!("drawing {drawing:.0} ms, chip {chip}, {}x{}, {platform}", size.x, size.y)
}

/// Such as `, 2.8 GHz`: how fast the processor runs. Nothing where nobody can say.
fn clock_words(gigahertz: Option<f32>) -> String {
    gigahertz.map_or(String::new(), |it| format!(", {it:.1} GHz"))
}

/// Such as `58 fps, slowest 24 ms, game 6 ms, medium, vulkan`. The slowest is the 99th percentile.
/// `game` is the time of the processor before it draws: when it is long, a lower quality helps
/// little.
fn readout_line(summary: &FrameSummary, work_ms: f32, quality: &str, backend: &str) -> String {
    let fps = 1000.0 / summary.median_ms.max(0.1);
    format!(
        "{fps:.0} fps, slowest {:.0} ms, game {work_ms:.0} ms, {quality}, {backend}",
        summary.p99_ms
    )
}

#[derive(Resource, Default)]
struct FrameLog {
    samples: Vec<f32>,
    since_log: f32,
}

fn log_adapter(info: Option<Res<RenderAdapterInfo>>, mut logged: Local<bool>) {
    if *logged {
        return;
    }
    let Some(info) = info else {
        return;
    };
    *logged = true;
    if let Some(computer) = computer::describe() {
        info!("computer: {computer}");
    }
    info!("renderer: backend={} gpu={} driver={}", info.backend, info.name, info.driver);
}

fn record_frame(time: Res<Time<Real>>, mut log: ResMut<FrameLog>) {
    let seconds = time.delta_secs();
    let ms = seconds * 1000.0;
    if ms <= 0.0 || !ms.is_finite() {
        return;
    }
    log.samples.push(ms);
    log.since_log += seconds;
    if log.since_log < LOG_EVERY_SECONDS {
        return;
    }
    if let Some(summary) = summarize(&mut log.samples) {
        info!(
            "frame times ({} frames): median={:.1} ms p99={:.1} ms over16.7={:.1}%",
            summary.frames,
            summary.median_ms,
            summary.p99_ms,
            summary.over_budget * 100.0
        );
    }
    log.since_log = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_samples_have_no_summary() {
        assert_eq!(summarize(&mut []), None);
    }

    #[test]
    fn median_and_p99_come_from_sorted_frames() {
        let mut samples = [10.0, 20.0, 30.0, 40.0, 100.0];
        let summary = summarize(&mut samples).unwrap();
        assert_eq!(summary.frames, 5);
        assert_eq!(summary.median_ms, 30.0);
        assert_eq!(summary.p99_ms, 100.0);
    }

    #[test]
    fn the_readout_names_the_rate_the_slowest_frame_and_the_settings() {
        let summary = FrameSummary { frames: 60, median_ms: 20.0, p99_ms: 33.4, over_budget: 1.0 };
        assert_eq!(
            readout_line(&summary, 6.2, "low", "vulkan"),
            "50 fps, slowest 33 ms, game 6 ms, low, vulkan"
        );
    }

    #[test]
    fn the_second_line_names_the_drawing_the_chip_and_the_pixels() {
        let size = UVec2::new(640, 360);
        let line = drawing_line(9.4, Some(14.2), size, "built-in-chip");
        assert_eq!(line, "drawing 9 ms, chip 14 ms, 640x360, built-in-chip");
        assert_eq!(
            drawing_line(9.4, None, size, "phone"),
            "drawing 9 ms, chip unknown, 640x360, phone"
        );
    }

    #[test]
    fn the_clock_of_the_processor_shows_where_it_is_known() {
        assert_eq!(clock_words(Some(2.807)), ", 2.8 GHz");
        assert_eq!(clock_words(None), "");
    }

    #[test]
    fn the_readout_changes_only_every_two_seconds() {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .add_systems(Startup, add_readout)
            .add_systems(Update, show_readout);
        let mut ride = |millis| {
            let step = std::time::Duration::from_millis(millis);
            app.world_mut().resource_mut::<Time<Real>>().advance_by(step);
            app.update();
            let world = app.world_mut();
            world.query_filtered::<&Text, With<Readout>>().single(world).unwrap().0.clone()
        };
        assert_eq!(ride(1000), "");
        assert!(ride(1000).starts_with("1 fps"));
    }

    #[test]
    fn over_budget_counts_frames_above_16_7_ms() {
        let mut samples = [16.7, 16.8, 10.0, 20.0];
        let summary = summarize(&mut samples).unwrap();
        assert_eq!(summary.over_budget, 0.5);
    }
}
