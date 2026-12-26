use std::time::Duration;

use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::{
    client::{self, Passenger},
    horn::Horn,
    rides::{GoesTo, Places, Travels},
};

#[test]
fn eight_riders_near_the_player_never_all_choose_at_the_same_step() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, crate::SimulationPlugin, RidersPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Traffic::EMPTY);
    app.finish();
    app.cleanup();
    app.update();
    let shape = app.world().resource::<Shape>().clone();
    for number in 0..8u8 {
        let z = -10.0 - 7.0 * f32::from(number);
        app.world_mut().spawn(from_the_front(&shape, 1, number.into(), z));
    }
    let mut choices = 0;
    for _ in 0..64 {
        app.update();
        let world = app.world_mut();
        let mut riders = world.query_filtered::<&OtherRider, Without<Far>>();
        let now = riders.iter(world).filter(|rider| rider.since_choice == 0.0).count();
        assert!(now <= 2, "{now} riders choose at once");
        choices += now;
    }
    assert!((78..=90).contains(&choices), "{choices} choices in a second");
}

#[test]
fn riders_hear_the_horn_from_the_bike_of_the_player_only() {
    let mut app = App::new();
    app.init_resource::<BikesNearby>()
        .insert_resource(Horn::sounding())
        .add_systems(Update, look_around);
    let player = (Motorbike, Transform::default(), LinearVelocity::ZERO);
    let player = app.world_mut().spawn(player).id();
    app.world_mut().spawn(from_the_front(&Shape::default(), 1, 1, -10.0));
    app.update();
    let seen = &app.world().resource::<BikesNearby>().0;
    assert_eq!(seen.len(), 2);
    for bike in seen {
        assert_eq!(bike.honks, bike.entity == player);
    }
}

#[test]
fn the_riders_know_the_ends_of_the_main_street() {
    assert_eq!(street::map().main_street(), Some(street::ENDS));
}

/// Many people who start to wait around the player, who stands here.
fn waiting_around(at: (f32, f32)) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, crate::SimulationPlugin, RidersPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Traffic { clients: 100, ..Traffic::EMPTY });
    app.finish();
    app.cleanup();
    app.update();
    let world = app.world_mut();
    let seated: Vec<_> =
        world.query_filtered::<Entity, With<client::Client>>().iter(world).collect();
    seated.into_iter().for_each(|it| world.entity_mut(it).despawn());
    put_the_bike(&mut app, at);
    let world = app.world_mut();
    world.query::<&mut Waving>().iter_mut(world).for_each(|mut it| it.away = Some(60.0));
    app.update();
    app
}

fn put_the_bike(app: &mut App, (x, z): (f32, f32)) {
    let world = app.world_mut();
    let height = world.resource::<Shape>().0.height(x, z) + 0.55;
    let mut bikes = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    for (mut place, mut velocity) in bikes.iter_mut(world) {
        place.translation = Vec3::new(x, height, z);
        velocity.0 = Vec3::ZERO;
    }
}

/// Where those wait who have to get to the hospital.
fn urgent(app: &mut App) -> Vec<(f32, f32)> {
    let world = app.world_mut();
    let mut waiting = world.query_filtered::<(&Transform, &Passenger), With<Waving>>();
    let urgent = waiting.iter(world).filter(|it| it.1.is_urgent());
    urgent.map(|(at, _)| (at.translation.x, at.translation.z)).collect()
}

/// On the avenue before the lycée, a short ride from the hospital.
const NEAR_THE_HOSPITAL: (f32, f32) = (892.0, -71.9);

#[test]
fn some_who_wait_near_the_hospital_have_to_get_there_and_nobody_far_from_it() {
    let near = urgent(&mut waiting_around(NEAR_THE_HOSPITAL)).len();
    assert!((4..=25).contains(&near), "{near} of 100");
    assert_eq!(urgent(&mut waiting_around((-306.0, -10.0))), []);
}

#[test]
fn an_urgent_ride_goes_to_the_emergency_entrance() {
    let mut app = waiting_around(NEAR_THE_HOSPITAL);
    let (x, z) = urgent(&mut app)[0];
    // Nobody else may get on first.
    let world = app.world_mut();
    let others = world.query_filtered::<(Entity, &Transform), With<Waving>>();
    let others: Vec<_> = { others }
        .iter(world)
        .filter(|it| (it.1.translation.x, it.1.translation.z) != (x, z))
        .map(|it| it.0)
        .collect();
    others.into_iter().for_each(|it| world.entity_mut(it).despawn());
    for _ in 0..30 {
        put_the_bike(&mut app, (x + 1.0, z));
        app.update();
    }
    let world = app.world_mut();
    let mut clients = world.query::<(&client::Client, &Passenger, &GoesTo, Has<Travels>)>();
    let (_, who, to, is_honest) = clients.single(world).unwrap();
    assert!(who.is_urgent() && is_honest, "{who:?}");
    let entrance = world.resource::<Places>().0.emergency((x + 1.0, z)).map(Vec2::from);
    assert_eq!(Some(to.0), entrance);
}
