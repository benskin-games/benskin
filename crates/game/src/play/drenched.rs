//! The rain falls on people who have no umbrella. The driver and his clients get wet, and whoever waits
//! thinks twice before they get on. Their rule is in `benskin_sim::drench`.
//!
//! No button asks for a choice. The player waits until someone has made up their mind, rides on, waits
//! for the end of the rain, or buys an umbrella.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    drench::{Answer, Drench, answer},
    weather::Weather,
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Fitted},
    bike_motion::OnStand,
    client::Client,
    deep_water::Sinks,
    on_foot::OnFoot,
    riders::Waving,
    rides::{NEXT_TO, STOPPED, get_on},
    second_client,
    seeds::{Behaviour, Seeds, dice_at},
    strangers,
    way_home::WalksHome,
    weather::{Day, DaysBefore},
};

/// Someone shows that they mind the rain once the bike is this near, in metres.
const TELLS_FROM: f32 = 30.0;
/// How much rain falls, as a share of the heaviest: every rain is a heavy one.
const HEAVY: f32 = 1.0;

/// How wet someone is. On the bike of the player, it is the driver.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Deref)]
pub struct Drenched(pub Drench);

/// Someone who waits minds the rain, and the bike near them has no umbrella.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct MindsTheRain {
    answer: Answer,
    /// How long the bike has stood next to them, in seconds.
    stood: f32,
}

impl MindsTheRain {
    /// Whether they stay where they are.
    #[must_use]
    pub fn refuses(&self) -> bool {
        self.answer == Answer::Refuses
    }

    /// How long the bike has stood next to them, in seconds.
    pub(crate) fn stood(&self) -> f32 {
        self.stood
    }

    /// Whether they get on now.
    pub(crate) fn lets_on(&self) -> bool {
        match self.answer {
            Answer::GetsOn => true,
            Answer::Hesitates(seconds) => self.stood >= seconds,
            Answer::Refuses => false,
        }
    }
}

/// When it holds a roll between 0 and 1, everyone minds the rain as much as that: for tests and
/// pictures.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct MindsAsMuch(pub Option<f32>);

/// Wets people, and lets them think about it.
pub struct DrenchedPlugin;

impl Plugin for DrenchedPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Seeds>().init_resource::<MindsAsMuch>().add_systems(
            FixedUpdate,
            (
                think.before(strangers::meet).before(second_client::ask).before(get_on),
                (wet_who_came, wet).chain().before(bike::drive),
            ),
        );
    }
}

type WhoWaits = (Entity, &'static Waving, &'static Transform, Option<&'static mut MindsTheRain>);

/// Whoever waits near a bike without an umbrella makes up their mind. The same person never changes it
/// while it rains.
pub(crate) fn think(
    mut commands: Commands,
    (time, day): (Res<Time>, Res<Day>),
    (seeds, all): (Res<Seeds>, Res<MindsAsMuch>),
    bike: Single<(&Transform, &LinearVelocity, &Fitted, Has<OnStand>), With<Bike>>,
    mut waiting: Query<WhoWaits, Without<Bike>>,
) {
    let (place, velocity, fitted, is_parked) = *bike;
    let weather = day.weather();
    let sheltered = fitted.0.shelters_from(weather);
    let rains = weather == Weather::Rain && !sheltered;
    let stands = velocity.length() < STOPPED && !is_parked;
    for (who, waving, at, minds) in &mut waiting {
        let away = at.translation.distance(place.translation);
        if !rains || !waving.waits() || away > TELLS_FROM {
            if minds.is_some() {
                commands.entity(who).remove::<MindsTheRain>();
            }
            continue;
        }
        if let Some(mut minds) = minds {
            minds.stood =
                if stands && away < NEXT_TO { minds.stood + time.delta_secs() } else { 0.0 };
            continue;
        }
        let seed = seeds.of(Behaviour::MindsTheRain);
        let roll = all.0.unwrap_or_else(|| dice_at(seed, waving.number_of_turn()).f32());
        let answer = answer(weather, HEAVY, sheltered, roll);
        commands.entity(who).insert(MindsTheRain { answer, stood: 0.0 });
    }
}

type NotYet = (Without<Drenched>, Or<(With<Bike>, With<Client>, With<OnFoot>)>);

/// The driver keeps his wet clothes when he gets off, and so does a client who walks home.
fn wet_who_came(
    mut commands: Commands,
    new: Query<(Entity, Has<OnFoot>), NotYet>,
    walkers: Query<(Entity, &WalksHome), Without<Drenched>>,
    known: Query<&Drenched>,
    bike: Query<&Drenched, With<Bike>>,
) {
    for (who, is_the_driver) in &new {
        let driver = bike.iter().next().filter(|_| is_the_driver);
        commands.entity(who).insert(driver.copied().unwrap_or_default());
    }
    for (walker, home) in &walkers {
        let before = known.get(home.client()).copied().unwrap_or_default();
        commands.entity(walker).insert(before);
    }
}

type WhoGetsWet =
    (&'static mut Drenched, Has<OnFoot>, Has<WalksHome>, Has<Bike>, Has<Sinks>, Has<Client>);

/// The umbrella is on the bike, so it only helps those who sit there. While the driver walks, the bike
/// keeps his clothes for the moment when he gets on again. Deep water soaks whoever falls into it, and
/// with the bike everyone on it. In the morning everyone is dry.
fn wet(
    (time, day, days): (Res<Time>, Res<Day>, Res<DaysBefore>),
    bike: Single<(&Fitted, Has<Sinks>), With<Bike>>,
    mut people: Query<WhoGetsWet>,
) {
    let weather = day.weather();
    let (fitted, bike_sinks) = *bike;
    let shelters = fitted.0.shelters_from(weather);
    let is_morning = days.is_changed() && !days.is_added();
    let mut on_foot = None;
    for (mut drenched, is_the_driver, walks_home, _, sinks, rides) in &mut people {
        let sheltered = shelters && !is_the_driver && !walks_home;
        let before = if is_morning { Drench::default() } else { drenched.0 };
        let mut next = before.after(weather, HEAVY, sheltered, time.delta_secs());
        if sinks || (rides && bike_sinks) {
            next = next.plunged();
        }
        drenched.set_if_neq(Drenched(next));
        if is_the_driver {
            on_foot = Some(next);
        }
    }
    let Some(driver) = on_foot else { return };
    for (mut drenched, _, _, is_the_bike, ..) in &mut people {
        if is_the_bike {
            drenched.set_if_neq(Drenched(driver));
        }
    }
}
