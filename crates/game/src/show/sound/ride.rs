//! What happens during the ride, as sounds: hits, breaking parts, skids, puddles, voices and dogs.

use avian3d::prelude::{CollidingEntities, LinearVelocity};
use benskin_sim::{
    chase::Beast,
    comfort::Mood,
    map::{HALF_WIDTH, Map},
    pair::has_a_free_seat,
    parts::Part,
    riding::TOP_SPEED,
};
use bevy::prelude::*;

use super::{Heard, Sound};
use crate::{
    bike::{self, Bike, Controls},
    chase::{Bitten, Chased},
    client::{Client, Passenger},
    crossing::Scared,
    ground::Town,
    hazard::Puddle,
    parts::PartBroke,
    riders::{Touched, Waving},
    runaway::Runner,
    seeds::{Behaviour, Dice, Seeds},
    strangers::Robbed,
    theft::{News, What},
    weather::Day,
};

/// The player hears a softer jolt only through the client, in metres per second.
const SOFT: f32 = 0.9;
/// A jolt this hard is as loud as it gets, in metres per second.
const LOUDEST: f32 = 6.0;
/// A jolt from the side or the front sounds like a crash from here, in metres per second. What breaks
/// has its own rule, in `benskin_sim::crash`.
const CRASHES_FROM: f32 = 2.0;
/// One hit shakes the bike several times. The player hears it once, in seconds.
const ONE_HIT: f32 = 0.35;
/// A slower bike stops without a skid, in metres per second.
const SKIDS_FROM: f32 = 6.0;
/// A slower bike goes through a puddle without a splash, in metres per second.
const SPLASHES_FROM: f32 = 2.0;
/// Nobody shouts again so soon, in seconds.
const BREATH: f32 = 2.5;
/// Someone who waits calls a driver who comes this close, in metres.
const CALLS_FROM: f32 = 16.0;
/// Seconds between two barks in the dark, at least and at most.
const BARKS_EVERY: (f32, f32) = (18.0, 50.0);
/// From this hour, the dogs answer each other.
const DOGS_WAKE: f32 = 18.5;
/// A dog growls at a driver who stays this long in the dark, in seconds.
const TOO_LONG: f32 = 6.0;
/// A bike slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.5;

pub(super) struct RideSoundsPlugin;

impl Plugin for RideSoundsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Seeds>()
            .add_message::<PartBroke>()
            .add_message::<Touched>()
            .add_message::<Scared>()
            .add_message::<Chased>()
            .add_message::<Bitten>()
            .add_message::<Robbed>()
            .add_message::<News>()
            .add_systems(FixedUpdate, (hits, splash).after(bike::drive))
            .add_systems(
                Update,
                (breaks, skid, voices, calls, thief, dogs, angry_dogs).before(super::play),
            );
    }
}

/// What a jolt sounds like. Up and down is the road. Any other hard one is something in the way.
fn hit(jolt: Vec3) -> Option<Heard> {
    let strong = jolt.length();
    if strong < SOFT {
        return None;
    }
    let crash = jolt.xz().length() > CRASHES_FROM;
    let sound = if crash { Sound::HitHard } else { Sound::HitLight };
    Some(Heard::here(sound).with_strength((strong / LOUDEST).max(0.25)))
}

fn hits(
    time: Res<Time>,
    velocity: Single<&LinearVelocity, With<Bike>>,
    mut before: Local<Option<Vec3>>,
    mut spared: Local<f32>,
    mut heard: MessageWriter<Heard>,
) {
    let jolt = velocity.0 - before.replace(velocity.0).unwrap_or(velocity.0);
    *spared -= time.delta_secs();
    if *spared <= 0.0
        && let Some(hit) = hit(jolt)
    {
        *spared = ONE_HIT;
        heard.write(hit);
    }
}

fn splash(
    bike: Single<(Entity, &LinearVelocity), With<Bike>>,
    puddles: Query<&CollidingEntities, With<Puddle>>,
    mut wet: Local<bool>,
    mut heard: MessageWriter<Heard>,
) {
    let (bike, velocity) = *bike;
    let was_wet = std::mem::replace(&mut *wet, puddles.iter().any(|puddle| puddle.contains(&bike)));
    let speed = velocity.length();
    if *wet && !was_wet && speed > SPLASHES_FROM {
        heard.write(Heard::here(Sound::Splash).with_strength(speed / TOP_SPEED));
    }
}

