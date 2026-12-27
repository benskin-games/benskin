//! A bot that rides the simulation for hours, and the checks that watch it.

use std::{process::ExitCode, time::Duration};

use benskin_sim::{map::Map, riding::TOWN_THROTTLE};
use bevy::{prelude::*, time::TimeUpdateStrategy};

use crate::{
    SimulationPlugin,
    bike::{Bike, Controls},
    ground::Streamed,
    street,
};

/// The frames of one hour, at the fixed 16 ms step of the simulation.
pub const FRAMES_PER_HOUR: u64 = 225_000;

/// The most memory the process may gain after the first hour, in bytes.
///
/// The resident memory of a Bevy app moves with its allocator caches (about
/// half a megabyte between two samples here) before it settles. The limit stays
/// far under a real leak, and every sample is printed so a person can read the curve.
pub const MEMORY_GROWTH_LIMIT: u64 = 4_194_304;

/// The most entities the world may gain after the first hour.
pub const ENTITY_GROWTH_LIMIT: usize = 10;

/// How long the bike may go without moving while the throttle is on, in frames.
pub const STUCK_FRAMES: u64 = 625;

/// How close to a stop the bot chooses the next one, in metres.
const REACHED: f32 = 6.0;
/// How far in front of the bike the bot looks, in metres.
const LOOKS_AHEAD: f32 = 9.0;

/// How close to its start the bike is for a measure of the memory, in metres.
const AT_THE_START: f32 = 20.0;
/// How long into an hour the measure waits for the bike to come back there, in frames.
const LATEST_SAMPLE: u64 = FRAMES_PER_HOUR / 2;

/// How long the bot pushes against something before it backs away, in frames: far less than
/// [`STUCK_FRAMES`], so a bike that cannot back away either is still a problem.
const PATIENCE: u32 = 120;
/// How long it then backs away, in frames.
const BACKS_AWAY: u32 = 150;

/// What counts as moving, in metres.
pub const MOVED: f32 = 1.0;

/// A seeded rider: it rides from one crossing of the map to the next, then picks another.
pub struct Bot {
    seed: u64,
    state: u64,
    map: Map,
    /// The crossing or the end of a street where the bot goes.
    stop: (f32, f32),
    /// The one it comes from.
    last: (f32, f32),
    /// How far from the middle of the street it rides, in metres.
    aside: f32,
    blocked: Blocked,
}

impl Bot {
    /// A bot that replays exactly when given the same seed.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let map = street::map();
        // The bike starts on the main street, between two crossings.
        let (stop, last) = ((0.0, -30.0), (0.0, 90.0));
        let mut bot =
            Self { seed, state: seed, map, stop, last, aside: 0.0, blocked: Blocked::default() };
        bot.step_aside();
        bot
    }

    /// The seed that replays this bot.
    #[must_use]
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// SplitMix64, so the bot needs no dependency of its own.
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// Chooses the next stop. The bot turns back only at the end of a street.
    fn pick(&mut self) {
        let mut next = self.map.next_stops(self.stop);
        if next.len() > 1 {
            next.retain(|stop| *stop != self.last);
        }
        let choice = (self.next_u64() % next.len().max(1) as u64) as usize;
        self.last = self.stop;
        self.stop = next.get(choice).copied().unwrap_or(self.last);
        self.step_aside();
    }

    /// Chooses how far from the middle of the street to ride.
    fn step_aside(&mut self) {
        self.aside = (self.next_u64() % 401) as f32 / 100.0 - 2.0;
    }

    /// The controls of this frame: ride along the street to the next stop, at the chosen distance
    /// from its middle.
    pub fn controls(&mut self, bike: &Transform) -> Controls {
        let position = bike.translation.xz();
        if self.blocked.backs_away(position) {
            return BACK;
        }
        let mut stop = Vec2::from(self.stop);
        if position.distance(stop) < REACHED {
            self.pick();
            stop = Vec2::from(self.stop);
        }
        let last = Vec2::from(self.last);
        let along = (stop - last).normalize_or_zero();
        let done = (position - last).dot(along).max(0.0);
        // Aims at a point of the street in front of the bike.
        let ahead = (done + LOOKS_AHEAD).min(last.distance(stop));
        let aim = last + along * ahead + along.perp() * self.aside;
        let to_aim = aim - position;
        let yaw = bike.rotation.to_euler(EulerRot::YXZ).0;
        let turn = wrapped(f32::atan2(-to_aim.x, -to_aim.y) - yaw);
        let slowly = turn.abs() > 0.6 || position.distance(stop) < 20.0;
        let throttle = if slowly { 0.35 } else { TOWN_THROTTLE };
        Controls { throttle, steer: (turn * 1.5).clamp(-1.0, 1.0) }
    }
}

