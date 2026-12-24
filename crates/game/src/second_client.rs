//! A second client on the bike. Their rule is in `benskin_sim::pair`.
//!
//! No button asks for a choice: the player stands still next to someone who waves, or rides on.
//! The map shows where they want to go before the player gets there.

use benskin_sim::pair::has_a_free_seat;
use bevy::prelude::*;
use fastrand::Rng;

use crate::{
    bike::Bike,
    client::{self, Client},
    riders::Waving,
    rides::{self, Places},
    runaway,
};

/// The same seed always sends the same people to the same places.
const SEED: u64 = 198;
/// Someone who waves shows where they go once the bike is this near, in metres.
const ASKS_FROM: f32 = 45.0;
/// They stop asking once it is this far, in metres.
const GIVES_UP: f32 = 60.0;
/// How far each of two clients moves from the seat of a single one, in metres. The other riders
/// carry theirs as close together.
const APART: f32 = 0.14;

/// Where a client sits on the bike.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct Seat {
    /// How many clients were on board when they got on.
    turn: usize,
    /// How far behind the seat of a single client they sit, in metres.
    behind: f32,
}

impl Seat {
    /// The seat behind the clients who are already on board.
    pub(crate) fn after(clients: usize) -> Self {
        Self { turn: clients, behind: 0.0 }
    }

    /// The number of this client, from 0 for the one who was there first.
    pub(crate) fn turn(self) -> usize {
        self.turn
    }

    /// How far behind the seat of a single client this one is, in metres.
    pub(crate) fn behind(self) -> f32 {
        self.behind
    }

    /// The middle of the client, from the middle of the bike.
    pub(crate) fn middle(self) -> Vec3 {
        client::seat() + Vec3::Z * self.behind
    }
}

/// Someone who waves wants to go there, as `x` and `z`.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Asks(pub Vec2);

/// Lets two clients share the bike.
pub struct SecondClientPlugin;

impl Plugin for SecondClientPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (share_the_seat, ask).chain().after(rides::get_on).after(runaway::jump_off),
        );
    }
}

/// Two clients squeeze onto the seat. One who stays alone has it all again.
fn share_the_seat(mut clients: Query<(&mut Seat, &mut Transform), With<Client>>) {
    let count = clients.iter().count();
    let first = clients.iter().map(|(seat, _)| seat.turn).min().unwrap_or_default();
    for (mut seat, mut place) in &mut clients {
        let turn = seat.turn - first;
        let behind = match (count, turn) {
            (..=1, _) => 0.0,
            (_, 0) => -APART,
            _ => APART,
        };
        let next = Seat { turn, behind };
        if seat.set_if_neq(next) {
            place.translation = next.middle();
        }
    }
}

type WhoAsks = (Entity, &'static Waving, &'static Transform, Option<&'static Asks>);

/// While a client is on board and a seat is free, whoever waves shows where they want to go.
fn ask(
    mut commands: Commands,
    places: Res<Places>,
    bike: Single<&Transform, With<Bike>>,
    seated: Query<(), With<Client>>,
    waving: Query<WhoAsks, Without<Bike>>,
    mut asked: Local<u64>,
) {
    let clients = seated.iter().count();
    let listens = clients > 0 && has_a_free_seat(clients);
    for (entity, waving, place, asks) in &waving {
        let away = place.translation.distance(bike.translation);
        if asks.is_some() && (!listens || !waving.waits() || away > GIVES_UP) {
            commands.entity(entity).remove::<Asks>();
        } else if asks.is_none() && listens && waving.waits() && away < ASKS_FROM {
            *asked += 1;
            let roll = Rng::with_seed(SEED ^ asked.wrapping_mul(0x9E37_79B9_7F4A_7C15)).f32();
            let from = (place.translation.x, place.translation.z);
            if let Some(to) = places.0.choose(from, roll) {
                commands.entity(entity).insert(Asks(to.into()));
            }
        }
    }
}
