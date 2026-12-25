//! Leaves the bike to a thief, chases him and rides the old bike of the owner, without a window.

use std::time::Duration;

use avian3d::prelude::*;
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls, Fitted},
    bike_motion::OnStand,
    client::Client,
    ground::Shape,
    on_foot::{ChangeSeat, HEIGHT, OnFoot},
    parts::Damage,
    purse::{KIOSK, Purse},
    riders::{RidersPlugin, Traffic, Waving},
    stir::Wades,
    theft::{BikeStand, Guard, Lent, News, StolenBike, TheftPlugin, Thief, Waits, What},
};
use benskin_sim::{
    comfort::Mood,
    parts::{Broken, Part},
    relief::Relief,
    riding::TOP_SPEED,
    shop::{Item, Kit},
    tariffs::Tariffs,
    theft::{CLUE, NOISE, loan::Loan},
    wallet::Wallet,
};
use bevy::{prelude::*, time::TimeUpdateStrategy};

const FRAMES_PER_SECOND: f32 = 64.0;
/// A colleague passes, or none does.
const HELP: f32 = 0.0;
const NO_HELP: f32 = 1.0;

/// Everything that the game announced.
#[derive(Resource, Default)]
struct Heard(Vec<What>);

fn hear(mut news: MessageReader<News>, mut heard: ResMut<Heard>) {
    heard.0.extend(news.read().map(|it| it.what));
}

/// The player on flat ground, off a bike with this kit and these broken parts.
struct Street(App);

impl Street {
    fn new() -> Self {
        Self::with(Traffic::EMPTY)
    }

    /// With these people around.
    fn with(traffic: Traffic) -> Self {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, SimulationPlugin))
            .add_plugins((RidersPlugin, TheftPlugin))
            .insert_resource(traffic)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
            .insert_resource(Shape(Relief::flat()))
            .init_resource::<Heard>()
            .add_systems(Last, hear);
        app.finish();
        app.cleanup();
        let mut street = Self(app);
        street.wait(0.5);
        street.0.world_mut().write_message(ChangeSeat);
        street.wait(0.1);
        let world = street.0.world_mut();
        for (mut fitted, mut damage) in world.query::<(&mut Fitted, &mut Damage)>().iter_mut(world)
        {
            (fitted.0, damage.0) = (own_kit(), own_damage());
        }
        street
    }

    /// The client gets off, the driver goes this far away, and a thief comes at once.
    fn left(metres: f32, colleague: f32) -> Self {
        Self::new().leave(metres, colleague)
    }

    fn leave(mut self, metres: f32, colleague: f32) -> Self {
        self.lose_the_client();
        self.put_the_driver(Vec3::new(4.0, HEIGHT / 2.0, metres)).comes(false, colleague);
        self
    }

    fn lose_the_client(&mut self) -> &mut Self {
        let world = self.0.world_mut();
        let clients: Vec<_> = world.query_filtered::<Entity, With<Client>>().iter(world).collect();
        clients.into_iter().for_each(|client| world.entity_mut(client).despawn());
        self
    }

    /// Now a thief comes as soon as nobody watches the bike.
    fn comes(&mut self, padlock: bool, colleague: f32) -> &mut Self {
        let world = self.0.world_mut();
        let bikes: Vec<_> = world.query_filtered::<Entity, With<Bike>>().iter(world).collect();
        for bike in bikes {
            world.entity_mut(bike).insert(Waits::new(padlock, 0.0, colleague));
        }
        self
    }

    fn wait(&mut self, seconds: f32) -> &mut Self {
        (0..(seconds * FRAMES_PER_SECOND) as u32).for_each(|_| self.0.update());
        self
    }

    fn put<Who: Component>(&mut self, at: Vec3) -> &mut Self {
        let world = self.0.world_mut();
        let mut places = world.query_filtered::<&mut Position, With<Who>>();
        places.iter_mut(world).for_each(|mut place| place.0 = at);
        self
    }

    fn put_the_driver(&mut self, at: Vec3) -> &mut Self {
        self.put::<OnFoot>(at)
    }

    fn place<Who: Component>(&mut self) -> Option<Vec3> {
        let world = self.0.world_mut();
        let mut places = world.query_filtered::<&Transform, With<Who>>();
        places.single(world).ok().map(|place| place.translation)
    }

    fn count<Who: Component>(&mut self) -> usize {
        let world = self.0.world_mut();
        world.query_filtered::<(), With<Who>>().iter(world).count()
    }

    fn bike(&mut self) -> (Kit, Broken, Loan) {
        let world = self.0.world_mut();
        let mut bikes = world.query::<(&Fitted, &Damage, &Lent)>();
        let Ok((fitted, damage, lent)) = bikes.single(world) else { unreachable!("no bike") };
        (fitted.0, damage.0, lent.0)
    }

    fn money(&self) -> i64 {
        self.0.world().resource::<Purse>().wallet().total()
    }

    fn heard(&self) -> &[What] {
        &self.0.world().resource::<Heard>().0
    }

    /// The fastest that the bike rides within some seconds.
    fn top_speed(&mut self) -> f32 {
        self.0.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
        self.wait(6.0);
        let world = self.0.world_mut();
        let mut bikes = world.query_filtered::<&LinearVelocity, With<Bike>>();
        bikes.iter(world).map(|velocity| velocity.xz().length()).fold(0.0, f32::max)
    }
}

