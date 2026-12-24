mod failures;
mod growing;
mod limits;
mod memory;
mod removing;
mod shrinking;
mod smallest_size;

use super::*;

const A: TextureId = TextureId(1);
const B: TextureId = TextureId(2);
const MB: usize = 1024 * 1024;

fn load(texture: TextureId, size: u32) -> Command {
    Command::Load { texture, size }
}
fn forget(texture: TextureId, size: u32) -> Command {
    Command::Forget { texture, size }
}
fn upload(texture: TextureId, size: u32) -> Command {
    Command::Upload { texture, size }
}
fn show(texture: TextureId, size: u32) -> Command {
    Command::Show { texture, size }
}
fn loaded(texture: TextureId, size: u32) -> Event {
    Event::Loaded { texture, size }
}
fn uploaded(texture: TextureId, size: u32) -> Event {
    Event::Uploaded { texture, size }
}

fn streams(memory_budget: usize) -> Streams {
    Streams::new(Settings { memory_budget, ..Settings::default() }, Blocks::BC7)
}

fn chain(size: u32) -> usize {
    Blocks::BC7.chain_bytes(size)
}

/// Plans with the same need for every texture given, and answers every command with
/// success, until nothing is left to do.
fn settle(streams: &mut Streams, needs: &[(TextureId, f32)], now: f64) -> Vec<Command> {
    let mut all = Vec::new();
    for round in 0.. {
        for &(texture, pixels) in needs {
            streams.see(texture, pixels);
        }
        let commands = streams.plan(now);
        if commands.is_empty() {
            break;
        }
        assert!(round < 40, "the textures never settle: {commands:?}");
        for &command in &commands {
            match command {
                Command::Load { texture, size } => streams.handle(loaded(texture, size), now),
                Command::Upload { texture, size } => streams.handle(uploaded(texture, size), now),
                _ => {}
            }
        }
        all.extend(commands);
    }
    all
}

/// One texture with its smallest size on screen.
fn ready(memory_budget: usize, largest: u32) -> Streams {
    let mut streams = streams(memory_budget);
    streams.add(A, largest);
    settle(&mut streams, &[], 0.0);
    streams
}
