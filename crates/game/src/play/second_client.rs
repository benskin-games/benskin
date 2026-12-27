//! A second client on the bike. Their rule is in `benskin_sim::pair`.
//!
//! No button asks for a choice: the player stands still next to someone who waves, or rides on.
//! The map shows where they want to go before the player gets there, and a plate what they pay. An
//! empty bike hears the same, so the player always chooses the client.

use benskin_sim::bike_kind::{BikeKind, MOST_SEATS};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    bargain::{Agreed, Bargain, Wish},
    bike::{self, Bike, Fitted},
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
/// On the long seat, how far the first client is from the seat of a single one, and how far the next
/// ones sit from each other, in metres: `docs/reference/recipes.md` of `benskin-assets` says so.
const LONG_SEAT: (f32, f32) = (-0.10, 0.276);

/// On the bench of a tricycle, how far the clients are behind the seat of a single one, and how far each
/// place is to the right of the middle, in metres. The last one to get in squeezes between the others.
const BENCH: f32 = 0.874;
const ON_THE_BENCH: [f32; 3] = [-0.36, 0.36, 0.0];
/// The same for the only client in the box of a tricycle, in front of the load.
const IN_THE_BOX: f32 = 0.55;

/// Where a client sits on the bike.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub struct Seat {
    /// How many clients were on board when they got on.
    turn: usize,
    /// How far behind the seat of a single client they sit, in metres.
    behind: f32,
    /// How far to the right of the middle of the bike they sit, in metres.
    aside: f32,
    /// Which place of a long seat they took, from the front.
    place: Option<usize>,
}

impl Seat {
    /// The seat behind the clients who are already on board.
    pub(crate) fn after(clients: usize) -> Self {
        Self { turn: clients, ..Self::default() }
    }

    /// The number of this client, from 0 for the one who was there first.
    pub(crate) fn turn(self) -> usize {
        self.turn
    }

    /// How far behind the seat of a single client this one is, in metres.
    pub(crate) fn behind(self) -> f32 {
        self.behind
    }

    /// How far to the right of the middle of the bike this one is, in metres.
    pub(crate) fn aside(self) -> f32 {
        self.aside
    }

    /// How far behind for a model. A single client sits right behind the driver, so two have less room in
    /// front than behind. On a long seat, everyone has as much.
    pub(crate) fn of_the_model(self) -> f32 {
        if self.place.is_some() { self.behind } else { self.behind + self.behind.abs() / 2.0 }
    }

    /// The middle of the client, from the middle of the bike.
    pub(crate) fn middle(self) -> Vec3 {
        client::seat() + Vec3::new(self.aside, 0.0, self.behind)
    }
}

/// Someone who waves wants to go there, as `x` and `z`.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Asks(pub Vec2);

/// The seats of the player's bike.
#[derive(SystemParam)]
pub(crate) struct Seats<'w, 's> {
    clients: Query<'w, 's, (), With<Client>>,
    bikes: Query<'w, 's, &'static Fitted, With<Bike>>,
}

impl Seats<'_, '_> {
    /// How many clients sit on it.
    pub(crate) fn taken(&self) -> usize {
        self.clients.iter().count()
    }

    /// Which bike it is.
    pub(crate) fn kind(&self) -> BikeKind {
        bike::kind_of(self.bikes.single().ok())
    }

    /// Whether one more client finds a seat.
    pub(crate) fn has_a_free_one(&self) -> bool {
        self.kind().has_a_free_seat(self.taken())
    }
}

/// Lets several clients share the bike.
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
/// On a long seat, everyone keeps their place until they get off.
fn share_the_seat(bikes: Query<&Fitted, With<Bike>>, mut clients: Query<WhoSits, With<Client>>) {
    let kind = bike::kind_of(bikes.single().ok());
    let has_places = matches!(kind, BikeKind::Giant | BikeKind::Keke | BikeKind::Cargo);
    let mut places = [false; MOST_SEATS];
    let places = &mut places[..kind.seats()];
    // Whoever sat on a longer bike may have a place that this one does not have.
    for place in clients.iter().filter_map(|(seat, ..)| seat.place) {
        if let Some(place) = places.get_mut(place) {
            *place = true;
        }
    }
    let count_of_places = places.len();
    let mut turns: Vec<_> = clients.iter().map(|(seat, ..)| seat.turn).collect();
    turns.sort_unstable();
    let count = turns.len();
    let turn = |seat: &Seat| turns.iter().filter(|&&turn| turn < seat.turn).count();
    let has_a_bag = |who: Option<&Passenger>| who == Some(&Passenger::LateStudent);
    let order = |seat: &Seat, who: Option<&Passenger>| (has_a_bag(who), seat.turn);
    let in_front = clients.iter().map(|(seat, _, who)| order(seat, who)).min();
    for (mut seat, mut middle, who) in &mut clients {
        let turn = turn(&seat);
        let kept = seat.place.filter(|&place| place < count_of_places);
        let own = has_places.then(|| kept.or_else(|| take(places, has_a_bag(who))));
        let place = own.flatten();
        let (behind, aside) = match (place, count) {
            (Some(place), _) if kind == BikeKind::Keke => (BENCH, ON_THE_BENCH[place]),
            (Some(_), _) if kind.has_a_box() => (IN_THE_BOX, 0.0),
            (Some(place), _) => (LONG_SEAT.0 + LONG_SEAT.1 * place as f32, 0.0),
            (None, ..=1) => (0.0, 0.0),
            _ if in_front == Some(order(&seat, who)) => (-APART, 0.0),
            _ => (APART, 0.0),
        };
        let next = Seat { turn, behind, aside, place };
        if seat.set_if_neq(next) {
            middle.translation = next.middle();
        }
    }
}

/// Takes the first free place of a long seat, or the last one.
fn take(places: &mut [bool], last: bool) -> Option<usize> {
    let is_free = |place: &bool| !place;
    let place =
        if last { places.iter().rposition(is_free) } else { places.iter().position(is_free) }?;
    places[place] = true;
    Some(place)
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
    (seats, alone): (Seats, Query<(), RidesAlone>),
    mut waving: Query<WhoAsks, Without<Bike>>,
    mut asked: Local<u64>,
) {
    let clients = seats.taken();
    let listens = seats.has_a_free_one() && alone.is_empty();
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
