use benskin_sim::{
    bandit::{Clues, Stranger},
    bike_kind::BikeKind,
    moving::Luggage,
    shop::Kit,
};
use bevy::prelude::*;

use super::{
    AfterTheScene, Scene, Stage, Unit, bike::from_the_side, place::before, ready::is_ready, unit,
};
use crate::{
    bike::Bike,
    client::{self, Client, Passenger},
    ground::Shape,
    moving::{Everyone, Moves},
    riders::{Traffic, Waving},
    rides::{GoesTo, Travels},
    runaway::Flees,
    second_client::Seat,
    strangers::Cast,
};

/// Where someone waits beside the main street, as `x` and `z`, in metres.
const WAITS: (f32, f32) = (4.6, -20.0);
/// On the avenue before the lycée, a short ride from the hospital, as `x` and `z`.
const NEAR_THE_HOSPITAL: (f32, f32) = (892.0, -71.9);
/// How long the client still sits there, in seconds.
const LOOKS_AROUND: f32 = 2.0;
/// Where a client who flees says they go. They get nervous 45 m before it.
const PRETENDS: Vec2 = Vec2::new(0.0, -100.0);

pub(super) const UNITS: &[Unit] = &[
    unit("student", "He is late for school", |_, scene| sits(scene, Passenger::LateStudent)),
    unit("trader", "She comes from the market", |_, scene| sits(scene, Passenger::MarketTrader)),
    unit("grandfather", "He has time", |_, scene| sits(scene, Passenger::Grandfather)),
    unit("businesswoman", "She is busy", |_, scene| sits(scene, Passenger::Businesswoman)),
    unit("groom", "He is on his way to his wedding", |_, scene| sits(scene, Passenger::Groom)),
    unit("goat-owner", "He comes from the country", |_, scene| {
        sits(scene, Passenger::GoatOwner);
    }),
    unit("mother", "She is about to have a baby", |_, scene| {
        sits(scene, Passenger::ExpectantMother);
    }),
    unit("urgent", "She waits, and has to get to the hospital at once", |app, scene| {
        scene.client = None;
        scene.start = before(scene.region, |_| Some(NEAR_THE_HOSPITAL));
        let ahead = scene.start.towards;
        let at = scene.start.at + ahead * 20.0 + ahead.perp() * 3.0;
        waits_at(app, Passenger::ExpectantMother, at.into());
    }),
    unit("waits", "Someone waits, and the seat is free", |app, scene| {
        scene.client = None;
        waits(app, Passenger::MarketTrader);
    }),
    unit("two", "A second client waits", |app, _| waits(app, Passenger::MarketTrader)),
    unit("six", "Six clients on the giant bike", |app, scene| {
        scene.kit = Kit::default().on(BikeKind::Giant);
        app.add_systems(Stage, five_more.in_set(AfterTheScene));
    }),
    unit("three", "Three clients in the yellow tricycle", |app, scene| {
        scene.kit = Kit::default().on(BikeKind::Keke);
        app.add_systems(Stage, (two_more, from_the_side).in_set(AfterTheScene));
    }),
    unit("moves", "Someone moves house, with a whole room", |app, scene| {
        brings(app, scene, Luggage::Household);
    }),
    unit("sacks", "A trader with six full sacks in the box of the blue tricycle", |app, scene| {
        in_the_box(app, scene, Luggage::Sacks);
    }),
    unit(
        "fridge",
        "A whole home with its fridge, in the box of the blue tricycle",
        |app, scene| {
            in_the_box(app, scene, Luggage::WholeHome);
        },
    ),
    unit("pig", "Someone brings a live pig home", |app, scene| brings(app, scene, Luggage::Pig)),
    unit("gets-off", "The client is there, pays and gets off", |app, scene| {
        sits(scene, Passenger::Businesswoman);
        app.add_systems(FixedUpdate, arrive.run_if(is_ready));
    }),
    unit("flees", "The client jumps off without paying", |app, _| {
        app.add_systems(Stage, plan_to_flee.in_set(AfterTheScene));
    }),
    unit("stranger", "An honest stranger waits", |app, scene| {
        scene.client = None;
        stranger(app, Passenger::ManInOpenShirt, false);
    }),
    unit("bandit", "A bandit waits, with every clue", |app, scene| {
        scene.client = None;
        stranger(app, Passenger::ManInCap, true);
    }),
];

