use super::*;
use crate::riding::{Handling, TOP_SPEED};

fn tariffs() -> Tariffs {
    Tariffs::shipped().expect("shipped tariffs are valid")
}

#[test]
fn the_exact_price_is_enough() {
    let tariffs = tariffs();
    let price = Item::Umbrella.price(&tariffs.shop);
    let mut wallet = Wallet { cash: price, mobile: 0 };
    let mut kit = Kit::default();
    assert_eq!(
        buy(Item::Umbrella, Pays::Both, &mut kit, &mut wallet, &tariffs),
        Ok(Outcome { paid: price, delay: tariffs.time.shop_visit, ..Outcome::default() })
    );
    assert_eq!(wallet, Wallet { cash: 0, mobile: 0 });
    assert!(kit.has(Item::Umbrella));
}

#[test]
fn one_fcfa_less_is_refused() {
    let tariffs = tariffs();
    let price = Item::Umbrella.price(&tariffs.shop);
    let mut wallet = Wallet { cash: price - 1, mobile: 0 };
    let mut kit = Kit::default();
    assert_eq!(
        buy(Item::Umbrella, Pays::Both, &mut kit, &mut wallet, &tariffs),
        Err(Refusal::NotEnoughMoney)
    );
}

#[test]
fn a_refusal_changes_nothing() {
    let tariffs = tariffs();
    let price = Item::Umbrella.price(&tariffs.shop);
    let wallet = Wallet { cash: price - 1, mobile: 0 };
    let mut refused_wallet = wallet;
    let mut kit = Kit::default();
    assert!(buy(Item::Umbrella, Pays::Both, &mut kit, &mut refused_wallet, &tariffs).is_err());
    assert_eq!(refused_wallet, wallet);
    assert_eq!(kit, Kit::default());
}

#[test]
fn buying_one_object_does_not_fit_the_others() {
    let tariffs = tariffs();
    for item in Item::ALL {
        let mut kit = Kit::default();
        let price = item.price(&tariffs.shop);
        let mut wallet = Wallet { cash: price, mobile: 0 };
        assert!(buy(item, Pays::Both, &mut kit, &mut wallet, &tariffs).is_ok());
        for other in Item::ALL {
            assert_eq!(kit.has(other), other == item);
        }
    }
}

#[test]
fn a_second_umbrella_is_refused_and_costs_nothing() {
    let tariffs = tariffs();
    let price = Item::Umbrella.price(&tariffs.shop);
    let mut wallet = Wallet { cash: price, mobile: 0 };
    let mut kit = Kit::default();
    assert!(buy(Item::Umbrella, Pays::Both, &mut kit, &mut wallet, &tariffs).is_ok());
    assert_eq!(
        buy(Item::Umbrella, Pays::Both, &mut kit, &mut wallet, &tariffs),
        Err(Refusal::AlreadyFitted)
    );
    assert_eq!(wallet, Wallet { cash: 0, mobile: 0 });
    assert!(kit.has(Item::Umbrella));
}

#[test]
fn already_fitted_wins_over_not_enough_money() {
    let tariffs = tariffs();
    let mut kit = Kit::default().with(Item::Padlock);
    let mut wallet = Wallet::default();
    assert_eq!(
        buy(Item::Padlock, Pays::Both, &mut kit, &mut wallet, &tariffs),
        Err(Refusal::AlreadyFitted)
    );
}

#[test]
fn mobile_money_alone_can_pay() {
    let tariffs = tariffs();
    let price = Item::Finish.price(&tariffs.shop);
    let mut wallet = Wallet { cash: 0, mobile: price };
    let mut kit = Kit::default();
    assert!(buy(Item::Finish, Pays::Both, &mut kit, &mut wallet, &tariffs).is_ok());
    assert_eq!(wallet, Wallet { cash: 0, mobile: 0 });
}

#[test]
fn cash_and_mobile_money_together_can_pay() {
    let tariffs = tariffs();
    let price = Item::Padlock.price(&tariffs.shop);
    let mut wallet = Wallet { cash: price / 2, mobile: price - price / 2 };
    let mut kit = Kit::default();
    assert!(buy(Item::Padlock, Pays::Both, &mut kit, &mut wallet, &tariffs).is_ok());
    assert_eq!(wallet, Wallet { cash: 0, mobile: 0 });
}

#[test]
fn only_an_umbrella_opens_and_only_in_the_rain() {
    let umbrella = Kit::default().with(Item::Umbrella);
    let others = Kit::default().with(Item::Padlock).with(Item::Finish);
    assert!(umbrella.shelters_from(Weather::Rain) && !others.shelters_from(Weather::Rain));
    assert_eq!(others.grip(Weather::Rain), 1.0);
    for weather in [Weather::Dry, Weather::StrongSun] {
        assert!(!umbrella.shelters_from(weather), "{weather:?}");
        assert_eq!(umbrella.grip(weather), 1.0, "{weather:?}");
    }
}