fn own_kit() -> Kit {
    Kit::default().with(Item::Finish)
}

fn own_damage() -> Broken {
    Broken::default().with(Part::Mirror)
}

fn tariffs() -> Tariffs {
    let Ok(tariffs) = Tariffs::shipped() else { unreachable!("the shipped tariffs are valid") };
    tariffs
}

#[test]
fn the_thief_shows_himself_first_and_leaves_when_the_driver_runs_back() {
    let mut street = Street::left(30.0, NO_HELP);
    street.wait(CLUE - 0.5);
    assert_eq!(street.heard(), [What::SomeoneCame]);
    assert_eq!(street.count::<Thief>(), 1);
    let (bike, thief) = (street.place::<Bike>().unwrap(), street.place::<Thief>().unwrap());
    assert!(thief.xz().distance(bike.xz()) < 1.2, "he waits {thief} away from {bike}");
    street.wait(2.0);
    assert_eq!(street.heard(), [What::SomeoneCame, What::Noise]);
    street.put_the_driver(bike + Vec3::new(2.0, 0.4, 0.0)).wait(3.0);
    assert_eq!(street.heard(), [What::SomeoneCame, What::Noise, What::GaveUp]);
    assert!(street.place::<Thief>().unwrap().distance(bike) > 8.0);
    street.wait(8.0);
    assert_eq!((street.count::<Thief>(), street.count::<StolenBike>()), (0, 0));
    assert_eq!(street.bike(), (own_kit(), own_damage(), Loan::None));
}

#[test]
fn without_a_colleague_the_owner_lends_an_old_slow_bike_for_a_debt() {
    let mut street = Street::left(30.0, NO_HELP);
    street.wait(CLUE + NOISE + 0.5);
    let bikes = [What::SomeoneCame, What::Noise, What::RodeOff, What::Gone];
    assert_eq!(street.heard(), bikes);
    let old = (Kit::default(), Broken::default(), Loan::OldBike { waits: own_kit() });
    assert_eq!(street.bike(), old);
    assert_eq!(street.money(), -tariffs().theft.lent_bike);
    // The player sits on it, near where they stood.
    assert_eq!((street.count::<OnFoot>(), street.count::<OnStand>()), (0, 0));
    assert!(street.place::<Bike>().unwrap().distance(Vec3::new(4.0, 0.5, 30.0)) < 10.0);
    let speed = street.top_speed();
    assert!((0.7..0.85).contains(&(speed / TOP_SPEED)), "{speed} m/s");
    street.wait(8.0);
    assert_eq!(street.count::<StolenBike>(), 0);
}

#[test]
fn a_driver_who_catches_the_thief_has_the_same_bike_back_for_nothing() {
    let mut street = Street::left(30.0, HELP);
    street.wait(CLUE + NOISE + 2.0);
    assert_eq!(street.bike(), (Kit::default(), Broken::default(), Loan::None));
    assert_eq!(street.count::<StolenBike>(), 1);
    let thief = street.place::<StolenBike>().unwrap();
    street.put::<Bike>(thief + Vec3::Z * 2.0).wait(0.2);
    assert_eq!(street.heard().last(), Some(&What::CameBack));
    assert_eq!(street.bike(), (own_kit(), own_damage(), Loan::None));
    assert_eq!((street.money(), street.count::<StolenBike>()), (0, 0));
    assert_eq!(street.count::<Thief>(), 1, "he runs away");
    let world = street.0.world_mut();
    let wades = world.query_filtered::<&Wades, With<Thief>>().single(world);
    assert_eq!(wades.ok(), Some(&Wades::RUNNER));
}

