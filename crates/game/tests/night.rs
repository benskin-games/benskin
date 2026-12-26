//! Ends the day at a place, and looks for the bike in the morning, without a window.

use std::time::Duration;

use avian3d::prelude::LinearVelocity;
use benskin::{
    SimulationPlugin,
    adapters::MemoryStore,
    bike::{Bike, Fitted},
    ground::{Shape, Town},
    parts::Damage,
    ports::TextStore,
    purse::{Evening, Purse},
    savings::SavingsPlugin,
    theft::{
        KnownPlaces, Lent, TheftPlugin,
        night::{EndsTheDay, Morning, NightPlugin},
    },
    tired::WokeUp,
    weather::{Day, DaysBefore},
};
use benskin_sim::{
    fatigue::{Fatigue, Feels},
    night::Bill,
    parts::{Broken, Part},
    region::Region,
    relief::Relief,
    tariffs::Tariffs,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

/// Enough for the owner, a guard and an old bike.
const RICH: &str = "cash 50000\nslept 0 0 0\n";

#[derive(Resource, Default)]
struct Mornings(Vec<Morning>);

/// Whether the driver slept after each day.
#[derive(Resource, Default)]
struct Slept(Vec<bool>);

fn wake(mut mornings: MessageReader<Morning>, mut all: ResMut<Mornings>) {
    all.0.extend(mornings.read());
}

fn end(mut evenings: MessageReader<Evening>, mut slept: ResMut<Slept>) {
    slept.0.extend(evenings.read().map(|evening| evening.slept));
}

struct Game {
    app: App,
    store: MemoryStore,
}

impl Game {
    fn new(text: &str) -> Self {
        let store = MemoryStore::default();
        assert!(store.save(text).is_ok());
        Self::start(store)
    }

    fn start(store: MemoryStore) -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
            .add_plugins((TheftPlugin, NightPlugin, SavingsPlugin::new(store.clone())))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
            .insert_resource(Shape(Relief::flat()))
            .init_resource::<Mornings>()
            .init_resource::<Slept>()
            .add_systems(Last, (wake, end));
        app.finish();
        app.cleanup();
        let mut game = Self { app, store };
        game.frames(5);
        game
    }

    fn frames(&mut self, count: u32) {
        (0..count).for_each(|_| self.app.update());
    }

    fn bike(&mut self) -> Vec2 {
        let world = self.app.world_mut();
        let mut bikes = world.query_filtered::<&Transform, With<Bike>>();
        bikes.single(world).map_or(Vec2::NAN, |bike| bike.translation.xz())
    }

    /// Puts the bike at a place, at rest.
    fn put(&mut self, at: Vec2) {
        let world = self.app.world_mut();
        let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
        for (mut bike, mut speed) in bikes.iter_mut(world) {
            (bike.translation.x, bike.translation.z, speed.0) = (at.x, at.y, Vec3::ZERO);
        }
    }

    /// Beside the road, in front of the house of the driver.
    fn home(&mut self) -> Vec2 {
        let map = &self.app.world().resource::<Town>().0;
        let home = self.app.world().resource::<KnownPlaces>().0.home();
        let (x, z) = home.map(|home| home.middle()).unwrap_or_default();
        let near = |street: &benskin_sim::map::Street| Vec2::from(street.nearest(x, z));
        let house = Vec2::new(x, z);
        let roads = map.streets.iter().map(near);
        let road = roads.min_by(|a, b| a.distance(house).total_cmp(&b.distance(house)));
        let road = road.unwrap_or_default();
        road + (house - road).normalize_or_zero() * 2.5
    }

    fn sleep(&mut self, pays: bool) {
        self.app.world_mut().write_message(EndsTheDay { pays, repaired: 0 });
        self.frames(5);
    }

    /// Lets the hours pass at once, up to this one. 26 is 2:00.
    fn wait_until(&mut self, hour: f32) {
        let mut day = self.app.world_mut().resource_mut::<Day>();
        *day = day.clone().at_hour(hour);
        self.frames(3);
    }

    fn fatigue(&self) -> Fatigue {
        let world = self.app.world();
        world.resource::<WokeUp>().now(world.resource::<Day>())
    }

    fn broken(&mut self) -> Broken {
        let world = self.app.world_mut();
        world.query::<&Damage>().single(world).map_or(Broken::default(), |damage| damage.0)
    }

    fn mornings(&self) -> &[Morning] {
        &self.app.world().resource::<Mornings>().0
    }

    fn slept(&self) -> &[bool] {
        &self.app.world().resource::<Slept>().0
    }

    fn money(&self) -> i64 {
        self.app.world().resource::<Purse>().wallet().total()
    }

    fn days(&self) -> u32 {
        self.app.world().resource::<DaysBefore>().0
    }

    fn is_lent(&mut self) -> bool {
        let world = self.app.world_mut();
        world.query::<&Lent>().iter(world).any(|lent| lent.0.is_old())
    }
}

