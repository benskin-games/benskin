//! What happens during the ride, as sounds: hits, breaking parts, skids, puddles, voices and dogs.

use avian3d::prelude::{CollidingEntities, LinearVelocity};
use benskin_sim::{
    chase::Beast,
    comfort::Mood,
    map::{HALF_WIDTH, Map},
    noise::{self, BARK, Blow, CALL, Crash, Source},
    pair::has_a_free_seat,
    parts::Part,
    riding::TOP_SPEED,
};
use bevy::prelude::*;

use super::{Heard, Sound};
use crate::{
    bike::{self, Bike},
    chase::{Befriended, Bitten},
    client::{Client, Passenger},
    crossing::Scared,
    ground::Town,
    hazard::Puddle,
    kick::KickLanded,
    noise::{Clash, Noise},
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
/// The loudest crash and the loudest skid that the player can make play at full strength, in
/// decibels.
const LOUDEST_CRASH: f32 = 122.0;
const LOUDEST_SKID: f32 = 97.0;
/// One hit shakes the bike several times. The player hears it once, in seconds.
const ONE_HIT: f32 = 0.35;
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
/// And until 6:00, on a clock that goes on after midnight.
const DOGS_SLEEP: f32 = 30.0;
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
            .add_message::<Noise>()
            .add_message::<Clash>()
            .add_message::<Bitten>()
            .add_message::<KickLanded>()
            .add_message::<Befriended>()
            .add_message::<Robbed>()
            .add_message::<News>()
            .add_systems(FixedUpdate, (hits, splash).after(bike::drive))
            .add_systems(
                Update,
                (
                    breaks,
                    voices,
                    calls,
                    thief,
                    dogs,
                    (noises, clashes).after(dogs),
                    growl,
                    greet,
                    kicks,
                )
                    .before(super::play),
            );
    }
}

/// What a jolt up or down sounds like. That is the road: a [`Clash`] tells about all other hits.
fn hit(jolt: f32) -> Option<Heard> {
    let strong = jolt.abs();
    let is_heard = strong >= SOFT;
    is_heard.then(|| Heard::here(Sound::HitLight).with_strength((strong / LOUDEST).max(0.25)))
}

fn hits(
    time: Res<Time>,
    velocity: Single<&LinearVelocity, With<Bike>>,
    mut before: Local<Option<f32>>,
    mut spared: Local<f32>,
    mut heard: MessageWriter<Heard>,
) {
    let jolt = velocity.y - before.replace(velocity.y).unwrap_or(velocity.y);
    *spared -= time.delta_secs();
    if *spared <= 0.0
        && let Some(hit) = hit(jolt)
    {
        *spared = ONE_HIT;
        heard.write(hit);
    }
}

