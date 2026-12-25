//! Two games never look alike, and one game always comes back as it was.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use benskin::{
    SimulationPlugin,
    adapters::MemoryStore,
    chase::{ChasePlugin, Chaser},
    client::Passenger,
    crossing::{Crossing, CrossingPlugin},
    games::{self, Games, GamesPlugin, Kept},
    ports::TextStore,
    riders::{OtherRider, RidersPlugin, TaxiLook, Waving},
    savings::SavingsPlugin,
    seeds::SeedsPlugin,
    watering::WateringPlugin,
    weather::Day,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

/// A device that keeps its texts between two starts.
#[derive(Clone, Default)]
struct Device(Arc<Mutex<HashMap<String, MemoryStore>>>);

impl Device {
    fn text(&self, name: &str) -> MemoryStore {
        let mut texts = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        texts.entry(name.into()).or_default().clone()
    }

    fn with_seed(seed: u64) -> Self {
        let device = Self::default();
        assert!(device.text("seed").save(&format!("seed {seed}\n")).is_ok());
        device
    }

    fn start(&self) -> App {
        self.start_asked(None)
    }

    fn start_asked(&self, asked: Option<u64>) -> App {
        let games = Games::new(|name| self.text(name));
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
            .add_plugins((RidersPlugin, CrossingPlugin, ChasePlugin, WateringPlugin))
            .add_plugins((
                SavingsPlugin::new(games.store(Kept::Savings)),
                SeedsPlugin::new(games.store(Kept::Seed), || 77).asked(asked),
                GamesPlugin(games),
            ))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        app.finish();
        app.cleanup();
        app.update();
        app
    }
}

/// What stands where in the street, in an order that does not depend on the world.
#[derive(Debug, PartialEq)]
struct Street {
    /// Who crosses where along the street.
    parties: Vec<(String, i32)>,
    /// The animals with a temper.
    homes: Vec<[i32; 2]>,
    clients: Vec<(Passenger, [i32; 2])>,
    looks: Vec<u32>,
    /// The hours at which the weather of this day changes.
    sky: String,
}

fn street(app: &mut App) -> Street {
    let at = |place: &Transform| {
        [place.translation.x, place.translation.z].map(|it| (it * 100.0) as i32)
    };
    let world = app.world_mut();
    let mut parties = world.query::<&Crossing>();
    let along = |party: &Crossing| (party.along() * 100.0) as i32;
    let mut parties: Vec<_> =
        parties.iter(world).map(|party| (format!("{:?}", party.kind()), along(party))).collect();
    parties.sort_unstable();
    let mut homes = world.query_filtered::<&Transform, With<Chaser>>();
    let mut homes: Vec<_> = homes.iter(world).map(at).collect();
    homes.sort_unstable();
    let mut clients = world.query::<(&Waving, &Passenger, &Transform)>();
    let mut clients: Vec<_> =
        clients.iter(world).map(|(_, who, place)| (*who, at(place))).collect();
    clients.sort_unstable_by_key(|client| client.1);
    let mut looks = world.query_filtered::<&TaxiLook, With<OtherRider>>();
    let mut looks: Vec<_> = looks.iter(world).map(|look| look.number).collect();
    looks.sort_unstable();
    let mut day = world.resource::<Day>().clone();
    let mut sky = String::new();
    for _ in 7..22 {
        sky += &format!("{:?} ", day.weather());
        day.skip_an_hour();
    }
    Street { parties, homes, clients, looks, sky }
}

#[test]
fn two_games_differ_and_one_seed_always_gives_the_same() {
    let first = street(&mut Device::with_seed(1).start());
    assert_eq!(first, street(&mut Device::with_seed(1).start()));
    let other = street(&mut Device::with_seed(2).start());
    assert_ne!(first.parties, other.parties);
    assert_ne!(first.homes, other.homes);
    assert_ne!(first.clients, other.clients);
    assert_ne!(first.looks, other.looks);
    assert_ne!(first.sky, other.sky);
    assert!(!first.homes.is_empty() && first.clients.len() == other.clients.len());
}

#[test]
fn a_player_who_comes_back_finds_the_same_homes_and_other_clients() {
    let device = Device::with_seed(1);
    let (first, second) = (street(&mut device.start()), street(&mut device.start()));
    assert_ne!(first.clients, second.clients);
    assert_eq!(first, Street { clients: first.clients.clone(), ..second });
}

#[test]
fn another_game_brings_its_own_street_and_nothing_of_the_one_before() {
    let device = Device::with_seed(1);
    let mut app = device.start();
    let first = street(&mut app);
    assert!(games::begin(app.world_mut(), 1).is_ok());
    let other = street(&mut app);
    // The same as a start with that game alone.
    assert_eq!(other, street(&mut Device::with_seed(77).start()));
    assert_eq!(device.text("seed-2").load().as_deref(), Some("seed 77\nstarts 1\n"));
    games::open(app.world_mut(), 0);
    let again = street(&mut app);
    assert_eq!(first, Street { clients: first.clients.clone(), ..again });
}

#[test]
fn a_game_from_before_gets_a_seed_and_keeps_it() {
    let device = Device::default();
    assert!(device.text("savings").save("cash 500\ndays 3\nsecond 60\n").is_ok());
    drop(device.start());
    assert_eq!(device.text("seed").load().as_deref(), Some("seed 77\nstarts 1\n"));
    drop(device.start());
    assert_eq!(device.text("seed").load().as_deref(), Some("seed 77\nstarts 2\n"));
}

#[test]
fn a_seed_that_the_player_asks_for_changes_no_text() {
    let device = Device::with_seed(1);
    let asked = street(&mut device.start_asked(Some(2)));
    assert_eq!(asked, street(&mut Device::with_seed(2).start()));
    assert_eq!(device.text("seed").load().as_deref(), Some("seed 1\n"));
}
