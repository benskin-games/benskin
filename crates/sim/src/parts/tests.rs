use super::*;
use crate::{
    comfort::{Comfort, Mood},
    hazard::pothole_kick,
    riding::{ACCELERATION, turn_rate},
    weather::Weather,
};

/// A driver who holds 30% of the throttle.
const CAREFUL: f32 = 0.3 * TOP_SPEED;

fn tariffs() -> Tariffs {
    Tariffs::shipped().unwrap()
}

fn only(part: Part) -> Broken {
    Broken::default().with(part)
}

#[test]
fn the_driver_mends_the_small_parts_and_leaves_the_others_to_the_shop() {
    let mut broken = Broken::ALL;
    while let Some(part) = broken.by_hand() {
        broken = broken.without(part);
    }
    let left = [Part::Headlamp, Part::Wheel, Part::Engine, Part::Brakes, Part::Shocks];
    assert_eq!(broken.parts().collect::<Vec<_>>(), left);
}

#[test]
fn each_broken_part_changes_only_its_own_effect() {
    let effects = |bike: Broken| {
        [
            bike.sees_at_night(),
            bike.pull(TOP_SPEED),
            bike.top_speed(),
            bike.patience(),
            bike.checkpoint_chance(0.2, false),
            bike.pickup(),
            f32::from(u8::from(bike.chain_holds(0.1))),
            bike.braking(),
            bike.felt(1.0),
            bike.checkpoint_chance(0.2, true) - bike.checkpoint_chance(0.2, false),
        ]
    };
    let whole = effects(Broken::default());
    for (at, part) in Part::ALL.into_iter().enumerate() {
        for (effect, (now, before)) in effects(only(part)).iter().zip(whole).enumerate() {
            assert_eq!(*now != before, effect == at, "{part:?} and effect {effect}");
        }
    }
}

#[test]
fn two_broken_parts_work_at_the_same_time() {
    let bike = only(Part::Seat).with(Part::Mudguard);
    assert_eq!(bike.patience(), only(Part::Seat).patience());
    assert_eq!(bike.top_speed(), only(Part::Mudguard).top_speed());
    assert_eq!(bike.parts().collect::<Vec<_>>(), [Part::Mudguard, Part::Seat]);
}

/// Steering a little to the left holds a bent bike straight, at any speed.
#[test]
fn a_bike_with_every_part_broken_still_goes_where_the_driver_wants() {
    for speed in [2.0, CAREFUL, TOP_SPEED] {
        let pull = Broken::ALL.pull(speed);
        assert!(pull.abs() < 0.2, "{pull}");
        assert_eq!(turn_rate(speed, pull - pull), 0.0);
        assert!(turn_rate(speed, 1.0 + pull) > 0.0 && turn_rate(speed, -1.0 + pull) < 0.0);
    }
    assert!(Broken::ALL.top_speed() > 0.5);
}

#[test]
fn a_bent_wheel_does_not_turn_a_bike_that_stands_still() {
    assert_eq!(only(Part::Wheel).pull(0.0), 0.0);
}

#[test]
fn a_broken_headlamp_hides_holes_only_in_the_dark() {
    let bike = only(Part::Headlamp);
    assert_eq!((bike.holes_hit(false), Broken::default().holes_hit(true)), (1.0, 1.0));
    assert!(bike.holes_hit(true) > 1.5);
}

/// Night hides some clues, but never the road.
#[test]
fn without_a_headlamp_the_driver_still_sees_the_road_in_time_to_stop() {
    let to_stop = TOP_SPEED * TOP_SPEED / (2.0 * ACCELERATION);
    assert!(only(Part::Headlamp).sees_at_night() > 2.0 * to_stop);
}

#[test]
fn without_good_brakes_the_driver_still_stops_within_sight() {
    let to_stop = TOP_SPEED * TOP_SPEED / (2.0 * ACCELERATION * Broken::ALL.braking());
    assert!(Broken::ALL.sees_at_night() > to_stop);
}

#[test]
fn a_worn_chain_pulls_most_of_the_time() {
    let holds =
        |bike: Broken| (0..1_000u16).filter(|&it| bike.chain_holds(f32::from(it) / 100.0)).count();
    assert_eq!(holds(Broken::default()), 1_000);
    assert!((700..900).contains(&holds(only(Part::Chain))));
}

#[test]
fn a_torn_seat_never_loses_the_client_of_a_careful_driver() {
    for weather in [Weather::Dry, Weather::StrongSun, Weather::Rain] {
        let share = weather.patience(false) * Broken::ALL.patience();
        let mut client = Comfort::with_patience(share);
        (0..200).for_each(|_| client.jolt(Broken::ALL.felt(pothole_kick(CAREFUL))));
        assert_eq!(client.mood(), Mood::Calm, "{weather:?}");
    }
}

#[test]
fn a_visit_repairs_everything_that_the_wallet_can_pay() {
    let tariffs = tariffs();
    let all: i64 = Part::ALL.iter().map(|part| part.price(&tariffs.repairs)).sum();
    let (mut bike, mut wallet) = (Broken::ALL, Wallet { cash: all, mobile: 10 });
    let visit = bike.repair(Pays::Both, &mut wallet, &tariffs);
    let expected = Outcome { repair: all, delay: tariffs.time.repair, ..Outcome::default() };
    assert_eq!(visit, Some(expected));
    assert!(bike.is_empty());
    assert_eq!(wallet, Wallet { cash: 0, mobile: 10 });
}

#[test]
fn a_poor_driver_repairs_what_they_can_and_never_goes_into_debt() {
    let tariffs = tariffs();
    let price = Part::Mirror.price(&tariffs.repairs);
    let (mut bike, mut wallet) = (Broken::ALL, Wallet { cash: price, mobile: 0 });
    assert!(bike.repair(Pays::Both, &mut wallet, &tariffs).is_some());
    assert_eq!(wallet.total(), 0);
    assert!(!bike.has(Part::Mirror) && bike.parts().count() == Part::ALL.len() - 1);
    let before = bike;
    assert_eq!(bike.repair(Pays::Both, &mut wallet, &tariffs), None);
    assert_eq!((bike, wallet.total()), (before, 0));
}

#[test]
fn a_whole_bike_costs_nothing_to_repair() {
    let (mut bike, mut wallet) = (Broken::default(), Wallet { cash: 9_000, mobile: 0 });
    assert_eq!(bike.repair(Pays::Both, &mut wallet, &tariffs()), None);
    assert_eq!(bike.repair_overnight(&mut wallet, &tariffs()), 0);
    assert_eq!(wallet.total(), 9_000);
}

#[test]
fn the_night_repairs_everything_even_on_credit() {
    let (mut bike, mut wallet) = (Broken::ALL, Wallet::default());
    let price = bike.repair_overnight(&mut wallet, &tariffs());
    assert!(price > 0 && bike.is_empty());
    assert_eq!(wallet.total(), -price);
}