fn breaks(mut broke: MessageReader<PartBroke>, mut heard: MessageWriter<Heard>) {
    for PartBroke(part) in broke.read() {
        let sound = match part {
            Part::Headlamp | Part::TailLamp => Sound::BreakLamp,
            Part::Mirror => Sound::BreakMirror,
            Part::Mudguard | Part::Engine | Part::Chain | Part::Brakes | Part::Shocks => {
                Sound::BreakMudguard
            }
            Part::Seat => Sound::BreakSeat,
            // The hit that bends a wheel says it all.
            Part::Wheel => continue,
        };
        heard.write(Heard::here(sound));
    }
}

/// Once each time the player brakes hard.
fn skid(
    controls: Res<Controls>,
    bike: Single<(&Transform, &LinearVelocity), With<Bike>>,
    mut braked: Local<bool>,
    mut heard: MessageWriter<Heard>,
) {
    let brakes = controls.throttle < -0.5;
    let first = brakes && !std::mem::replace(&mut *braked, brakes);
    let speed = bike.1.dot(bike::heading(bike.0));
    if first && speed > SKIDS_FROM {
        heard.write(Heard::here(Sound::Skid).with_strength(speed / TOP_SPEED));
    }
}

/// How this client complains.
fn voice(who: Option<&Passenger>) -> Sound {
    match who {
        Some(Passenger::MarketTrader | Passenger::Businesswoman) => Sound::ShoutWoman,
        _ => Sound::ShoutMan,
    }
}

fn voices(
    time: Res<Time>,
    clients: Query<(Entity, &Client, Option<&Passenger>)>,
    mut touched: MessageReader<Touched>,
    mut scared: MessageReader<Scared>,
    mut calm: Local<Vec<Entity>>,
    mut breath: Local<f32>,
    mut heard: MessageWriter<Heard>,
) {
    let is_calm = |client: &Client| client.mood() == Mood::Calm;
    let now = clients.iter().filter(|it| is_calm(it.1)).map(|it| it.0).collect();
    let before = std::mem::replace(&mut *calm, now);
    // All are read, or an old one would be heard later.
    let scares = scared.read().count() > 0;
    let bumps = touched.read().filter(|touch| touch.player).count() > 0;
    let client = clients
        .iter()
        .find(|(entity, client, _)| !is_calm(client) && before.contains(entity))
        .map(|(_, _, who)| voice(who));
    *breath -= time.delta_secs();
    let shout = if scares { Some(Sound::ShoutFright) } else { client };
    let shout = shout.or(bumps.then_some(Sound::ShoutMan));
    if let Some(shout) = shout.filter(|_| *breath <= 0.0) {
        *breath = BREATH;
        heard.write(Heard::here(shout));
    }
}

/// Someone who waits calls a driver whose seat is free, once each time the driver comes by.
fn calls(
    bike: Single<&Transform, With<Bike>>,
    seated: Query<(), With<Client>>,
    waiting: Query<(Entity, &Waving, &Transform), Without<Bike>>,
    mut called: Local<Option<Entity>>,
    mut heard: MessageWriter<Heard>,
) {
    let near = |place: &Transform| place.translation.distance(bike.translation) < CALLS_FROM;
    let caller = waiting.iter().find(|(_, waving, place)| waving.waits() && near(place));
    let Some((who, _, place)) = caller else {
        *called = None;
        return;
    };
    if has_a_free_seat(seated.iter().count()) && called.replace(who) != Some(who) {
        heard.write(Heard::from(Sound::ShoutHey, place.translation));
    }
}

/// A client who jumps off with the fare is a thief, and so is a bandit who takes the cash. So is someone who works on the parked bike, and
/// the driver hears that from anywhere: it is the warning.
fn thief(
    runners: Query<(), Added<Runner>>,
    mut news: MessageReader<News>,
    mut robbed: MessageReader<Robbed>,
    mut heard: MessageWriter<Heard>,
) {
    let is_warned =
        news.read().filter(|it| matches!(it.what, What::Noise | What::RodeOff)).count() > 0;
    let is_robbed = robbed.read().count() > 0;
    if is_warned || is_robbed || !runners.is_empty() {
        heard.write(Heard::here(Sound::WarningTheft));
    }
}