/// They are on board already, with all their things, and go nowhere.
fn in_the_box(app: &mut App, scene: &mut Scene, luggage: Luggage) {
    scene.kit = Kit::default().on(BikeKind::Cargo);
    sits(scene, Passenger::MarketTrader);
    let load = move |mut commands: Commands, client: Single<Entity, With<Client>>| {
        commands.entity(*client).insert(Moves::new(luggage, 1_000.0));
    };
    app.add_systems(Stage, (load, from_the_side).in_set(AfterTheScene));
}

fn sits(scene: &mut Scene, who: Passenger) {
    scene.client = Some(who);
}

pub(super) fn waits(app: &mut App, passenger: Passenger) {
    waits_at(app, passenger, WAITS);
}

fn waits_at(app: &mut App, passenger: Passenger, (x, z): (f32, f32)) {
    let stand =
        move |shape: Res<Shape>,
              mut waiting: Query<(&mut Transform, &mut Passenger), With<Waving>>| {
            for (mut place, mut who) in &mut waiting {
                place.translation = Vec3::new(x, shape.0.height(x, z) + client::SIZE.y / 2.0, z);
                *who = passenger;
            }
        };
    app.insert_resource(Traffic { clients: 1, ..Traffic::EMPTY })
        .add_systems(Stage, stand.in_set(AfterTheScene));
}

/// They sit beside the one who is there already, and go nowhere.
fn two_more(mut commands: Commands, bike: Single<Entity, With<Bike>>) {
    for (number, who) in [Passenger::Grandfather, Passenger::Businesswoman].into_iter().enumerate()
    {
        let sits = (client::seated(who), Seat::after(number + 1), Travels::default());
        commands.spawn((sits, ChildOf(*bike)));
    }
}

/// They sit behind the one who is there already, and go nowhere.
fn five_more(mut commands: Commands, bike: Single<Entity, With<Bike>>) {
    let more = [
        Passenger::Businesswoman,
        Passenger::Grandfather,
        Passenger::MarketTrader,
        Passenger::Groom,
        Passenger::GoatOwner,
    ];
    for (number, who) in more.into_iter().enumerate() {
        let sits = (client::seated(who), Seat::after(number + 1), Travels::default());
        commands.spawn((sits, ChildOf(*bike)));
    }
}

fn brings(app: &mut App, scene: &mut Scene, luggage: Luggage) {
    scene.client = None;
    waits(app, Passenger::LateStudent);
    app.insert_resource(Everyone(Some(luggage)));
}

fn stranger(app: &mut App, who: Passenger, is_bandit: bool) {
    let clues = Clues { vague: is_bandit, never_bargains: is_bandit, followed: is_bandit };
    app.insert_resource(Cast(Some(Stranger { is_bandit, clues })));
    waits(app, who);
}

fn plan_to_flee(mut commands: Commands, clients: Query<Entity, With<Client>>) {
    for client in &clients {
        commands.entity(client).remove::<Travels>().insert((Flees::default(), GoesTo(PRETENDS)));
    }
}

/// The place of the client is where the bike stands.
fn arrive(
    time: Res<Time>,
    mut since: Local<f32>,
    bike: Single<&Transform, With<Bike>>,
    mut clients: Query<&mut GoesTo, With<Client>>,
) {
    *since += time.delta_secs();
    if *since > LOOKS_AROUND {
        clients.iter_mut().for_each(|mut to| to.0 = bike.translation.xz());
    }
}
