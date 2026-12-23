//! Debug-only frame timing log: median, 99th percentile and the share over 16.7 ms.

use bevy::{prelude::*, render::renderer::RenderAdapterInfo, time::Real};

const FRAME_BUDGET_MS: f32 = 16.7;
const LOG_EVERY_SECONDS: f32 = 10.0;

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

/// Logs the renderer and frame times in debug builds.
pub struct FrameLogPlugin;

impl Plugin for FrameLogPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FrameLog>().add_systems(Update, (log_adapter, record_frame));
    }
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
    fn over_budget_counts_frames_above_16_7_ms() {
        let mut samples = [16.7, 16.8, 10.0, 20.0];
        let summary = summarize(&mut samples).unwrap();
        assert_eq!(summary.over_budget, 0.5);
    }
}