fn splash(
    bike: Single<(Entity, &Transform, &LinearVelocity), With<Bike>>,
    puddles: Query<&CollidingEntities, With<Puddle>>,
    mut wet: Local<bool>,
    mut heard: MessageWriter<Heard>,
    mut noises: MessageWriter<Noise>,
) {
    let (bike, place, velocity) = *bike;
    let was_wet = std::mem::replace(&mut *wet, puddles.iter().any(|puddle| puddle.contains(&bike)));
    let speed = velocity.length();
    if *wet && !was_wet && speed > SPLASHES_FROM {
        heard.write(Heard::here(Sound::Splash).with_strength(speed / TOP_SPEED));
        let loudness = noise::splash(speed);
        noises.write(Noise { source: Source::Splash, at: place.translation, loudness });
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

/// The tyres and the dogs.
fn noises(mut noises: MessageReader<Noise>, mut heard: MessageWriter<Heard>) {
    heard.write_batch(noises.read().filter_map(|noise| {
        match noise.source {
            Source::Skid => Some(
                Heard::from(Sound::Skid, noise.at)
                    .with_strength(strength(noise.loudness, LOUDEST_SKID)),
            ),
            Source::Bark => Some(Heard::from(Sound::DogBark, noise.at)),
            // The horn, the voices, the engine and the puddles play their own files.
            Source::Horn
            | Source::Crash
            | Source::Shout
            | Source::Robbery
            | Source::Call
            | Source::Engine
            | Source::Breaks
            | Source::Splash => None,
        }
    }));
}

/// How strong a noise plays when the loudest of its kind plays at 1: half as strong for each 12
/// decibels under it. A real street has a wider range than a small loudspeaker.
fn strength(loudness: f32, loudest: f32) -> f32 {
    2.0_f32.powf((loudness - loudest) / 12.0)
}

/// A crash sounds like what hit what, and how fast.
fn clashes(mut clashes: MessageReader<Clash>, mut heard: MessageWriter<Heard>) {
    for clash in clashes.read() {
        for (sound, share, pitch) in sounds_of(&clash.crash()) {
            let strong = strength(clash.crash().loudness(), LOUDEST_CRASH) * share;
            heard.write(
                Heard::from(*sound, clash.at)
                    .with_strength(strong)
                    .with_pitch(clash.crash().pitch() * pitch),
            );
        }
    }
}

/// A shoe on fur: soft and deep.
fn kicks(mut landed: MessageReader<KickLanded>, mut heard: MessageWriter<Heard>) {
    heard.write_batch(
        landed
            .read()
            .map(|kick| Heard::from(Sound::HitLight, kick.at).with_strength(0.45).with_pitch(0.7)),
    );
}

/// The files that play together for a crash: how strong and how high each one is.
fn sounds_of(crash: &Crash) -> &'static [(Sound, f32, f32)] {
    match crash.blow() {
        Blow::Scrape => &[(Sound::HitLight, 1.0, 1.3)],
        Blow::Knock => &[(Sound::HitLight, 1.0, 0.9)],
        Blow::Crunch => &[(Sound::HitHard, 1.0, 1.0)],
        Blow::Smash => &[
            (Sound::HitHard, 1.0, 0.85),
            (Sound::BreakMudguard, 0.8, 0.8),
            (Sound::BreakLamp, 0.6, 0.9),
        ],
    }
}

/// How this client complains.
fn voice(who: Option<&Passenger>) -> Sound {
    match who {
        Some(Passenger::MarketTrader | Passenger::Businesswoman | Passenger::ExpectantMother) => {
            Sound::ShoutWoman
        }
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
    mut noises: MessageWriter<Noise>,
) {
    let near = |place: &Transform| place.translation.distance(bike.translation) < CALLS_FROM;
    let caller = waiting.iter().find(|(_, waving, place)| waving.waits() && near(place));
    let Some((who, _, place)) = caller else {
        *called = None;
        return;
    };
    if has_a_free_seat(seated.iter().count()) && called.replace(who) != Some(who) {
        heard.write(Heard::from(Sound::ShoutHey, place.translation));
        noises.write(Noise { source: Source::Call, at: place.translation, loudness: CALL });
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
    (mut heard, mut noises): (MessageWriter<Heard>, MessageWriter<Noise>),
) {
    if !(DOGS_WAKE..DOGS_SLEEP).contains(&day.hour()) {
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
        // Whoever is near hears it too, and it plays from there.
        noises.write(Noise { source: Source::Bark, at: dog, loudness: BARK });
    }
    let Vec3 { x, z, .. } = place.translation;
    let before = *still;
    let waits = velocity.length() < STOPPED && is_dark(&town.0, x, z);
    *still = if waits { before + seconds } else { 0.0 };
    if before < TOO_LONG && *still >= TOO_LONG {
        heard.write(Heard::here(Sound::DogGrowl).with_strength(0.7));
    }
}

/// A dog growls as it bites.
fn growl(mut bitten: MessageReader<Bitten>, mut heard: MessageWriter<Heard>) {
    for bite in bitten.read().filter(|bite| bite.by == Beast::Dog) {
        heard.write(Heard::from(Sound::DogGrowl, bite.at));
    }
}

/// A dog greets its new friend with a small bark, which frightens nobody.
fn greet(mut befriended: MessageReader<Befriended>, mut heard: MessageWriter<Heard>) {
    for friend in befriended.read().filter(|friend| friend.by == Beast::Dog) {
        heard.write(Heard::from(Sound::DogBark, friend.at).with_strength(0.4));
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::crash::Obstacle;

    use super::*;

    #[test]
    fn a_faster_crash_plays_other_files_and_louder() {
        let crash = |closing| Crash { things: [Obstacle::Bike, Obstacle::Vehicle], closing };
        let [slow, fast] = [crash(1.0), crash(16.0)];
        assert_ne!(sounds_of(&slow)[0].0, sounds_of(&fast)[0].0);
        assert!(sounds_of(&fast).len() > sounds_of(&slow).len());
        let loud = [slow, fast].map(|crash| strength(crash.loudness(), LOUDEST_CRASH));
        assert!(loud[0] > 0.05 && loud[1] > 3.0 * loud[0], "{loud:?}");
    }

    #[test]
    fn a_soft_road_is_silent() {
        assert_eq!(hit(0.3), None);
        assert!(hit(5.0).unwrap().strength > hit(-1.0).unwrap().strength);
    }

    #[test]
    fn women_and_men_complain_with_their_own_voice() {
        assert_eq!(voice(Some(&Passenger::MarketTrader)), Sound::ShoutWoman);
        assert_eq!(voice(Some(&Passenger::Grandfather)), Sound::ShoutMan);
    }
}