#[test]
fn a_driver_who_does_not_chase_loses_the_bike_in_time() {
    let mut street = Street::left(30.0, HELP);
    street.wait(CLUE + NOISE + 1.0);
    assert_eq!(street.money(), 0);
    street.wait(tariffs().time.chase as f32);
    assert_eq!(street.heard().last(), Some(&What::Gone));
    assert_eq!(street.bike().2, Loan::OldBike { waits: own_kit() });
    assert_eq!(street.money(), -tariffs().theft.lent_bike);
}

#[test]
fn nobody_steals_a_bike_with_a_client_on_it() {
    let mut street = Street::new();
    street.put_the_driver(Vec3::new(4.0, HEIGHT / 2.0, 30.0)).comes(false, NO_HELP).wait(20.0);
    assert!(street.heard().is_empty());
}

/// How each client on the bike feels.
fn moods(street: &mut Street) -> Vec<Mood> {
    let world = street.0.world_mut();
    world.query::<&Client>().iter(world).map(Client::mood).collect()
}

#[test]
fn two_clients_guard_the_bike_until_the_last_one_leaves() {
    let mut street = Street::new();
    let world = street.0.world_mut();
    let bike = world.query_filtered::<Entity, With<Bike>>().single(world).ok();
    let Some(bike) = bike else { unreachable!("no bike") };
    let second = world.spawn((Client::default(), Transform::default(), ChildOf(bike))).id();
    street.put_the_driver(Vec3::new(4.0, HEIGHT / 2.0, 30.0)).comes(false, NO_HELP).wait(35.0);
    assert_eq!(moods(&mut street), [Mood::Worried; 2], "both wait for the driver");
    assert!(street.heard().is_empty());

    street.0.world_mut().entity_mut(second).despawn();
    street.wait(CLUE + 1.0);
    assert!(street.heard().is_empty(), "one client still sits there");

    for _ in 0..60 {
        if street.count::<Client>() == 0 {
            break;
        }
        assert!(street.heard().is_empty());
        street.wait(5.0);
    }
    assert_eq!(street.count::<Client>(), 0, "nobody waits forever");
    street.wait(CLUE + NOISE + 5.0);
    assert!(street.heard().contains(&What::RodeOff));
}

#[test]
fn nobody_gets_on_while_the_driver_chases_the_thief() {
    let mut street = Street::with(Traffic { clients: 1, ..Traffic::EMPTY }).leave(30.0, HELP);
    street.wait(CLUE + NOISE + 1.0);
    let meets_someone = |street: &mut Street| {
        let Some(bike) = street.place::<Bike>() else { unreachable!("no bike") };
        let world = street.0.world_mut();
        let mut waves = world.query_filtered::<&mut Transform, With<Waving>>();
        waves.iter_mut(world).for_each(|mut it| it.translation = bike + Vec3::X * 2.0);
        street.wait(1.0);
        street.count::<Client>()
    };
    assert_eq!(meets_someone(&mut street), 0);
    assert_eq!(street.heard().last(), Some(&What::RodeOff), "the chase still goes on");
    street.wait(tariffs().time.chase as f32);
    assert_eq!(meets_someone(&mut street), 1);
}

#[test]
fn someone_at_the_kiosk_looks_after_the_bike_for_money() {
    let price = tariffs().theft.guard;
    let mut street = Street::new();
    let bike = Vec3::new(KIOSK.x - 4.5, 0.55, KIOSK.y);
    street.lose_the_client().put::<Bike>(bike);
    street.put_the_driver(bike + Vec3::new(-1.0, 0.4, 0.0)).comes(false, NO_HELP);
    street.0.world_mut().write_message(Guard);
    street.wait(0.2);
    assert_eq!(street.money(), 0, "nobody looks after a bike for free");
    street.0.world_mut().resource_mut::<Purse>().update(|wallet| {
        *wallet = Wallet { cash: price, mobile: price };
    });
    street.0.world_mut().write_message(Guard);
    street.wait(0.2);
    street.0.world_mut().write_message(Guard);
    street.wait(0.2);
    assert_eq!(street.money(), price, "one stop pays once");
    street.put_the_driver(bike + Vec3::new(-40.0, 0.4, 0.0)).wait(20.0);
    assert!(street.heard().is_empty());
}

#[test]
fn a_thief_never_touches_a_padlock_by_day() {
    let mut street = Street::left(30.0, NO_HELP);
    street.comes(true, NO_HELP).wait(CLUE + 1.0);
    assert_eq!(street.heard(), [What::SomeoneCame, What::GaveUp]);
}

#[test]
fn colleagues_wait_at_their_stands() {
    let mut street = Street::new();
    assert_eq!(street.count::<BikeStand>(), 6);
}
