//! The mechanic and the one who washes bikes, who come to the bike of the player and go back.

use std::time::Instant;

use benskin::{
    bike::Bike,
    busy::Paid,
    ground::Town,
    parts::{Damage, WORKSHOP},
    purse::Purse,
    soiled::Soiled,
    street_people::Worker,
    walking::{Going, Model, Shown},
    washing::Wash,
};
use benskin_sim::{
    clutter::{Clutter, clutter},
    dirt::Dirt,
    parts::{Broken, Part},
    soil::Soil,
    wallet::Wallet,
};
use bevy::prelude::*;

use super::{LONGEST_LOAD, put_the_bike, town, wait, workers};

#[test]
fn the_mechanic_comes_to_the_bike_after_a_repair_and_goes_back() {
    let mut app = town(12.0, WORKSHOP + Vec2::X * 6.5);
    set_damage(&mut app, Broken::default().with(Part::Wheel));
    let start = Instant::now();
    while !is_shown(&mut app, Worker::Mechanic) {
        assert!(start.elapsed() < LONGEST_LOAD, "the mechanic never came");
        app.update();
    }
    let home = place_of(&mut app, Worker::Mechanic).expect("at work");
    set_damage(&mut app, Broken::default());
    wait(&mut app, 2.0);
    assert!(
        place_of(&mut app, Worker::Mechanic).expect("at work").distance(home) < 0.01,
        "nobody paid him"
    );

    set_damage(&mut app, Broken::default().with(Part::Wheel));
    wait(&mut app, 0.1);
    set_damage(&mut app, Broken::default());
    app.world_mut().write_message(Paid);
    wait(&mut app, 6.0);
    let bike = WORKSHOP + Vec2::X * 6.5;
    let there = place_of(&mut app, Worker::Mechanic).expect("at work").distance(bike);
    assert!((0.5..1.3).contains(&there), "he kneels {there} m from the bike");

    put_the_bike(&mut app, bike + Vec2::X * 8.0);
    wait(&mut app, 6.0);
    assert!(
        place_of(&mut app, Worker::Mechanic).expect("at work").distance(home) < 0.1,
        "he stays away from his place"
    );
}

#[test]
fn who_washes_bikes_comes_after_the_player_paid_and_goes_back() {
    let mut app = town(12.0, Vec2::ZERO);
    let map = &app.world().resource::<Town>().0;
    let wash = clutter(map).into_iter().find(|it| it.kind == Clutter::Wash).expect("a washer");
    let bike = Vec2::from(wash.area.middle()) + Vec2::from(wash.towards) * 5.0;
    put_the_bike(&mut app, bike);
    app.insert_resource(Purse::with(Wallet { cash: 1_000, mobile: 0 }));
    let start = Instant::now();
    while !is_shown(&mut app, Worker::Washer) {
        assert!(start.elapsed() < LONGEST_LOAD, "nobody came to the water");
        app.update();
    }
    let home = place_of(&mut app, Worker::Washer).expect("at work");
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Soiled, With<Bike>>();
    bikes.single_mut(world).expect("one bike").0 = Dirt::of(Soil::RedClay, 0.9);
    wait(&mut app, 1.0);
    assert!(
        place_of(&mut app, Worker::Washer).expect("at work").distance(home) < 0.01,
        "nobody paid"
    );

    app.world_mut().write_message(Wash);
    wait(&mut app, 6.0);
    let there = place_of(&mut app, Worker::Washer).expect("at work").distance(bike);
    assert!((0.5..1.3).contains(&there), "he kneels {there} m from the bike");
    wait(&mut app, 12.0);
    assert!(
        place_of(&mut app, Worker::Washer).expect("at work").distance(home) < 0.1,
        "he stays at the bike"
    );
}

pub(super) fn set_damage(app: &mut App, broken: Broken) {
    let world = app.world_mut();
    world.query::<&mut Damage>().iter_mut(world).for_each(|mut damage| damage.0 = broken);
}

/// Where the only one of them near the player is.
pub(super) fn place_of(app: &mut App, who: Worker) -> Option<Vec2> {
    let all = workers(app);
    all.iter().find(|it| it.0 == who).map(|it| it.1.xz())
}

/// Whether their model is there.
pub(super) fn is_shown(app: &mut App, who: Worker) -> bool {
    let world = app.world_mut();
    let mut models = world.query_filtered::<(&Model, &ChildOf), With<Shown>>();
    let bodies: Vec<_> = models
        .iter(world)
        .filter(|(model, _)| **model == Model::Worker(who))
        .map(|(_, body)| body.parent())
        .collect();
    bodies.iter().any(|&body| world.entity(body).contains::<Going>())
}
