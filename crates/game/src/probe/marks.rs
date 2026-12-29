//! Writes the clock of the card at some moments of a frame, also between the passes, where the edge samples
//! are joined. Not for main.

use bevy::{
    core_pipeline::{
        Core3d, Core3dSystems,
        core_3d::main_transparent_pass_3d,
        upscaling::upscaling,
    },
    prelude::*,
    render::{
        RenderApp,
        render_resource::{
            Buffer, BufferDescriptor, BufferUsages, CommandEncoderDescriptor, MapMode,
        },
        renderer::{
            PendingCommandBuffers, RenderContext, RenderDevice, RenderGraph, RenderGraphSystems,
            RenderQueue, ViewQuery,
        },
        view::ViewTarget,
    },
};
use wgpu::{QuerySet, QuerySetDescriptor, QueryType};
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};

const NAMES: [&str; 8] = [
    "start",
    "small_cameras_and_shared",
    "main_before_opaque",
    "opaque_and_join",
    "folds_and_join",
    "transparent_and_join",
    "main_rest_and_upscaling",
    "after_main",
];
const COUNT: u32 = 8;

struct Slot {
    set: QuerySet,
    resolved: Buffer,
    read: Buffer,
    written: AtomicU32,
    // 0 free, 1 on its way, 2 ready.
    state: Arc<AtomicU32>,
}

#[derive(Resource)]
pub struct Marks {
    slots: Vec<Slot>,
    now: Option<usize>,
    period: f64,
    sums: [f64; 8],
    frames: u32,
    since: std::time::Instant,
}

impl FromWorld for Marks {
    fn from_world(world: &mut World) -> Self {
        let device = world.resource::<RenderDevice>();
        let buffer = |usage| {
            device.create_buffer(&BufferDescriptor {
                label: Some("marks"),
                size: u64::from(COUNT) * 8,
                usage,
                mapped_at_creation: false,
            })
        };
        let slots = (0..6)
            .map(|_| Slot {
                set: device.wgpu_device().create_query_set(&QuerySetDescriptor {
                    label: Some("marks"),
                    ty: QueryType::Timestamp,
                    count: COUNT,
                }),
                resolved: buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC),
                read: buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ),
                written: AtomicU32::new(0),
                state: Arc::default(),
            })
            .collect();
        let period = f64::from(world.resource::<RenderQueue>().get_timestamp_period());
        let since = std::time::Instant::now();
        Self { slots, now: None, period, sums: [0.0; 8], frames: 0, since }
    }
}

fn mark<const N: u32>(_: ViewQuery<(&ViewTarget, &crate::show::folds::Folds)>, marks: Res<Marks>, mut ctx: RenderContext) {
    if let Some(slot) = marks.now.map(|it| &marks.slots[it]) {
        ctx.command_encoder().write_timestamp(&slot.set, N);
        slot.written.fetch_or(1 << N, Ordering::Relaxed);
    }
}

fn begin(mut marks: ResMut<Marks>, device: Res<RenderDevice>, mut pending: ResMut<PendingCommandBuffers>) {
    let marks = &mut *marks;
    for slot in &marks.slots {
        if slot.state.load(Ordering::Acquire) != 2 {
            continue;
        }
        let times: Vec<u64> = slot
            .read
            .slice(..)
            .get_mapped_range()
            .expect("mapped")
            .chunks_exact(8)
            .map(|it| it.iter().rev().fold(0, |sum, byte| (sum << 8) | u64::from(*byte)))
            .collect();
        slot.read.unmap();
        slot.state.store(0, Ordering::Release);
        for (number, pair) in times.windows(2).enumerate() {
            marks.sums[number + 1] += pair[1].saturating_sub(pair[0]) as f64 * marks.period / 1e6;
        }
        marks.frames += 1;
    }
    if marks.since.elapsed().as_secs_f32() >= 5.0 && marks.frames > 0 {
        for (name, sum) in NAMES.iter().zip(marks.sums).skip(1) {
            info!("MARK {name} {:.4}", sum / f64::from(marks.frames));
        }
        info!("MARK all {:.4} frames {}", marks.sums.iter().sum::<f64>() / f64::from(marks.frames), marks.frames);
        (marks.sums, marks.frames, marks.since) = ([0.0; 8], 0, std::time::Instant::now());
    }
    marks.now = marks.slots.iter().position(|it| it.state.load(Ordering::Acquire) == 0);
    if let Some(slot) = marks.now.map(|it| &marks.slots[it]) {
        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
        encoder.write_timestamp(&slot.set, 0);
        slot.written.store(1, Ordering::Relaxed);
        pending.push_encoder(encoder, "marks");
    }
}

fn end(marks: Res<Marks>, device: Res<RenderDevice>, mut pending: ResMut<PendingCommandBuffers>) {
    if let Some(slot) = marks.now.map(|it| &marks.slots[it]) {
        if slot.written.load(Ordering::Relaxed) != 0x7f {
            return;
        }
        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
        encoder.write_timestamp(&slot.set, 7);
        encoder.resolve_query_set(&slot.set, 0..COUNT, &slot.resolved, 0);
        encoder.copy_buffer_to_buffer(&slot.resolved, 0, &slot.read, 0, u64::from(COUNT) * 8);
        pending.push_encoder(encoder, "marks");
        slot.written.store(0x80, Ordering::Relaxed);
    }
}

fn ask(marks: Res<Marks>) {
    if let Some(slot) = marks.now.map(|it| &marks.slots[it]) {
        if slot.written.load(Ordering::Relaxed) != 0x80 {
            return;
        }
        slot.state.store(1, Ordering::Release);
        let state = slot.state.clone();
        slot.read.slice(..).map_async(MapMode::Read, move |it| {
            state.store(if it.is_ok() { 2 } else { 0 }, Ordering::Release);
        });
    }
}

pub fn add(app: &mut App) {
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render
        .add_systems(
            RenderGraph,
            (
                begin.in_set(RenderGraphSystems::Begin),
                end.after(RenderGraphSystems::Render).before(RenderGraphSystems::Submit),
                ask.in_set(RenderGraphSystems::Finish),
            ),
        )
        .add_systems(
            Core3d,
            (
                mark::<1>.before(Core3dSystems::Prepass),
                mark::<2>.in_set(Core3dSystems::MainPass).before(crate::show::folds::opaque::paint_the_opaque),
                mark::<3>.after(crate::show::folds::opaque::paint_the_opaque).before(crate::show::folds::draw::darken),
                mark::<4>.after(crate::show::folds::draw::darken).before(main_transparent_pass_3d),
                mark::<5>.in_set(Core3dSystems::MainPass).after(main_transparent_pass_3d),
                mark::<6>.after(upscaling),
            ),
        );
}