#[test]
fn an_open_umbrella_widens_the_turns_of_a_fast_bike_only() {
    let bare = Handling::PLAYER;
    let open = bare.with_grip(Kit::default().with(Item::Umbrella).grip(Weather::Rain));
    assert!(open.turn_rate(TOP_SPEED, 1.0) < 0.8 * bare.turn_rate(TOP_SPEED, 1.0));
    assert_eq!(open.turn_rate(3.0, 1.0), bare.turn_rate(3.0, 1.0));
}

#[test]
fn a_driver_who_pays_in_cash_keeps_his_mobile_money() {
    let tariffs = tariffs();
    let price = Item::Umbrella.price(&tariffs.shop);
    let mut kit = Kit::default();
    let mut wallet = Wallet { cash: price - 1, mobile: price };
    let refused = buy(Item::Umbrella, Pays::Cash, &mut kit, &mut wallet, &tariffs);
    assert_eq!(refused, Err(Refusal::NotEnoughMoney));
    assert!(buy(Item::Umbrella, Pays::Phone, &mut kit, &mut wallet, &tariffs).is_ok());
    assert_eq!(wallet, Wallet { cash: price - 1, mobile: 0 });
}

#[test]
fn every_item_has_its_tariff_price() {
    let tariffs = tariffs();
    assert_eq!(Item::Umbrella.price(&tariffs.shop), tariffs.shop.umbrella);
    assert_eq!(Item::Padlock.price(&tariffs.shop), tariffs.shop.padlock);
    assert_eq!(Item::Finish.price(&tariffs.shop), tariffs.shop.finish);
}

#[test]
fn the_other_bikes_have_their_tariff_prices() {
    let tariffs = tariffs();
    assert_eq!(Item::Scooter.price(&tariffs.shop), tariffs.shop.scooter);
    assert_eq!(Item::TrailBike.price(&tariffs.shop), tariffs.shop.trail_bike);
    assert_eq!(Item::Giant.price(&tariffs.shop), tariffs.shop.giant);
    assert_eq!(Item::Keke.price(&tariffs.shop), tariffs.shop.keke);
}

#[test]
fn a_roof_keeps_the_rain_away_and_no_umbrella_opens_under_it() {
    for kit in [Kit::default(), Kit::default().with(Item::Umbrella)] {
        let keke = kit.with(Item::Keke);
        assert!(keke.shelters_from(Weather::Rain) && !keke.shelters_from(Weather::Dry));
        assert!(!keke.opens_the_umbrella(Weather::Rain));
        assert_eq!(keke.grip(Weather::Rain), 1.0, "the wind has no umbrella to pull on");
    }
}

#[test]
fn the_driver_swaps_only_a_bike_that_he_bought() {
    assert_eq!(Kit::default().swapped(Item::TrailBike), None);
    assert_eq!(Kit::default().with(Item::Umbrella).swapped(Item::Umbrella), None);
    let new = Kit::default().with(Item::Umbrella).with(Item::TrailBike);
    assert_eq!(new.rides(), BikeKind::Trail);
    let taxi = new.swapped(Item::TrailBike).expect("he has two bikes");
    assert_eq!((taxi.rides(), taxi.has(Item::Umbrella)), (BikeKind::Taxi, true));
    assert_eq!(taxi.swapped(Item::TrailBike), Some(new));
    assert_eq!(new.swapped(Item::Scooter), None);
}

#[test]
fn a_driver_with_three_bikes_takes_the_one_that_he_looks_at() {
    let all = Kit::default().with(Item::TrailBike).with(Item::Scooter);
    assert_eq!(all.rides(), BikeKind::Scooter);
    let takes = |kit: Kit, item| kit.swapped(item).expect("he has it");
    let trail = takes(all, Item::TrailBike);
    assert_eq!(trail.rides(), BikeKind::Trail);
    assert_eq!(takes(trail, Item::TrailBike).rides(), BikeKind::Taxi);
    assert_eq!(takes(trail, Item::Scooter), all);
}

#[test]
fn the_cargo_tricycle_has_its_tariff_price_and_no_roof() {
    let tariffs = tariffs();
    assert_eq!(Item::Cargo.price(&tariffs.shop), tariffs.shop.cargo);
    let kit = Kit::default().with(Item::Umbrella).with(Item::Cargo);
    assert_eq!(kit.rides(), BikeKind::Cargo);
    assert!(kit.opens_the_umbrella(Weather::Rain), "the driver needs it there");
}
