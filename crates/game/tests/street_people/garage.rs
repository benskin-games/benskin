//! The mechanic of a repair shop away from the main street, whose front may look any way.

use std::time::Instant;

use benskin::{busy::Paid, ground::Town, street_people::Worker};
use benskin_sim::{
    map::BuildingKind,
    parts::{Broken, Part},
};
use bevy::prelude::*;

use super::{
    LONGEST_LOAD,
    errands::{is_shown, place_of, set_damage},
    put_the_bike, town, wait,
};

#[test]
fn the_mechanic_of_a_shop_that_is_turned_comes_and_goes_back() {
    let mut app = town(12.0, Vec2::ZERO);
    let buildings = app.world().resource::<Town>().0.buildings();
    let shop = buildings
        .into_iter()
        .filter(|it| it.kind == BuildingKind::RepairShop)
        .find(|it| it.towards.0.abs() > 0.3 && it.towards.1.abs() > 0.3)
        .expect("a shop beside a street that is not straight along x or z");
    let bike = Vec2::from(shop.area.middle()) + Vec2::from(shop.towards) * 7.0;
    put_the_bike(&mut app, bike);
    set_damage(&mut app, Broken::default().with(Part::Wheel));
    let start = Instant::now();
    while !is_shown(&mut app, Worker::Mechanic) {
        assert!(start.elapsed() < LONGEST_LOAD, "the mechanic never came");
        app.update();
    }
    let home = place_of(&mut app, Worker::Mechanic).expect("at work");
    let ahead = (home - Vec2::from(shop.area.middle())).dot(Vec2::from(shop.towards));
    assert!((2.0..3.5).contains(&ahead), "he stands {ahead} m before the middle of the shop");

    set_damage(&mut app, Broken::default());
    app.world_mut().write_message(Paid);
    wait(&mut app, 6.0);
    let there = place_of(&mut app, Worker::Mechanic).expect("at work").distance(bike);
    assert!((0.5..1.3).contains(&there), "he kneels {there} m from the bike");
    wait(&mut app, 12.0);
    let back = place_of(&mut app, Worker::Mechanic).expect("at work").distance(home);
    assert!(back < 0.1, "he stays {back} m from his place");
}
