//! A second client on the bike. Their rule is in `benskin_sim::pair`.
//!
//! No button asks for a choice: the player stands still next to someone who waves, or rides on.
//! The map shows where they want to go before the player gets there, and a plate what they pay. An
//! empty bike hears the same, so the player always chooses the client.

use benskin_sim::pair::has_a_free_seat;
use bevy::prelude::*;

use crate::{
    bargain::{Agreed, Bargain, Wish},
    bike::Bike,
    client::{self, Client, Passenger},
    drenched::MindsTheRain,
    moving::{Beyond, Brings, Moves},
    riders::Waving,
    rides, runaway,
    seeds::{Behaviour, Seeds, dice_at},
    strangers::OnBoard,
    weather::Day,
};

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
        app.init_resource::<Seeds>().add_systems(
            FixedUpdate,
            (share_the_seat, ask).chain().after(rides::get_on).after(runaway::jump_off),
        );
    }
}

type WhoSits = (&'static mut Seat, &'static mut Transform, Option<&'static Passenger>);

/// Two clients squeeze onto the seat, and a full bag goes to the back. One who stays alone has the
/// seat again.
fn share_the_seat(mut clients: Query<WhoSits, With<Client>>) {
    let count = clients.iter().count();
    let first = clients.iter().map(|(seat, ..)| seat.turn).min().unwrap_or_default();
    let has_a_bag = |who: Option<&Passenger>| who == Some(&Passenger::LateStudent);
    let place = |seat: &Seat, who: Option<&Passenger>| (has_a_bag(who), seat.turn);
    let in_front = clients.iter().map(|(seat, _, who)| place(seat, who)).min();
    for (mut seat, mut middle, who) in &mut clients {
        let turn = seat.turn - first;
        let behind = match count {
            ..=1 => 0.0,
            _ if in_front == Some(place(&seat, who)) => -APART,
            _ => APART,
        };
        let next = Seat { turn, behind };
        if seat.set_if_neq(next) {
            middle.translation = next.middle();
        }
    }
}

type WhoAsks = (
    Entity,
    &'static Waving,
    &'static Passenger,
    &'static Transform,
    Has<Asks>,
    Option<&'static mut Agreed>,
    Option<&'static Brings>,
    Option<&'static MindsTheRain>,
);

type RidesAlone = Or<(With<OnBoard>, With<Moves>)>;

/// While a seat is free, whoever waves shows where they want to go and what they pay. The price
/// follows the day until they sit.
/// A stranger rides alone, so none asks, and nobody asks beside one. Someone who moves house rides
/// alone too, and asks only an empty bike.
pub(crate) fn ask(
    mut commands: Commands,
    (bargain, day): (Bargain, Res<Day>),
    seeds: Res<Seeds>,
    bike: Single<&Transform, With<Bike>>,
    (seated, alone): (Query<(), With<Client>>, Query<(), RidesAlone>),
    mut waving: Query<WhoAsks, Without<Bike>>,
    mut asked: Local<u64>,
) {
    let clients = seated.iter().count();
    let listens = has_a_free_seat(clients) && alone.is_empty();
    for (entity, waving, who, place, asks, agreed, brings, minds) in &mut waving {
        let luggage = brings.and_then(Brings::luggage);
        let refuses = who.is_stranger() || minds.is_some_and(MindsTheRain::refuses);
        let listens = listens && !refuses && (clients == 0 || luggage.is_none());
        let away = place.translation.distance(bike.translation);
        if asks && (!listens || !waving.waits() || away > GIVES_UP) {
            commands.entity(entity).remove::<(Asks, Agreed, Beyond)>();
        } else if let Some(mut agreed) = agreed {
            let now = bargain.again(&agreed, *who, &day);
            if (agreed.fare(), agreed.bonus()) != now {
                agreed.costs(now);
            }
        } else if listens && waving.waits() && away < ASKS_FROM {
            *asked += 1;
            let mut rng = dice_at(seeds.of(Behaviour::SecondClients), *asked);
            let (rolls, gives_in) = ([rng.f32(), rng.f32()], rng.f32());
            let from = place.translation.xz();
            let wish = bargain.wish(*who, luggage, from, (rolls, gives_in), &day);
            if let Some(Wish { to, agreed, beyond }) = wish {
                let mut person = commands.entity(entity);
                person.insert((Asks(to), agreed));
                if let Some(beyond) = beyond {
                    person.insert(beyond);
                }
            }
        }
    }
}
