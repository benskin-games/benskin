//! Rides: a client gets on, holds the fare up when they are there, then pays at the next stop.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    climb::Room,
    destination::Destinations,
    hurry::Deadline,
    pair,
    passenger::{Stage, Trip, plans_to_flee},
};
use bevy::prelude::*;

use crate::{
    bargain::{self, Agreed, Bargain, Wish},
    bike::{self, Bike},
    bike_motion::OnStand,
    bystanders::Astray,
    client::{self, Client, Passenger},
    climbing::{Climbs, end_the_ride},
    drenched::MindsTheRain,
    good_name::Driving,
    ground::{Shape, Town},
    knock::Knocked,
    moving::{Beyond, Brings, Moves},
    purse::Purse,
    riders::Waving,
    rivals::Taken,
    runaway::{self, Flees, Prices, Runner},
    second_client::{Asks, Seat, Seats},
    seeds::{Behaviour, Seeds, dice_at},
    strangers::{Meeting, OnBoard},
    theft::StolenBike,
    travel::{MakesAhead, MapStage, OfAMap, OnEachMap, ThisMap},
    way_home::GotOff,
    weather::Day,
};

/// The first client bargains neither well nor badly.
const USUAL_BARGAIN: f32 = 0.5;
/// A client gets on from this far, in metres.
pub(crate) const NEXT_TO: f32 = 4.0;
/// A bike slower than this has stopped, in metres per second.
pub(crate) const STOPPED: f32 = 0.5;

/// Every place where a client can go.
#[derive(Resource)]
pub(crate) struct Places(pub(crate) Destinations);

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

/// The time that a client gives the driver. Someone who plans to flee has one too, so it gives
/// nobody away.
#[derive(Component, Debug)]
pub struct Patience {
    deadline: Deadline,
    /// The first client sits there from the start. Their time runs once the bike moves, so a new
    /// player can look around first.
    runs: bool,
}

impl Patience {
    /// For a ride of this many metres along the streets. The time runs once the bike moves.
    #[must_use]
    pub fn new(who: Passenger, metres: f32) -> Self {
        Self { deadline: Deadline::new(who.hurry(), metres), runs: false }
    }

    /// The same for someone who gets on during the day: their time runs at once.
    pub(crate) fn running(who: Passenger, metres: f32) -> Self {
        Self { runs: true, ..Self::new(who, metres) }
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
        app.init_resource::<Seeds>()
            .init_resource::<Driving>()
            .add_message::<Taken>()
            .makes_ahead::<Places>()
            .on_each_map(MapStage::Before, || find_the_places)
            .add_systems(PostStartup, send_the_first_client.after(client::seat_first_client))
            .add_systems(
                FixedUpdate,
                (
                    (bargain::expect_the_length, pass_time)
                        .chain()
                        .after(client::feel_the_road)
                        .before(client::get_off),
                    (arrive, get_on).chain().after(client::get_off).before(runaway::jump_off),
                ),
            );
    }
}

impl OfAMap for Places {
    fn of(town: &Town, _: &Shape) -> Self {
        Self(Destinations::of(&town.0))
    }
}

fn find_the_places(mut commands: Commands, map: ThisMap) {
    commands.insert_resource(map.part::<Places>());
}

/// The first client sits there from the start, and goes straight on.
pub(crate) fn send_the_first_client(
    mut commands: Commands,
    (places, bargain, day): (Res<Places>, Bargain, Res<Day>),
    bike: Single<&Transform, With<Bike>>,
    clients: Query<(Entity, &Passenger), With<Client>>,
) {
    let from = (bike.translation.x, bike.translation.z);
    let Some(to) = places.0.straight_on(from) else { return };
    for (client, who) in &clients {
        let agreed = bargain.agree(*who, &[from.into(), to.into()], USUAL_BARGAIN, &day);
        let patience = Patience::new(*who, agreed.metres());
        commands.entity(client).insert((GoesTo(to.into()), patience, agreed));
    }
}

