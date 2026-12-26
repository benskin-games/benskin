//! `just gates first-road mountain-town`: the whole game rides from one map to the next one, with
//! nothing on the screen, and prints how long the frames around the gate take. The time of the
//! graphics chip is not in them. `--pictures <folder>` shows the game instead, and takes pictures around
//! the change of the map, with the number of triangles and draw calls. `--back` looks back, and `--phone`
//! draws what the lowest level of a phone draws.

use std::{
    process::ExitCode,
    time::{Duration, Instant},
};

use benskin_sim::{
    quality::Platform,
    region::{Gate, Region},
    seeds::Seeds,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

use crate::{
    adapters::MemoryStore,
    app,
    bike::{self, Bike},
    client::Client,
    ground::{Shape, Town},
    mirror::Eye,
    ports::TextStore,
    travel,
};

mod pictures;

/// One frame of the game, in seconds.
const FRAME: f32 = 1.0 / 60.0;
/// How long the game loads its first map, in seconds on a clock.
const LOADS: u64 = 8;
/// The next map is ready after this many seconds, or something is wrong.
const PATIENCE: u64 = 60;
/// The bike starts this far from the gate, in metres.
const BEFORE: f32 = 60.0;
/// How fast the bike comes, in metres per second.
const SPEED: f32 = 12.0;
/// How many frames after the change of map belong to it.
const AFTER: usize = 240;

/// Measures the way through one gate.
pub fn main() -> ExitCode {
    let mut words: Vec<_> = std::env::args().skip(1).collect();
    let mut has =
        |word| words.iter().position(|it| it == word).map(|at| words.remove(at)).is_some();
    let looks_back = has("--back");
    let platform = if has("--phone") { Platform::Phone } else { Platform::of_this_build() };
    let out = words.iter().position(|it| it == "--pictures").map(|at| {
        let out = words.drain(at..).nth(1);
        std::path::PathBuf::from(out.unwrap_or_else(|| "target/gates".into()))
    });
    let asked: Vec<_> = words.iter().map(|key| Region::from_key(key)).collect();
    let (from, to) = match asked[..] {
        [] => (Region::FirstRoad, Region::MountainTown),
        [Some(from), Some(to)] => (from, to),
        _ => {
            eprintln!("usage: gates <map> <next map>, from {:?}", Region::ALL.map(Region::key));
            return ExitCode::FAILURE;
        }
    };
    let Some(gate) = travel::land(from).0.gate_to(to).copied() else {
        eprintln!("no gate leads from {} to {}", from.key(), to.key());
        return ExitCode::FAILURE;
    };
    println!("from {} to {}", from.key(), to.key());
    match out {
        Some(out) => pictures::take(from, gate, (looks_back, platform), out),
        None => ride(from, gate),
    }
    ExitCode::SUCCESS
}

fn ride(from: Region, gate: Gate) {
    let mut app = app::build_unseen(saved);
    travel::start_on(&mut app, from);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(FRAME)));
    app.finish();
    app.cleanup();
    let began = Instant::now();
    app.update();
    println!("the first frame: {:.0} ms", began.elapsed().as_secs_f32() * 1000.0);
    frames(&mut app, LOADS, |_| false);
    let began = Instant::now();
    frames(&mut app, PATIENCE, |app| {
        put(app.world_mut(), gate, BEFORE, SPEED);
        travel::is_ready(app.world(), &gate)
    });
    println!("the next map was ready after {:.1} s", began.elapsed().as_secs_f32());
    let mut slow = Vec::new();
    let mut crossed = None;
    for frame in 0..2000 {
        if crossed.is_none() {
            put(app.world_mut(), gate, SPEED * FRAME * (60.0 - frame as f32), SPEED);
        }
        let before = in_the_country(&mut app);
        let began = Instant::now();
        app.update();
        slow.push(began.elapsed().as_secs_f32() * 1000.0);
        if crossed.is_none() && app.world().resource::<Town>().0.region == gate.to {
            crossed = Some(frame);
            for ((name, from), (_, to)) in before.into_iter().zip(in_the_country(&mut app)) {
                println!("the {name} moved by {:.2} m in that frame", from.distance(to));
            }
        }
        if crossed.is_some_and(|it| frame > it + AFTER) {
            break;
        }
    }
    let Some(crossed) = crossed else {
        println!("the bike never came through the gate");
        return;
    };
    println!("the frame that changes the map: {:.1} ms", slow[crossed]);
    let mut around: Vec<_> =
        slow.iter().copied().enumerate().filter(|it| it.0 != crossed).collect();
    around.sort_by(|one, other| other.1.total_cmp(&one.1));
    for (frame, took) in around.iter().take(6) {
        println!("{took:8.1} ms, {} frames after it", frame.cast_signed() - crossed.cast_signed());
    }
}

/// Where the bike and the camera are in the country.
fn in_the_country(app: &mut App) -> [(&'static str, Vec3); 2] {
    let world = app.world_mut();
    let laid = world.resource::<Town>().0.region.laid();
    let bike = world.query_filtered::<&Transform, With<Bike>>().iter(world).next().copied();
    let camera = world.query_filtered::<&Transform, Eye>().iter(world).next().copied();
    [("bike", bike), ("camera", camera)].map(|(name, place)| {
        let at = place.unwrap_or_default().translation;
        let (x, z) = laid.out((at.x, at.z));
        (name, Vec3::new(x, at.y, z))
    })
}

/// A new game on the lowest quality, which does not ask for one first.
fn saved(name: &str) -> MemoryStore {
    let store = MemoryStore::default();
    let text = match name {
        "quality" => "low".into(),
        "seed" => Seeds::STANDARD.to_text(),
        _ => return store,
    };
    // Nothing can go wrong in memory.
    let _ = store.save(&text);
    store
}

/// Lets the game run for this many seconds on a clock at most, in real time, until `ends` says so.
fn frames(app: &mut App, seconds: u64, ends: impl Fn(&mut App) -> bool) {
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(seconds) && !ends(app) {
        let frame = Instant::now();
        app.update();
        std::thread::sleep(Duration::from_secs_f32(FRAME).saturating_sub(frame.elapsed()));
    }
}

/// Puts the bike this far before the gate, alone and on its way to it, or away from it at a speed
/// below 0.
fn put(world: &mut World, gate: Gate, metres: f32, speed: f32) {
    let clients: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
    for client in clients {
        world.despawn(client);
    }
    let inwards = Vec2::from(gate.inwards);
    let at = Vec2::from(gate.at) + inwards * metres;
    let place = bike::standing(world.resource::<Shape>(), at.x, at.y)
        .with_rotation(bike::looking(-inwards * speed.signum()));
    let mut bikes = world
        .query_filtered::<(&mut Transform, &mut avian3d::prelude::LinearVelocity), With<Bike>>();
    for (mut bike, mut velocity) in bikes.iter_mut(world) {
        *bike = place;
        velocity.0 = bike::heading(&place) * speed.abs();
    }
}
