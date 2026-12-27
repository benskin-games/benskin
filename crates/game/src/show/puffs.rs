//! Small soft spots that live for a moment: drops that hit the ground, the water and the dust that
//! wheels throw up, the dust that a strong sun leaves in the wind, and the smoke of a broken bike.
//!
//! The processor moves them and writes them all into one mesh. So they cost one draw call, and they
//! work in a browser, which cannot move them on the graphics chip.

use std::ops::Range;

use avian3d::prelude::LinearVelocity;
use benskin_sim::relief::Surface;
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Fitted, Motorbike},
    cars::Car,
    ground::{Shape, Town},
    knock::Knocked,
    mirror::Eye,
    parts::Damage,
    quality::QualityChoice,
    seeds::{Behaviour, Seeds},
    sky::{self, Air},
    soil_look,
    stir::{Stirs, Waters},
    travel::{Over, RidesOver},
    washing::Washing,
    weather::Wetness,
};

mod drawing;
mod pool;
mod wheels;

use drawing::{draw, prepare};
use pool::{Puffs, Rolls, smoke_of, thrown_at};
use wheels::{OF_A_BIKE, WetTyres};

/// How many puffs live at once when no tier says it.
const PUFFS: u16 = 160;
/// Drops that hit the ground each second in the heaviest rain, for each puff that may live.
const SPLASHES: f32 = 2.8;
/// Clouds of the finest drops that a downpour throws up, each second, for each puff that may live.
const MIST: f32 = 0.05;
const MIST_SEEN: Range<f32> = 7.0..26.0;
/// How far ahead of the camera drops are seen to hit the ground, in metres. The camera is 8 m
/// behind the bike.
const SPLASHES_SEEN: Range<f32> = 5.0..18.0;
/// Beyond this distance from the camera, nobody sees what a wheel throws up, in metres.
const WHEELS_SEEN: f32 = 35.0;
/// Above this height over the ground, the wheels are in the air, in metres.
const IN_THE_AIR: f32 = 1.0;
/// Drops of spray behind one bike at full speed, each second.
const SPRAY: f32 = 70.0;
/// Drops that fly to both sides of a wheel in a puddle, at full speed, each second.
const SHEET: f32 = 230.0;
const THROWS_FROM: f32 = 0.3;
const SPLASHES_FROM: f32 = 0.35;
/// Puffs of smoke from a bike with every part broken, each second.
const SMOKE: f32 = 24.0;
/// Where the smoke leaves the engine, seen from the middle of the bike, in metres.
const ENGINE: Vec3 = Vec3::new(0.15, -0.1, 0.1);
/// Clouds of dust that a strong sun leaves in the wind, each second.
const GUSTS: f32 = 1.6;
const GUSTS_SEEN: Range<f32> = 10.0..34.0;
/// Puffs of dust for each metre per second that a hit takes from the bike.
const PUFFS_AT_A_HIT: f32 = 1.3;
const MOST_AT_A_HIT: u16 = 16;
/// How often a wet sponge throws drops each second, how hard, how far from the middle
/// of the bike and how high above it the sponge is, in metres, and how fast it goes to and fro.
const WASHED: f32 = 14.0;
const SPONGE_THROWS: f32 = 0.5;
const SPONGE_AT: Vec2 = Vec2::new(0.35, 0.1);
const SPONGE_TURNS: f32 = 2.6;
/// How thick this dust is, from 0 to 1, on a dry street.
const HIT_DUST: f32 = 0.5;

/// Shows the puffs.
pub struct PuffsViewPlugin;

impl Plugin for PuffsViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Puffs>()
            .init_resource::<Seeds>()
            .add_message::<AssetEvent<Mesh>>()
            .register_required_components::<Motorbike, WetTyres>()
            .register_required_components::<Car, WetTyres>()
            .add_systems(Startup, prepare)
            .add_systems(RidesOver, go_on)
            .add_systems(
                Update,
                (pass, wheels::roll, blow, smoke, burst, rinse, draw)
                    .chain()
                    .after(sky::light_the_street),
            );
    }
}

/// Dust in the air keeps its place in the country when the next map takes over.
fn go_on(over: Res<Over>, mut puffs: ResMut<Puffs>) {
    for puff in &mut puffs.alive {
        puff.at = over.place(puff.at);
        puff.velocity = over.turn() * puff.velocity;
    }
}

/// The puffs live on for one frame. What follows adds new ones, the first system first: when many
/// live already, the last ones find no room.
fn pass(
    time: Res<Time>,
    tier: Option<Res<QualityChoice>>,
    (seeds, mut puffs): (Res<Seeds>, ResMut<Puffs>),
) {
    puffs.seed = seeds.of(Behaviour::Puffs);
    puffs.most = tier.map_or(PUFFS, |tier| tier.level().settings().puffs);
    puffs.step(time.delta_secs());
}

