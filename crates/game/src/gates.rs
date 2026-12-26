//! `just gates first-road mountain-town`: the whole game rides from one map to the next one, with
//! nothing on the screen, and prints how long the frames around the gate take. The time of the
//! graphics chip is not in them.

use std::{
    process::ExitCode,
    time::{Duration, Instant},
};

use benskin_sim::{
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
    ports::TextStore,
    travel,
};

/// One frame of the game, in seconds.
const FRAME: f32 = 1.0 / 60.0;
/// How long the game loads its first map, in seconds on a clock.
const LOADS: u64 = 8;
/// The next map is ready after this many seconds, or something is wrong.
const PATIENCE: u64 = 60;
/// The bike starts this far from the gate, in metres.
const BEFORE: f32 = 60.0;
/// How many frames after the change of map belong to it.
const AFTER: usize = 240;

/// Measures the way through one gate.
pub fn main() -> ExitCode {
    let asked: Vec<_> = std::env::args().skip(1).map(|key| Region::from_key(&key)).collect();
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
    ride(from, gate);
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
        put(app, gate, BEFORE);
        travel::is_ready(app.world(), &gate)
    });
    println!("the next map was ready after {:.1} s", began.elapsed().as_secs_f32());
    let mut slow = Vec::new();
    let mut crossed = None;
    for frame in 0..2000 {
        if crossed.is_none() {
            put(&mut app, gate, 0.0);
        }
        let began = Instant::now();
        app.update();
        slow.push(began.elapsed().as_secs_f32() * 1000.0);
        if crossed.is_none() && app.world().resource::<Town>().0.region == gate.to {
            crossed = Some(frame);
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

/// Puts the bike this far before the gate, alone and on its way to it.
fn put(app: &mut App, gate: Gate, metres: f32) {
    let world = app.world_mut();
    let clients: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
    for client in clients {
        world.despawn(client);
    }
    let inwards = Vec2::from(gate.inwards);
    let at = Vec2::from(gate.at) + inwards * metres;
    let place = bike::standing(world.resource::<Shape>(), at.x, at.y)
        .with_rotation(bike::looking(-inwards));
    let mut bikes = world
        .query_filtered::<(&mut Transform, &mut avian3d::prelude::LinearVelocity), With<Bike>>();
    for (mut bike, mut velocity) in bikes.iter_mut(world) {
        *bike = place;
        velocity.0 = bike::heading(&place) * 12.0;
    }
}
