//! Every noise of the street, and the ears of everyone who hears it. The rule is in
//! `benskin_sim::noise`.
//!
//! Whatever makes a noise writes a [`Noise`], or a [`Clash`] when two things hit each other. Whoever
//! has [`Hears`] then has an alert. What they do about it is in the module that moves them.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    chase::Beast,
    crash::Obstacle,
    noise::{Alert, BARK, Crash, Ears, Hearer, Reaction, SHOUT, Source, background, skid},
    weather::Weather,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Controls, Driven},
    cars::Car,
    chase::{Chased, Chaser},
    crossing::{self, Crosser, Scared},
    hazard::Goat,
    headlamp::is_dark,
    parts::{Smashed, Touches},
    riders::{OtherRider, Touched, Waving},
    runaway::Runner,
    strangers::Robbed,
    watering::Drinker,
    way_home::WalksHome,
    weather::Day,
};

/// A slower bike stops without a skid, in metres per second.
const SKIDS_FROM: f32 = 6.0;
/// One hit shakes the bike several times. It makes one noise, in seconds.
const ONE_HIT: f32 = 0.35;

/// Something makes a noise.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Noise {
    /// What it is.
    pub source: Source,
    /// Where it is.
    pub at: Vec3,
    /// How loud it is one metre away, in decibels.
    pub loudness: f32,
}

/// Two things hit each other. How loud that is follows from what they are and how fast they came.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Clash {
    /// Where.
    pub at: Vec3,
    /// What hits.
    pub one: Obstacle,
    /// What it hits.
    pub other: Obstacle,
    /// How fast they came together, in metres per second.
    pub closing: f32,
}

impl Clash {
    /// A bike hits planks or goods here.
    pub(crate) fn into_wood(at: Vec3, closing: f32) -> Self {
        Self { at, one: Obstacle::Bike, other: Obstacle::Wood, closing }
    }

    /// What it sounds like.
    #[must_use]
    pub fn crash(&self) -> Crash {
        Crash { things: [self.one, self.other], closing: self.closing }
    }
}

impl From<&Clash> for Noise {
    fn from(clash: &Clash) -> Self {
        Self { source: Source::Crash, at: clash.at, loudness: clash.crash().loudness() }
    }
}

/// Someone who hears.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Hears(pub Ears);

impl Hears {
    /// The ears of this one. Another `number` reacts at another moment.
    #[must_use]
    pub fn new(hearer: impl Into<Hearer>, number: u64) -> Self {
        Self(Ears::new(hearer.into(), number))
    }
}

/// Lets everyone in the street hear what happens.
pub struct NoisePlugin;

impl Plugin for NoisePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Noise>()
            .add_message::<Clash>()
            .add_message::<Chased>()
            .add_message::<Robbed>()
            .add_message::<Scared>()
            .add_message::<Touched>()
            .add_systems(
                FixedUpdate,
                (
                    (give_ears, hit, touch, brake, shout),
                    listen,
                    // Whoever reacts moves after this.
                    bark,
                )
                    .chain()
                    // `drive` forgets how fast the bike came at an obstacle.
                    .before(bike::drive)
                    .before(crossing::cross),
            );
    }
}

type New = (
    Entity,
    Option<&'static Crosser>,
    Option<&'static Chaser>,
    Option<&'static Drinker>,
    Has<Goat>,
    (Has<OtherRider>, Has<Car>),
);
type JustCame = Or<(
    Added<Crosser>,
    Added<Chaser>,
    Added<Drinker>,
    Added<Goat>,
    Added<Waving>,
    Added<WalksHome>,
    Added<OtherRider>,
    Added<Car>,
)>;

/// Everyone who just came into the street has ears, except a ball.
fn give_ears(mut commands: Commands, new: Query<New, JustCame>) {
    for (body, crosser, chaser, drinker, is_goat, (rides, drives)) in &new {
        let hearer = match (crosser, chaser, drinker) {
            (Some(crosser), ..) => Hearer::who_crosses(crosser.who),
            (_, Some(chaser), _) => Some(chaser.beast().into()),
            (.., Some(drinker)) => Some(drinker.guest().into()),
            _ if is_goat => Some(Hearer::Goat),
            _ if rides || drives => Some(Hearer::Driver),
            _ => Some(Hearer::Person),
        };
        if let Some(hearer) = hearer {
            commands.entity(body).try_insert(Hears::new(hearer, body.to_bits()));
        }
    }
}

type Rider = (Entity, &'static Transform, &'static Driven);

/// The player's bike hits something else than a bike. Only the loudest hit of one moment sounds.
fn hit(
    time: Res<Time>,
    bike: Option<Single<Rider, With<Bike>>>,
    touches: Touches,
    mut smashed: MessageReader<Smashed>,
    mut quiet: Local<f32>,
    mut clashes: MessageWriter<Clash>,
) {
    let Some(bike) = bike else { return };
    let (bike, place, came) = *bike;
    *quiet -= time.delta_secs();
    let clash =
        |other, closing| Clash { at: place.translation, one: Obstacle::Bike, other, closing };
    let gone = smashed.read().map(|it| clash(it.obstacle, it.closing));
    let there = touches
        .of(bike, came.0)
        // Two bikes have their own message, and the road is no obstacle.
        .filter(|it| !matches!(it.obstacle, Obstacle::Bike | Obstacle::Road))
        .map(|it| clash(it.obstacle, it.comes));
    let loudest = gone
        .chain(there)
        .map(|clash| (clash, clash.crash().loudness()))
        .filter(|(_, loudness)| *loudness > 0.0)
        .max_by(|one, other| one.1.total_cmp(&other.1));
    if let Some((clash, _)) = loudest {
        if *quiet <= 0.0 {
            clashes.write(clash);
        }
        *quiet = ONE_HIT;
    }
}