/// A ride that takes too long costs the patience of the client.
fn pass_time(
    time: Res<Time>,
    bike: Single<(&Transform, &LinearVelocity), With<Bike>>,
    mut clients: Query<(Entity, &mut Client, &mut Patience)>,
    climbers: Query<&Climbs>,
) {
    let moves = bike.1.dot(bike::heading(bike.0)).abs() > STOPPED;
    for (entity, mut client, mut patience) in &mut clients {
        patience.runs |= moves;
        // Nobody blames the driver for the time that they need themselves.
        if patience.runs && !climbers.iter().any(|climbs| climbs.seat == entity) {
            patience.deadline.pass(time.delta_secs(), client.comfort_mut());
        }
    }
}

type WhoTravels = (
    Entity,
    &'static Client,
    &'static GoesTo,
    &'static Agreed,
    &'static mut Travels,
    Option<&'static Passenger>,
    Option<&'static Moves>,
);

pub(crate) fn arrive(
    mut commands: Commands,
    (prices, mut driving): (Res<Prices>, Option<ResMut<Driving>>),
    bike: Single<(&Transform, &LinearVelocity), With<Bike>>,
    mut clients: Query<WhoTravels, Without<Beyond>>,
    mut purse: ResMut<Purse>,
    mut got_off: MessageWriter<GotOff>,
) {
    let speed = bike.1.dot(bike::heading(bike.0));
    for (entity, client, goes_to, agreed, mut travels, who, moves) in &mut clients {
        let stage = travels.trip.ride(goes_to.away(bike.0), speed);
        travels.arrived = stage != Stage::OnTheWay;
        if stage == Stage::Pays {
            let agreed = agreed.fare();
            let (paid, fuel) = match moves {
                Some(moves) => moves.payment(client.mood(), agreed, &prices.0),
                None => (client.mood().payment(agreed), prices.0.costs.fuel_per_ride),
            };
            purse.update(|wallet| {
                wallet.cash += paid;
                wallet.pay(fuel);
            });
            if let Some(driving) = &mut driving {
                driving.ends(client.mood());
            }
            end_the_ride(&mut commands, entity);
            got_off.write(GotOff { client: entity, who: who.copied(), to: Some(goes_to.0) });
            info!("the client pays {paid} FCFA");
        }
    }
}

