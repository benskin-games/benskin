//! Pictures from just before the next map takes over and from the frames after it, with the game nearly
//! standing still. They must look the same.

use std::{path::PathBuf, time::Duration};

use benskin_bench::{Drawn, count_what_is_drawn};
use benskin_sim::{
    quality::Platform,
    region::{Gate, Region},
};
use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    time::TimeUpdateStrategy,
    window::{PrimaryWindow, WindowResolution},
};

use super::{FRAME, put, saved};
use crate::{
    adapters, app,
    quality::QualityChoice,
    town_view::Veil,
    travel::{self, Journey},
};

/// Where the bike stands behind the gate, in metres: the game itself changes the map a little later.
const BEHIND: f32 = 14.0;
/// So long the town loads, and so long everything around the bike comes, in frames.
const LOADS: u32 = 150;
/// The frames after the change that get a picture.
const SHOWN: [u32; 5] = [0, 1, 4, 20, 90];

/// How long a frame around the change takes for the game: next to nothing moves.
const STILL: Duration = Duration::from_micros(100);

#[derive(Resource)]
struct Plan {
    out: PathBuf,
    gate: Gate,
    /// Frames since the bike stands there, and since the change.
    waits: u32,
    since: Option<u32>,
}

/// Rides over this gate and takes the pictures.
pub(super) fn take(
    from: Region,
    gate: Gate,
    (looks_back, platform): (bool, Platform),
    out: PathBuf,
) {
    let mut app = app::build(saved);
    app.world_mut().resource_mut::<QualityChoice>().platform = platform;
    count_what_is_drawn(&mut app);
    travel::start_on(&mut app, from);
    let mut windows = app.world_mut().query_filtered::<&mut Window, With<PrimaryWindow>>();
    for mut window in windows.iter_mut(app.world_mut()) {
        window.resolution = WindowResolution::new(960, 540);
    }
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(FRAME)))
        .insert_resource(Plan { out, gate, waits: 0, since: None })
        .add_systems(First, move |world: &mut World| go_on(world, looks_back));
    adapters::run(&mut app);
}

fn go_on(world: &mut World, looks_back: bool) {
    let mut asked = world.query_filtered::<(), With<Screenshot>>();
    if asked.iter(world).next().is_some() {
        return;
    }
    let plan = world.resource::<Plan>();
    let (gate, waits, since) = (plan.gate, plan.waits, plan.since);
    let name = match since {
        None => {
            if waits <= LOADS || !travel::is_ready(world, &gate) {
                put(world, gate, -BEHIND, if looks_back { -0.01 } else { 0.01 });
                // Behind the veil, the ride and the camera stand still.
                let is_open = world.resource::<Veil>().darkness() == 0.0;
                world.resource_mut::<Plan>().waits += u32::from(is_open && waits <= LOADS);
                return;
            }
            world.insert_resource(TimeUpdateStrategy::ManualDuration(STILL));
            world.resource_mut::<Plan>().since = Some(0);
            return;
        }
        Some(0) => {
            world.resource_mut::<Plan>().since = Some(1);
            "before".into()
        }
        Some(since) => {
            if since == 2 {
                world.insert_resource(Journey::RidesOver(gate.to));
            }
            world.resource_mut::<Plan>().since = Some(since + 1);
            let Some(after) = since.checked_sub(2).filter(|it| SHOWN.contains(it)) else {
                if since > SHOWN[SHOWN.len() - 1] + 2 {
                    world.write_message(AppExit::Success);
                }
                return;
            };
            format!("after-{after}")
        }
    };
    let path = world.resource::<Plan>().out.join(format!("{name}.png"));
    let drawn = world.resource::<Drawn>();
    let (triangles, draw_calls) = (drawn.triangles(), drawn.draw_calls());
    println!("{}: {triangles} triangles, {draw_calls} draw calls", path.display());
    world.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
}
