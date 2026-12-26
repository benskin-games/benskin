//! Pays the crew that puts a fallen pole up again.

use benskin::{
    busy::Mend,
    fallen_poles::{FallenPoles, RaisePole, Stump, TornCable},
    knock::Knocked,
    on_foot::{ChangeSeat, OnFoot},
    parts::Damage,
    purse::Purse,
    runaway::Prices,
};
use benskin_sim::{
    parts::{Broken, Part},
    wallet::Wallet,
};
use bevy::prelude::*;

use super::{FAST, a_pole, along, count, leans, put, ride_into, simulation};

/// A pole lies, and the player waits on the bike this far from it, with this money.
fn beside_a_fallen_pole(away: f32, wallet: Wallet) -> App {
    let mut app = simulation();
    ride_into(&mut app, FAST, 150);
    let (pole, street) = a_pole();
    let world = app.world_mut();
    let mut knocked = world.query_filtered::<Entity, With<Knocked>>();
    let knocked: Vec<_> = knocked.iter(world).collect();
    knocked.into_iter().for_each(|it| _ = world.entity_mut(it).remove::<Knocked>());
    app.insert_resource(Purse::with(wallet));
    (0..60).for_each(|_| put(&mut app, pole - along(&street) * away, along(&street), 0.0));
    // The bike comes to rest.
    (0..60).for_each(|_| app.update());
    app
}

fn in_cash(cash: i64) -> Wallet {
    Wallet { cash, mobile: 0 }
}

fn price(app: &App) -> i64 {
    app.world().resource::<Prices>().0.poles.repair
}

fn cash(app: &App) -> i64 {
    app.world().resource::<Purse>().wallet().cash
}

/// The player asks for the repair as often as they like, and the crew has the time it needs.
fn ask_and_wait(app: &mut App) {
    for _ in 0..3 {
        app.world_mut().write_message(RaisePole);
        (0..5).for_each(|_| app.update());
    }
    let seconds = app.world().resource::<Prices>().0.time.raise_pole;
    (0..seconds * 64).for_each(|_| app.update());
}

#[test]
fn who_pays_sees_the_pole_go_up_and_pays_once() {
    let mut app = beside_a_fallen_pole(3.0, in_cash(5_000));
    app.world_mut().write_message(RaisePole);
    (0..200).for_each(|_| app.update());
    assert!((5.0..85.0).contains(&leans(&mut app)), "the crew pulls it up slowly");
    assert_eq!(count::<TornCable>(&mut app), 2, "the street opens once it stands");
    ask_and_wait(&mut app);
    assert_eq!(cash(&app), 5_000 - price(&app));
    assert!(leans(&mut app) < 0.1);
    assert_eq!((count::<TornCable>(&mut app), count::<Stump>(&mut app)), (0, 0));
    assert!(app.world().resource::<FallenPoles>().0.is_empty());
}

/// The driver gets off. These parts of the bike are broken, and no other.
fn get_off(app: &mut App, broken: Broken) {
    app.world_mut().write_message(ChangeSeat);
    (0..200).for_each(|_| app.update());
    assert_eq!(count::<OnFoot>(app), 1, "he stands beside the bike");
    let world = app.world_mut();
    world.query::<&mut Damage>().iter_mut(world).for_each(|mut it| it.0 = broken);
}

#[test]
fn a_driver_on_foot_pays_too() {
    let mut app = beside_a_fallen_pole(3.0, in_cash(5_000));
    get_off(&mut app, Broken::default());
    ask_and_wait(&mut app);
    assert_eq!(cash(&app), 5_000 - price(&app));
    assert!(leans(&mut app) < 0.1);
}

/// The key R asks for both at once.
#[test]
fn a_small_broken_part_goes_before_the_pole() {
    let mut app = beside_a_fallen_pole(3.0, in_cash(5_000));
    get_off(&mut app, Broken::default().with(Part::Mirror));
    let press = |app: &mut App| {
        app.world_mut().write_message(Mend);
        app.world_mut().write_message(RaisePole);
        let seconds = app.world().resource::<Prices>().0.time.mend;
        (0..(seconds + 1) * 64).for_each(|_| app.update());
        let world = app.world_mut();
        let mut bikes = world.query::<&Damage>();
        bikes.iter(world).any(|it| it.0.has(Part::Mirror))
    };
    assert!(!press(&mut app), "he mends the mirror");
    assert_eq!(cash(&app), 5_000, "the first press costs nothing");
    assert!(leans(&mut app) > 80.0);
    press(&mut app);
    assert_eq!(cash(&app), 5_000 - price(&app));
}

#[test]
fn the_phone_pays_what_the_cash_does_not() {
    let price = price(&simulation());
    let mut app = beside_a_fallen_pole(3.0, Wallet { cash: 300, mobile: price });
    ask_and_wait(&mut app);
    let wallet = app.world().resource::<Purse>().wallet();
    assert_eq!((wallet.cash, wallet.mobile), (0, 300));
    assert!(leans(&mut app) < 0.1);
}

#[test]
fn nobody_pays_from_far_away_or_without_the_money() {
    let price = price(&simulation());
    for (away, money) in [(30.0, 5_000), (3.0, price - 1), (3.0, -500)] {
        let mut app = beside_a_fallen_pole(away, in_cash(money));
        ask_and_wait(&mut app);
        assert_eq!(cash(&app), money);
        assert!(leans(&mut app) > 80.0, "it stands for {money} FCFA at {away} m");
    }
}