type WhoWaves = (
    Entity,
    &'static mut Waving,
    &'static Passenger,
    &'static Transform,
    Option<(&'static Asks, &'static Agreed, Option<&'static Beyond>)>,
    Option<&'static Brings>,
    Option<&'static MindsTheRain>,
);

type Ridden = (With<Bike>, Without<OnStand>, Without<Knocked>);
type RidesAlone = Or<(With<OnBoard>, With<Moves>)>;

/// Someone who waves gets on when the bike stops next to them, and a second client once it has
/// stood there for a moment. A stranger talks first, and rides alone. So does someone who moves
/// house. In the rain, some think about it or refuse. Nobody gets on during a chase, or without the
/// driver.
pub(crate) fn get_on(
    (mut commands, mut taken): (Commands, MessageWriter<Taken>),
    (time, prices, bargain): (Res<Time>, Res<Prices>, Bargain),
    bike: Single<(Entity, &Transform, &LinearVelocity), Ridden>,
    (seats, mut seated, alone): (Seats, Query<&mut Client>, Query<(), RidesAlone>),
    (meeting, runners, stolen): (Res<Meeting>, Query<&Runner>, Query<&StolenBike>),
    mut waving: Query<WhoWaves, (Without<Bike>, Without<Astray>)>,
    (seeds, mut day, mut rides, mut stood): (Res<Seeds>, ResMut<Day>, Local<u64>, Local<f32>),
) {
    let before = std::mem::take(&mut *stood);
    let (bike, place, velocity) = *bike;
    let chasing = runners.iter().any(|runner| runner.end().is_none())
        || stolen.iter().any(StolenBike::is_chased);
    let on_board = seats.taken();
    if velocity.length() > STOPPED || !seats.has_a_free_one() || chasing || !alone.is_empty() {
        return;
    }
    let near = |client: &Transform| client.translation.distance(place.translation) < NEXT_TO;
    let next = waving.iter_mut().find(|(waits, waving, who, client, _, brings, minds)| {
        let fits = on_board == 0 || !brings.is_some_and(Brings::something);
        let lets_on = meeting.lets_on(*waits, **who) && minds.is_none_or(MindsTheRain::lets_on);
        waving.waits() && near(client) && fits && lets_on
    });
    let Some((waits, mut waving, &who, waited, asks, brings, _)) = next else { return };
    if on_board > 0 {
        *stood = before + time.delta_secs();
        if *stood < pair::STANDS {
            return;
        }
        *stood = 0.0;
        // It takes longer than it is shown.
        let board = prices.0.time.board;
        seated.iter_mut().for_each(|mut client| client.comfort_mut().wait(board));
        day.lose(board);
        info!("a second client gets on");
    }
    taken.write(Taken { at: waited.translation, by: bike });
    waving.comes();
    *rides += 1;
    let mut rng = dice_at(seeds.of(Behaviour::Rides), *rides);
    let roll = rng.f32();
    let mut client = commands.spawn((client::seated(who), Seat::after(on_board), ChildOf(bike)));
    let seat = client.id();
    let from = (place.translation.x, place.translation.z);
    let (rolls, gives_in) = ([rng.f32(), rng.f32()], rng.f32());
    let luggage = brings.and_then(Brings::luggage);
    // Whoever named a price keeps it.
    let wish = asks.map(|(asks, agreed, beyond)| Wish {
        to: asks.0,
        agreed: agreed.clone(),
        beyond: beyond.copied(),
    });
    let wish = wish.or_else(|| bargain.wish(who, luggage, from.into(), (rolls, gives_in), &day));
    let mut moves = None;
    if let Some(Wish { to, agreed, beyond }) = wish {
        let metres = agreed.metres();
        client.insert((GoesTo(to), Patience::running(who, metres), agreed));
        if let Some(beyond) = beyond {
            client.insert(beyond);
        }
        moves = luggage.map(|luggage| Moves::new(luggage, metres));
    }
    if let Some(moves) = moves {
        // They stay with their things, so they never flee.
        client.insert((moves, Travels::default()));
        day.lose(prices.0.time.load);
    } else if plans_to_flee(roll) && !who.is_urgent() {
        client.insert(Flees::default());
    } else {
        client.insert(Travels::default());
    }
    // They sit for the rules. The player sees them come.
    let bike = (place, Room::of(seats.kind()));
    let climbs = Climbs::client((seat, Some(who)), 0.0, bike, waited.translation, false);
    commands.entity(waits).insert(climbs);
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use benskin_sim::{
        comfort::Mood,
        map::Map,
        tariffs::Tariffs,
        weather::{Sky, Weather},
    };
    use bevy::time::TimeUpdateStrategy;

    use super::*;

    const STEP: Duration = Duration::from_millis(200);

    /// The first client on a bike that stands still, without physics.
    fn new_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(STEP))
            .insert_resource(Places(Destinations::of(&Map::first(1))))
            .insert_resource(Town(Map::first(1)))
            .insert_resource(Prices(Tariffs::shipped().unwrap()))
            .insert_resource(Day::under(Sky::always(Weather::Dry)))
            .add_systems(PostStartup, send_the_first_client)
            .add_systems(Update, pass_time);
        app.world_mut()
            .spawn((Bike, Transform::default(), LinearVelocity::ZERO))
            .with_child(client::seated(Passenger::LateStudent));
        app.update();
        app
    }

    fn ride(app: &mut App, speed: f32, seconds: f32) -> Mood {
        let world = app.world_mut();
        let mut bikes = world.query_filtered::<(&Transform, &mut LinearVelocity), With<Bike>>();
        for (place, mut velocity) in bikes.iter_mut(world) {
            velocity.0 = bike::heading(place) * speed;
        }
        (0..(seconds / STEP.as_secs_f32()) as u32).for_each(|_| app.update());
        let world = app.world_mut();
        world.query::<&Client>().single(world).unwrap().mood()
    }

    #[test]
    fn the_first_client_waits_for_a_new_player_and_then_for_nobody() {
        let mut app = new_app();
        assert_eq!(ride(&mut app, 0.0, 600.0), Mood::Calm);
        assert_eq!(ride(&mut app, 5.0, 1.0), Mood::Calm);
        assert_eq!(ride(&mut app, 0.0, 600.0), Mood::WantsOff);
    }
}