/// Whether this place is on a street without lamps, or off the streets.
fn is_dark(map: &Map, x: f32, z: f32) -> bool {
    !map.streets
        .iter()
        .any(|street| street.has_lamps() && street.area(2.0 * HALF_WIDTH).contains(x, z))
}

/// At night the dogs bark somewhere near, and one growls at a driver who stays in the dark.
fn dogs(
    time: Res<Time>,
    (day, town): (Res<Day>, Res<Town>),
    bike: Single<(&Transform, &LinearVelocity), With<Bike>>,
    (seeds, mut dice): (Res<Seeds>, Local<Dice>),
    (mut next, mut still): (Local<f32>, Local<f32>),
    mut heard: MessageWriter<Heard>,
) {
    if day.hour() < DOGS_WAKE {
        *next = BARKS_EVERY.0;
        return;
    }
    let (place, velocity) = *bike;
    let seconds = time.delta_secs();
    let dice = dice.of(seeds.of(Behaviour::Barks));
    *next -= seconds;
    if *next <= 0.0 {
        *next = BARKS_EVERY.0 + (BARKS_EVERY.1 - BARKS_EVERY.0) * dice.f32();
        let away = Vec2::from_angle(dice.f32() * std::f32::consts::TAU) * (8.0 + 10.0 * dice.f32());
        let dog = place.translation + Vec3::new(away.x, 0.0, away.y);
        heard.write(Heard::from(Sound::DogBark, dog));
    }
    let Vec3 { x, z, .. } = place.translation;
    let before = *still;
    let waits = velocity.length() < STOPPED && is_dark(&town.0, x, z);
    *still = if waits { before + seconds } else { 0.0 };
    if before < TOO_LONG && *still >= TOO_LONG {
        heard.write(Heard::here(Sound::DogGrowl).with_strength(0.7));
    }
}

/// A dog barks as it starts to chase someone, and growls as it bites.
fn angry_dogs(
    places: Query<&Transform>,
    mut chased: MessageReader<Chased>,
    mut bitten: MessageReader<Bitten>,
    mut heard: MessageWriter<Heard>,
) {
    let chases = chased.read().filter(|chased| chased.by == Beast::Dog);
    for place in chases.filter_map(|chased| places.get(chased.who).ok()) {
        heard.write(Heard::from(Sound::DogBark, place.translation));
    }
    for bite in bitten.read().filter(|bite| bite.by == Beast::Dog) {
        heard.write(Heard::from(Sound::DogGrowl, bite.at));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dog_barks_when_it_chases_and_a_goat_does_not() {
        let mut app = App::new();
        app.add_message::<Chased>()
            .add_message::<Bitten>()
            .add_message::<Heard>()
            .add_systems(Update, angry_dogs);
        let who = app.world_mut().spawn(Transform::from_xyz(3.0, 0.0, 0.0)).id();
        app.world_mut().write_message(Chased { by: Beast::Goat, who });
        app.world_mut().write_message(Chased { by: Beast::Dog, who });
        app.update();
        let heard: Vec<_> = app.world_mut().resource_mut::<Messages<Heard>>().drain().collect();
        assert_eq!(heard, [Heard::from(Sound::DogBark, Vec3::X * 3.0)]);
    }

    #[test]
    fn the_road_and_a_wall_sound_different() {
        let sound = |jolt| hit(jolt).map(|heard| heard.sound);
        assert_eq!(sound(Vec3::Y * 0.3), None);
        assert_eq!(sound(Vec3::Y * 3.0), Some(Sound::HitLight));
        assert_eq!(sound(Vec3::Z * 5.0), Some(Sound::HitHard));
        assert!(hit(Vec3::Z * 9.0).unwrap().strength > hit(Vec3::Z * 3.0).unwrap().strength);
    }

    #[test]
    fn women_and_men_complain_with_their_own_voice() {
        assert_eq!(voice(Some(&Passenger::MarketTrader)), Sound::ShoutWoman);
        assert_eq!(voice(Some(&Passenger::Grandfather)), Sound::ShoutMan);
    }
}