#[test]
fn the_next_start_begins_where_the_bike_slept() {
    let mut game = Game::new(RICH);
    let home = game.home();
    game.put(home);
    game.sleep(false);
    let owner = Tariffs::shipped().unwrap().costs.owner_fee;
    let night = Morning { robbed: false, bill: Bill { owner, ..Bill::default() } };
    assert_eq!((game.mornings(), game.days()), (&[night][..], 1));
    assert_eq!(game.money(), 50_000 - owner);

    let mut next = Game::start(game.store.clone());
    assert!(next.bike().distance(home) < 0.3, "{} is far from {home}", next.bike());
    assert_eq!(next.days(), 1);
}

#[test]
fn a_bike_that_slept_in_another_town_is_still_there() {
    let mut game = Game::new("cash 50000\nslept 0 0 0 mountain-town\n");
    let region = |game: &Game| game.app.world().resource::<Town>().0.region;
    assert_eq!(region(&game), Region::MountainTown);
    let place = Vec2::new(2.0, -60.0);
    game.put(place);
    game.sleep(true);
    assert_eq!(game.days(), 1);

    let mut next = Game::start(game.store.clone());
    assert_eq!(region(&next), Region::MountainTown);
    assert!(next.bike().distance(place) < 0.3, "{} is far from {place}", next.bike());
}

#[test]
fn a_player_who_stops_on_the_way_wakes_up_in_the_town_where_the_bike_slept() {
    let mut game = Game::new("cash 50000\nmap mountain-town\nslept 0 -6000 0\n");
    assert_eq!(game.app.world().resource::<Town>().0.region, Region::LargeTown);
    assert!(game.bike().distance(Vec2::new(0.0, -60.0)) < 0.3, "it is at {}", game.bike());
}

#[test]
fn a_guard_wants_money_every_night_and_no_bike_disappears() {
    let mut game = Game::new(RICH);
    for _ in 0..12 {
        game.sleep(true);
    }
    let tariffs = Tariffs::shipped().unwrap();
    let night = tariffs.costs.owner_fee + tariffs.theft.night_guard;
    assert_eq!((game.days(), game.money()), (12, 50_000 - 12 * night));
    assert!(!game.is_lent());
}

#[test]
fn a_broken_bike_stays_broken_overnight_and_costs_nothing() {
    let mut game = Game::new("cash 50000\nslept 0 0 0\nbroken wheel\nbroken engine\n");
    let home = game.home();
    game.put(home);
    let broken = Broken::default().with(Part::Wheel).with(Part::Engine);
    assert_eq!(game.broken(), broken);
    game.sleep(false);
    assert_eq!((game.days(), game.broken()), (1, broken));
    assert_eq!(game.money(), 50_000 - Tariffs::shipped().unwrap().costs.owner_fee);
}

