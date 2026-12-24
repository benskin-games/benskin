//! Rides: a client gets on, holds the fare up when they are there, then pays at the next stop.

use avian3d::prelude::LinearVelocity;
use benskin_sim::passenger::{Stage, Trip, plans_to_flee};
use bevy::prelude::*;
use fastrand::Rng;

use crate::{
    bike::{self, Bike},
    bike_motion::OnStand,
    client::{self, Client, Passenger},
    purse::Purse,
    riders::Waving,
    runaway::{self, Flees, Prices, Runner},
};

/// The same seed always gives the same clients.
const SEED: u64 = 28;
/// A client gets on from this far, in metres.
const NEXT_TO: f32 = 4.0;
/// A bike slower than this has stopped, in metres per second.
const STOPPED: f32 = 0.5;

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
        app.add_systems(
            FixedUpdate,
            (arrive, get_on).chain().after(client::get_off).before(runaway::jump_off),
        );
    }
}

fn arrive(
    mut commands: Commands,
    time: Res<Time>,
    prices: Res<Prices>,
    bike: Single<(&Transform, &LinearVelocity), With<Bike>>,
    mut clients: Query<(Entity, &Client, &mut Travels)>,
    mut purse: ResMut<Purse>,
) {
    let speed = bike.1.dot(bike::heading(bike.0));
    for (entity, client, mut travels) in &mut clients {
        let stage = travels.trip.ride(speed, time.delta_secs());
        travels.arrived = stage != Stage::OnTheWay;
        if stage == Stage::Pays {
            let paid = client.mood().payment(&prices.0.income);
            purse.update(|wallet| {
                wallet.cash += paid;
                wallet.pay(prices.0.costs.fuel_per_ride);
            });
            commands.entity(entity).despawn();
            info!("the client pays {paid} FCFA");
        }
    }
}

type WhoWaves =
    (&'static mut Waving, &'static Passenger, &'static Transform, &'static mut Visibility);

type Ridden = (With<Bike>, Without<OnStand>);

/// Someone who waves gets on when the bike stops next to them. There is one seat, and nobody gets
/// on during a chase, or without the driver.
fn get_on(
    mut commands: Commands,
    bike: Single<(Entity, &Transform, &LinearVelocity), Ridden>,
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
    let roll = Rng::with_seed(SEED ^ rides.wrapping_mul(0x9E37_79B9_7F4A_7C15)).f32();
    let mut client = commands.spawn((client::seated(who), ChildOf(bike)));
    if plans_to_flee(roll) {
        client.insert(Flees::default());
    } else {
        client.insert(Travels::default());
    }
}
