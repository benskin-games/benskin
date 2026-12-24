//! Rides: a client gets on, holds the fare up when they are there, then pays at the next stop.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    destination::Destinations,
    passenger::{Stage, Trip, plans_to_flee},
};
use bevy::prelude::*;
use fastrand::Rng;

use crate::{
    bike::{self, Bike},
    client::{self, Client, Passenger},
    ground::Town,
    purse::Purse,
    riders::Waving,
    runaway::{self, Flees, Prices, Runner},
    way_home::GotOff,
};

/// The same seed always gives the same clients.
const SEED: u64 = 28;
/// A client gets on from this far, in metres.
const NEXT_TO: f32 = 4.0;
/// A bike slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.5;

/// Every place where a client can go.
#[derive(Resource)]
struct Places(Destinations);

/// Where a client on the bike goes, as `x` and `z`. Someone who plans to flee has one too, so it
/// gives nobody away.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct GoesTo(pub Vec2);

impl GoesTo {
    /// How far it is from the bike, in metres.
    pub(crate) fn away(self, bike: &Transform) -> f32 {
        self.0.distance(bike.translation.xz())
    }
}

/// An honest client on their way.
#[derive(Component, Debug, Default)]
pub struct Travels {
    trip: Trip,
    arrived: bool,
}

impl Travels {
    /// Whether the client is there and waits for a stop.
    #[must_use]
    pub fn has_arrived(&self) -> bool {
        self.arrived
    }
}

/// Lets clients get on, ride and pay.
pub struct RidesPlugin;

impl Plugin for RidesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, find_the_places)
            .add_systems(PostStartup, send_the_first_client.after(client::seat_first_client))
            .add_systems(
                FixedUpdate,
                (arrive, get_on).chain().after(client::get_off).before(runaway::jump_off),
            );
    }
}

fn find_the_places(mut commands: Commands, town: Res<Town>) {
    commands.insert_resource(Places(Destinations::of(&town.0)));
}

/// The first client sits there from the start, and goes straight on.
fn send_the_first_client(
    mut commands: Commands,
    places: Res<Places>,
    bike: Single<&Transform, With<Bike>>,
    clients: Query<Entity, With<Client>>,
) {
    let Some(to) = places.0.straight_on((bike.translation.x, bike.translation.z)) else { return };
    for client in &clients {
        commands.entity(client).insert(GoesTo(to.into()));
    }
}

pub(crate) fn arrive(
    mut commands: Commands,
    prices: Res<Prices>,
    bike: Single<(&Transform, &LinearVelocity), With<Bike>>,
    mut clients: Query<(Entity, &Client, &GoesTo, &mut Travels, Option<&Passenger>)>,
    mut purse: ResMut<Purse>,
    mut got_off: MessageWriter<GotOff>,
) {
    let speed = bike.1.dot(bike::heading(bike.0));
    for (entity, client, goes_to, mut travels, who) in &mut clients {
        let stage = travels.trip.ride(goes_to.away(bike.0), speed);
        travels.arrived = stage != Stage::OnTheWay;
        if stage == Stage::Pays {
            let paid = client.mood().payment(&prices.0.income);
            purse.update(|wallet| {
                wallet.cash += paid;
                wallet.pay(prices.0.costs.fuel_per_ride);
            });
            commands.entity(entity).despawn();
            got_off.write(GotOff { client: entity, who: who.copied(), to: Some(goes_to.0) });
            info!("the client pays {paid} FCFA");
        }
    }
}

type WhoWaves =
    (&'static mut Waving, &'static Passenger, &'static Transform, &'static mut Visibility);

/// Someone who waves gets on when the bike stops next to them. There is one seat, and nobody gets
/// on during a chase.
fn get_on(
    mut commands: Commands,
    places: Res<Places>,
    bike: Single<(Entity, &Transform, &LinearVelocity), With<Bike>>,
    seated: Query<(), With<Client>>,
    runners: Query<&Runner>,
    mut waving: Query<WhoWaves, Without<Bike>>,
    mut rides: Local<u64>,
) {
    let (bike, place, velocity) = *bike;
    let chasing = runners.iter().any(|runner| runner.end().is_none());
    if velocity.length() > STOPPED || !seated.is_empty() || chasing {
        return;
    }
    let near = |client: &Transform| client.translation.distance(place.translation) < NEXT_TO;
    let next = waving.iter_mut().find(|(waving, _, client, _)| waving.waits() && near(client));
    let Some((mut waving, &who, _, mut visibility)) = next else { return };
    waving.leaves(&mut visibility);
    *rides += 1;
    let mut rng = Rng::with_seed(SEED ^ rides.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let roll = rng.f32();
    let mut client = commands.spawn((client::seated(who), ChildOf(bike)));
    let from = (place.translation.x, place.translation.z);
    if let Some(to) = places.0.choose(from, rng.f32()) {
        client.insert(GoesTo(to.into()));
    }
    if plans_to_flee(roll) {
        client.insert(Flees::default());
    } else {
        client.insert(Travels::default());
    }
}