#[test]
fn the_bill_is_what_the_night_took() {
    let mut game = Game::new("cash 900000\nslept 0 0 0\n");
    for guarded in std::iter::once(true).chain(std::iter::repeat_n(false, 200)) {
        let before = game.money();
        game.sleep(guarded);
        let bill = game.mornings().last().map(|morning| morning.bill);
        assert_eq!(bill.map(Bill::total), Some(before - game.money()));
        if game.is_lent() {
            return;
        }
    }
    unreachable!("no thief came in {} nights", game.days());
}

#[test]
fn a_bike_in_the_street_disappears_one_night() {
    let mut game = Game::new("cash 900000\nslept 0 0 0\n");
    for _ in 0..200 {
        if game.is_lent() {
            break;
        }
        game.sleep(false);
    }
    assert!(game.is_lent(), "no thief came in {} nights", game.days());
    assert!(game.mornings().last().is_some_and(|morning| morning.robbed));
    let world = game.app.world_mut();
    let (kit, broken) = world.query::<(&Fitted, &Damage)>().single(world).unwrap();
    assert_eq!((kit.0, broken.0), Default::default());
}

#[test]
fn nobody_ends_the_day_on_the_way() {
    let mut game = Game::new(RICH);
    let world = game.app.world_mut();
    for mut speed in world.query_filtered::<&mut LinearVelocity, With<Bike>>().iter_mut(world) {
        speed.0 = Vec3::NEG_Z * 8.0;
    }
    game.app.world_mut().write_message(EndsTheDay { pays: false, repaired: 0 });
    game.frames(2);
    assert!(game.mornings().is_empty(), "the bike still rolls");

    let mut first = Game::new("cash 100\n");
    first.sleep(false);
    assert!(first.mornings().is_empty(), "the first client sits on the bike");
}

#[test]
fn a_rented_room_costs_money_and_the_driver_wakes_up_fresh() {
    let mut game = Game::new(RICH);
    let (x, z) = game.app.world().resource::<KnownPlaces>().0.rooms()[0].middle();
    game.put(Vec2::new(x, z));
    game.wait_until(22.0);
    game.sleep(true);
    let tariffs = Tariffs::shipped().unwrap();
    assert_eq!(game.money(), 50_000 - tariffs.costs.owner_fee - tariffs.theft.night_room);
    let bill =
        Bill { owner: tariffs.costs.owner_fee, room: tariffs.theft.night_room, ..Bill::default() };
    assert_eq!(game.mornings(), [Morning { robbed: false, bill }]);
    assert_eq!(game.slept(), [true]);
    assert!(game.fatigue() < Fatigue::default().after(0.1), "{:?}", game.fatigue());
}

#[test]
fn a_night_beside_the_bike_is_felt_the_next_evening_also_after_a_new_start() {
    let mut game = Game::new(RICH);
    game.wait_until(22.0);
    assert_eq!(game.fatigue().feels(), Feels::Fresh);
    game.sleep(true);
    let mut next = Game::start(game.store.clone());
    next.wait_until(21.9);
    assert_eq!(next.fatigue().feels(), Feels::Tired);
}

#[test]
fn who_works_all_night_pays_the_owner_in_the_morning_and_gets_more_and_more_tired() {
    let mut game = Game::new("cash 50000\nslept 0 0 0\nbroken seat\n");
    game.wait_until(26.0);
    assert_eq!((game.days(), game.money()), (0, 50_000), "it is still the same day");
    assert_eq!(game.fatigue().feels(), Feels::Tired);
    game.wait_until(31.0);
    let fee = Tariffs::shipped().unwrap().costs.owner_fee;
    assert_eq!((game.days(), game.money()), (1, 50_000 - fee));
    assert!(game.mornings().is_empty(), "he did not sleep");
    assert_eq!(game.slept(), [false], "whoever listens must know it");
    assert_eq!(game.broken(), Broken::default().with(Part::Seat), "nobody repaired the bike");
    game.wait_until(12.0);
    assert_eq!(game.fatigue().feels(), Feels::Exhausted);
    assert!(game.fatigue() > Fatigue::default().after(28.9));
}