fn blow(
    time: Res<Time>,
    (air, wetness, shape, town): (Res<Air>, Res<Wetness>, Res<Shape>, Res<Town>),
    camera: Single<&Transform, Eye>,
    bikes: Query<(&Transform, &LinearVelocity, Option<&Fitted>), With<Motorbike>>,
    (waters, mut stirs): (Waters, MessageReader<Stirs>),
    mut puffs: ResMut<Puffs>,
) {
    let seconds = time.delta_secs();
    let puffs = &mut *puffs;
    let soils = town.0.shown().soils();
    // Drops hit the water of a river, not its bed.
    let on_the_ground =
        |at: Vec2| Vec3::new(at.x, shape.0.height(at.x, at.y).max(waters.open_level(at)), at.y);

    let hits = SPLASHES * f32::from(puffs.most) * air.rain();
    for _ in 0..puffs.splashes.take(hits, seconds) {
        let at = puffs.place_ahead(&camera, SPLASHES_SEEN);
        puffs.splash(on_the_ground(at));
    }
    let clouds = MIST * f32::from(puffs.most) * air.rain().powi(2);
    for _ in 0..puffs.mist.take(clouds, seconds) {
        let at = puffs.place_ahead(&camera, MIST_SEEN);
        puffs.mist(on_the_ground(at));
    }
    for _ in 0..puffs.gusts.take(GUSTS * air.dust(), seconds) {
        let at = puffs.place_ahead(&camera, GUSTS_SEEN);
        puffs.gust(on_the_ground(at), air.dust(), soil_look::dust(&soils, at));
    }
    for Stirs { at, strength } in stirs.read().copied() {
        let is_seen = at.distance(camera.translation.xz()) < WHEELS_SEEN;
        if strength > THROWS_FROM
            && is_seen
            && let Some(level) = waters.level(at)
        {
            let muddy = soil_look::muddy_water(&soils, at);
            puffs.kick(Vec3::new(at.x, level, at.y), strength, muddy);
        }
    }
    for (bike, velocity, fitted) in &bikes {
        let share = thrown_at(velocity.length());
        if share == 0.0 || bike.translation.distance(camera.translation) > WHEELS_SEEN {
            continue;
        }
        let [_, wheel] = bike::wheels(bike, bike::kind_of(fitted));
        let ground = on_the_ground(wheel.xz());
        if bike.translation.y - ground.y > IN_THE_AIR {
            continue;
        }
        let muddy = || soil_look::muddy_water(&soils, wheel.xz());
        if let Some(level) = waters.level(wheel.xz()) {
            let water = ground.with_y(level);
            for _ in 0..puffs.thrown.take(SHEET * share, seconds) {
                puffs.sheet(water, velocity.0, share, muddy());
            }
            continue;
        }
        let surface = shape.0.surface(wheel.x, wheel.z);
        if wetness.0 > SPLASHES_FROM || surface == Surface::WetEarth {
            for _ in 0..puffs.thrown.take(SPRAY * share, seconds) {
                puffs.spray(ground, velocity.0, muddy());
            }
        }
    }
}

fn smoke(
    time: Res<Time>,
    bikes: Query<(&Transform, &LinearVelocity, &Damage), With<Bike>>,
    mut puffs: ResMut<Puffs>,
) {
    for (bike, velocity, damage) in &bikes {
        for _ in 0..puffs.smoke.take(SMOKE * smoke_of(damage.0), time.delta_secs()) {
            puffs.smoke(bike.transform_point(ENGINE), velocity.0);
        }
    }
}

/// The dust that a hard hit throws up, and what was dirt on the bike.
fn burst(
    (wetness, shape, town): (Res<Wetness>, Res<Shape>, Res<Town>),
    bikes: Query<(&Transform, &Knocked), Added<Knocked>>,
    mut puffs: ResMut<Puffs>,
) {
    for (bike, knocked) in &bikes {
        let at = bike.translation - knocked.away * bike::WHEELBASE / 2.0;
        let earth = soil_look::dust(&town.0.shown().soils(), at.xz());
        let dry = 1.0 - wetness.0.clamp(0.0, 0.7);
        let count = (PUFFS_AT_A_HIT * knocked.shock.lost()) as u16;
        let ground = at.with_y(shape.0.height(at.x, at.z) + 0.2);
        let ridden = knocked.away * knocked.shock.lost();
        let rolls = Rolls { tyre: OF_A_BIKE[0], ground, ridden, deep: 0.0 };
        for _ in 0..count.min(MOST_AT_A_HIT) {
            puffs.dust(rolls, HIT_DUST * dry, earth);
        }
    }
}

/// The water that runs down a bike while someone washes it.
fn rinse(
    time: Res<Time>,
    washing: Option<Res<Washing>>,
    bike: Option<Single<&Transform, With<Bike>>>,
    mut puffs: ResMut<Puffs>,
) {
    let Some(bike) = bike.filter(|_| washing.is_some_and(|it| it.runs())) else { return };
    // The sponge goes to and fro, on one side and then on the other.
    let (along, side) = (time.elapsed_secs() * SPONGE_TURNS).sin_cos();
    let along = along * bike::WHEELBASE / 2.0;
    let side = SPONGE_AT.x.copysign(side);
    for _ in 0..puffs.thrown.take(WASHED, time.delta_secs()) {
        let at = bike.transform_point(Vec3::new(side, SPONGE_AT.y, along));
        puffs.kick(at, SPONGE_THROWS, Color::WHITE);
    }
}

#[cfg(test)]
mod tests;
