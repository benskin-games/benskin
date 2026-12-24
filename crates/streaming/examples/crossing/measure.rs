//! Measures the ride, and prints its line of numbers.

use std::{sync::atomic::Ordering, time::Instant};

use benskin_streaming::{
    domain::{encoding::Encoding, streams::TextureId},
    plugin::TextureStreams,
};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured},
};

use super::{Ask, Looked, Models, RenderTimes, Ride, Stages};

pub(super) fn measure(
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
pub(super) fn look(mut commands: Commands, ask: Res<Ask>, ride: Res<Ride>, looked: Res<Looked>) {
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