/// Any two bikes hit each other.
fn touch(mut touched: MessageReader<Touched>, mut clashes: MessageWriter<Clash>) {
    clashes.write_batch(touched.read().map(|touch| Clash {
        at: touch.at,
        one: Obstacle::Bike,
        other: Obstacle::Bike,
        closing: touch.closing,
    }));
}

/// The tyres slide once each time the player brakes hard.
fn brake(
    controls: Option<Res<Controls>>,
    bike: Option<Single<(&Transform, &LinearVelocity), With<Bike>>>,
    mut braked: Local<bool>,
    mut noises: MessageWriter<Noise>,
) {
    let (Some(controls), Some(bike)) = (controls, bike) else { return };
    let brakes = controls.throttle < -0.5;
    let first = brakes && !std::mem::replace(&mut *braked, brakes);
    let (place, velocity) = *bike;
    let speed = velocity.dot(bike::heading(place));
    if first && speed > SKIDS_FROM {
        noises.write(Noise { source: Source::Skid, at: place.translation, loudness: skid(speed) });
    }
}

/// Someone shouts beside the bike: whoever jumped away from it, and the driver when a client runs
/// away with the fare or a bandit takes the cash.
fn shout(
    bike: Option<Single<&Transform, With<Bike>>>,
    runners: Query<(), Added<Runner>>,
    mut robbed: MessageReader<Robbed>,
    mut scared: MessageReader<Scared>,
    mut noises: MessageWriter<Noise>,
) {
    let shouts = robbed.read().count() + scared.read().count() + runners.iter().count();
    if let Some(bike) = bike.filter(|_| shouts > 0) {
        noises.write(Noise { source: Source::Shout, at: bike.translation, loudness: SHOUT });
    }
}

/// Everyone near enough hears each noise, over the street and the rain.
pub(crate) fn listen(
    time: Res<Time>,
    day: Option<Res<Day>>,
    mut noises: MessageReader<Noise>,
    mut clashes: MessageReader<Clash>,
    mut hearers: Query<(&GlobalTransform, &mut Hears)>,
) {
    let street = day.map_or_else(
        || background(false, false),
        |day| background(is_dark(&day), day.weather() == Weather::Rain),
    );
    let new: Vec<Noise> = noises.read().copied().chain(clashes.read().map(Noise::from)).collect();
    let seconds = time.delta_secs();
    for (place, mut hears) in &mut hearers {
        let here = place.translation().xz();
        for noise in &new {
            let at = noise.at.xz();
            hears.0.hear((noise.source, noise.loudness), at.into(), at.distance(here), street);
        }
        hears.0.step(seconds);
    }
}

/// A dog barks as it starts to chase someone, and when a noise startles it. It does not bark at
/// barks, or the whole town would never sleep.
fn bark(
    time: Res<Time>,
    places: Query<&GlobalTransform>,
    dogs: Query<(&Chaser, &Hears, &GlobalTransform)>,
    mut chased: MessageReader<Chased>,
    mut noises: MessageWriter<Noise>,
) {
    let chases = chased.read().filter(|chased| chased.by == Beast::Dog);
    let chases = chases.filter_map(|chased| places.get(chased.who).ok());
    let startles =
        |alert: &Alert| alert.reaction >= Reaction::Starts && alert.source != Source::Bark;
    let startled = dogs
        .iter()
        .filter(|(dog, ..)| dog.beast() == Beast::Dog)
        .filter(|(_, hears, _)| hears.0.begins(time.delta_secs()).is_some_and(|it| startles(&it)))
        .map(|(.., place)| place);
    noises.write_batch(chases.chain(startled).map(|place| Noise {
        source: Source::Bark,
        at: place.translation(),
        loudness: BARK,
    }));
}

/// What someone starts to do in this step. The strongest reaction of a group counts for all.
pub(crate) fn begins<'a>(
    group: impl IntoIterator<Item = &'a Hears>,
    seconds: f32,
) -> Option<Alert> {
    let alerts = group.into_iter().filter_map(|hears| hears.0.begins(seconds));
    alerts.max_by_key(|alert| alert.reaction)
}

/// How long the drivers go slower for what they heard in this step: a crash or tyres that slide,
/// near enough to startle them.
pub(crate) fn careful_for(hears: Option<&Hears>, seconds: f32) -> Option<f32> {
    begins(hears, seconds)
        .filter(|alert| alert.reaction >= Reaction::Starts)
        .filter(|alert| matches!(alert.source, Source::Crash | Source::Skid))
        .map(|alert| alert.left)
}