/// The controls of a bot that backs away from what it hit.
const BACK: Controls = Controls { throttle: -1.0, steer: 0.5 };

/// Notices that something holds the bike, such as a bench beside the road.
#[derive(Default)]
struct Blocked {
    /// Where the bike last moved, and for how many frames it has stayed there.
    at: Vec2,
    still: u32,
    /// How many frames the bot goes on backing away.
    back: u32,
}

impl Blocked {
    /// Whether the bot backs away in this frame.
    fn backs_away(&mut self, position: Vec2) -> bool {
        if self.back > 0 {
            self.back -= 1;
            return true;
        }
        if position.distance(self.at) > MOVED / 2.0 {
            (self.at, self.still) = (position, 0);
        }
        self.still += 1;
        if self.still > PATIENCE {
            (self.still, self.back) = (0, BACKS_AWAY);
        }
        self.back > 0
    }
}

/// An angle brought back into -π..π.
fn wrapped(angle: f32) -> f32 {
    (angle + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

/// Watches one ride, and remembers what went wrong.
pub struct Watch {
    anchor: Vec3,
    anchor_frame: u64,
    /// True once the bike can no longer be followed: gone, under the ground or not a number.
    pub lost: bool,
    /// One line per problem, with the frame where it showed.
    pub problems: Vec<String>,
}

impl Watch {
    /// A watch on a bike that starts at `bike`.
    #[must_use]
    pub fn new(bike: Vec3) -> Self {
        Self { anchor: bike, anchor_frame: 0, lost: false, problems: Vec::new() }
    }

    /// Checks one frame of the ride. `bike` is `None` when the bike is gone.
    pub fn sample(&mut self, frame: u64, bike: Option<Vec3>, throttle: f32) {
        if self.lost {
            return;
        }
        let Some(position) = bike else {
            self.lost = true;
            self.problems.push(format!("the bike left the world at frame {frame}"));
            return;
        };
        if position.is_nan() {
            self.lost = true;
            self.problems.push(format!("the bike is not a number at frame {frame}"));
            return;
        }
        if position.y < -5.0 {
            self.lost = true;
            self.problems
                .push(format!("the bike fell under the ground at frame {frame}: {position}"));
            return;
        }
        if throttle.abs() >= 0.2 {
            if position.distance(self.anchor) > MOVED {
                self.anchor = position;
                self.anchor_frame = frame;
            } else if frame - self.anchor_frame > STUCK_FRAMES {
                self.problems.push(format!(
                    "the bike did not move for {} frames, at frame {frame}",
                    frame - self.anchor_frame
                ));
                self.anchor_frame = frame;
            }
        } else {
            self.anchor = position;
            self.anchor_frame = frame;
        }
    }
}

/// The resident memory written in a `/proc/self/status` text, in bytes.
///
/// The kernel writes `VmRSS: 1234 kB`, a number of kibibytes.
#[must_use]
pub fn memory_from_status(status: &str) -> Option<u64> {
    let line = status.lines().find(|line| line.starts_with("VmRSS:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib * 1024)
}

/// The memory this process uses now, in bytes, where the system can tell.
#[must_use]
pub fn memory_bytes() -> Option<u64> {
    if cfg!(target_os = "linux") {
        memory_from_status(&std::fs::read_to_string("/proc/self/status").ok()?)
    } else if cfg!(target_os = "windows") {
        let script = format!("(Get-Process -Id {}).WorkingSet64", std::process::id());
        let output = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .output()
            .ok()?;
        String::from_utf8(output.stdout).ok()?.trim().parse().ok()
    } else {
        None
    }
}

/// The note to print when a ride is too short to judge memory growth.
///
/// Growth counts from the second hourly sample, so a ride of one or two hours
/// compares one sample with itself and can never report growth.
#[must_use]
pub fn memory_note(hours: u64) -> Option<&'static str> {
    (hours < 3).then_some("memory growth is not judged: it needs 3 hours or more")
}

/// The growth problems of a run, from its hourly samples.
///
/// The first hour warms up the engine, so growth counts from the second sample.
#[must_use]
pub fn growth_problems(memory: &[(u64, u64)], entities: &[(u64, usize)]) -> Vec<String> {
    let mut problems = Vec::new();
    if let (Some(&(base_hour, base)), Some(&(hour, last))) =
        (memory.get(1).or_else(|| memory.first()), memory.last())
        && last > base + MEMORY_GROWTH_LIMIT
    {
        problems.push(format!(
            "memory grew from {base} bytes at hour {base_hour} to {last} bytes by hour {hour}"
        ));
    }
    if let (Some(&(_, first)), Some(&(hour, last))) = (entities.first(), entities.last())
        && last > first + ENTITY_GROWTH_LIMIT
    {
        problems.push(format!("entities grew from {first} to {last} by hour {hour}"));
    }
    problems
}

/// What one long ride measured.
pub struct Report {
    /// The seed that replays this ride.
    pub seed: u64,
    /// How many frames were ridden.
    pub frames: u64,
    /// Memory after each hour, in bytes, where the system can tell.
    pub memory: Vec<(u64, u64)>,
    /// Entities after each hour.
    pub entities: Vec<(u64, usize)>,
    /// True when the bike was lost, so the checks stopped before the end.
    pub lost: bool,
    /// One line per problem; empty means the ride was clean.
    pub problems: Vec<String>,
}

impl Report {
    /// True when the ride found no problem.
    #[must_use]
    pub fn clean(&self) -> bool {
        self.problems.is_empty()
    }

    /// The report of a ride, from what its watch and its hourly samples found.
    ///
    /// Every problem of the watch reaches the report, then the growth problems.
    #[must_use]
    pub fn from_ride(
        seed: u64,
        frames: u64,
        watch: Watch,
        memory: Vec<(u64, u64)>,
        entities: Vec<(u64, usize)>,
    ) -> Self {
        let mut problems = watch.problems;
        let lost = watch.lost;
        problems.extend(growth_problems(&memory, &entities));
        Self { seed, frames, memory, entities, lost, problems }
    }
}

/// The exit code of a ride: failure when it found a problem, success when clean.
#[must_use]
pub fn exit_code(report: &Report) -> ExitCode {
    if report.clean() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// The entities that do not come and go with the bike.
fn lasting_entities(app: &mut App) -> usize {
    let world = app.world_mut();
    let streamed = world.query_filtered::<(), With<Streamed>>().iter(world).count();
    // `len` also counts the places of entities that are gone.
    world.entities().count_spawned() as usize - streamed
}

/// The transform of the bike, if it is still in the world.
fn bike(app: &mut App) -> Option<Transform> {
    let world = app.world_mut();
    world.query_filtered::<&Transform, With<Bike>>().single(world).ok().copied()
}

/// Rides the simulation for `frames` frames from `seed`, and checks the bike.
#[must_use]
pub fn ride(seed: u64, frames: u64) -> Report {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)));
    app.finish();
    app.cleanup();
    app.update();

    let mut bot = Bot::new(seed);
    let mut watch =
        Watch::new(bike(&mut app).map_or(Vec3::ZERO, |transform| transform.translation));
    let mut memory = Vec::new();
    let mut entities = Vec::new();
    let mut next_hour = 0;
    for frame in 0..frames {
        let Some(transform) = bike(&mut app) else {
            watch.sample(frame, None, 0.0);
            continue;
        };
        // The ground that exists depends on the place, so every hour is measured at the start.
        let (hour, late) = (frame / FRAMES_PER_HOUR, frame % FRAMES_PER_HOUR > LATEST_SAMPLE);
        if hour >= next_hour && (late || transform.translation.length() < AT_THE_START) {
            memory.extend(memory_bytes().map(|bytes| (hour, bytes)));
            entities.push((hour, lasting_entities(&mut app)));
            next_hour = hour + 1;
        }
        let controls = bot.controls(&transform);
        app.insert_resource(controls);
        app.update();
        watch.sample(
            frame,
            bike(&mut app).map(|transform| transform.translation),
            controls.throttle,
        );
    }

    Report::from_ride(bot.seed(), frames, watch, memory, entities)
}
