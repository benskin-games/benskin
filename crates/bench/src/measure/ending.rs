//! The end of a run: it writes the report and stops the app.

use std::{fs, io, path::Path};

use bevy::{
    prelude::*,
    render::renderer::RenderAdapterInfo,
    window::{Monitor, PrimaryWindow},
};

use super::{Finished, Run, Scene, milliseconds};
use crate::{
    budget::this_platform,
    machine,
    memory::MemoryWatch,
    report::Report,
    stats::{Summary, follows_the_screen, percent_over},
};

/// Starts the line of the log that holds the JSON.
const LOG_MARK: &str = "BENCH_JSON";

/// Writes the report, then stops the app.
pub(super) fn finish(world: &mut World) {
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
    // A computer that stands for a phone has more RAM than the weakest one, which must hold.
    let ram_mib = (run.platform == this_platform()).then(machine::ram_mib).flatten();
    let tier = scene.quality_tier.as_ref().map(|tier| tier.name.as_str());
    let budgets = run.budgets.for_run(&run.platform, tier, ram_mib);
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
        over_limit_percent: percent_over(&run.frames, budgets.frame_ms),
        physics_ms: Summary::of(&run.physics),
        triangles: Summary::of(&run.triangles),
        draw_calls: Summary::of(&run.draw_calls),
        memory_mb: world.get_resource::<MemoryWatch>().and_then(MemoryWatch::peak_mb),
        budgets,
    }
}

/// A run that somebody closes has no report, so it must not look like a success.
pub(super) fn refuse_an_early_end(
    mut exits: ResMut<Messages<AppExit>>,
    finished: Option<Res<Finished>>,
) {
    if finished.is_none() && !exits.is_empty() {
        error!("the run stopped before its end: there is no report");
        exits.write(AppExit::error());
    }
}
