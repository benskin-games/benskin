use super::*;
use crate::{riding::TOP_SPEED, soil::Soil};

const STEP: f32 = 1.0 / 64.0;

/// The speed after ten seconds at full throttle.
fn gets_to(ride: Handling) -> f32 {
    (0..640).fold(0.0, |speed, _| ride.next_speed(speed, 1.0, STEP))
}

fn in_grass(kind: BikeKind) -> Handling {
    kind.tunes(Handling::PLAYER).through_grass(kind.feels_grass(1.0))
}

#[test]
fn every_kind_has_a_name_of_its_own() {
    for kind in BikeKind::ALL {
        assert_eq!(BikeKind::named(kind.name()), Some(kind));
    }
    assert_eq!(BikeKind::named("boat"), None);
}

#[test]
fn the_usual_bike_rides_as_before() {
    let taxi = BikeKind::default();
    assert_eq!(taxi.tunes(Handling::PLAYER), Handling::PLAYER);
    assert_eq!((taxi.feels_grass(0.7), taxi.bites(0.6)), (0.7, 0.6));
}

#[test]
fn the_trail_bike_wins_in_grass_and_loses_on_an_open_road() {
    let [taxi, trail, ..] = BikeKind::ALL.map(|kind| gets_to(in_grass(kind)));
    assert!(trail > 1.2 * taxi, "{trail} against {taxi} m/s in grass");
    let [taxi, trail, ..] = BikeKind::ALL.map(|kind| kind.tunes(Handling::PLAYER).top_speed);
    assert!(trail < taxi && trail > 2.0 * TOP_SPEED, "{trail} against {taxi} m/s");
}

#[test]
fn coarse_tyres_hold_better_on_wet_earth_and_never_better_than_on_dry_ground() {
    for soil in Soil::ALL {
        let wet = soil.grip(1.0);
        let bites = BikeKind::Trail.bites(wet);
        assert!(bites >= wet && bites <= DRY, "{soil:?}: {bites} against {wet}");
    }
    assert_eq!(BikeKind::Trail.bites(DRY), DRY);
}

#[test]
fn coarse_tyres_turn_wider_on_a_dry_road() {
    let [taxi, trail, ..] =
        BikeKind::ALL.map(|kind| kind.tunes(Handling::PLAYER).turn_rate(TOP_SPEED, 1.0));
    assert!(trail < taxi);
}

#[test]
fn the_scooter_wins_in_a_town_and_loses_everywhere_else() {
    let kinds = [BikeKind::Taxi, BikeKind::Scooter];
    let after = |seconds: u8, ride: Handling| {
        (0..64 * u32::from(seconds)).fold(0.0, |speed, _| ride.next_speed(speed, 1.0, STEP))
    };
    let [taxi, scooter] = kinds.map(|kind| kind.tunes(Handling::PLAYER));
    assert!(after(1, scooter) > after(1, taxi), "it leaves the lights first");
    assert!(after(20, scooter) < after(20, taxi), "it stays behind on an open road");
    assert!(scooter.top_speed > 1.8 * TOP_SPEED, "it keeps the pace of a town");
    assert!(scooter.next_steer(0.0, 1.0, STEP) > taxi.next_steer(0.0, 1.0, STEP));
    assert!(BikeKind::Scooter.feels_grass(0.3) > 1.3 * BikeKind::Taxi.feels_grass(0.3));
    assert_eq!(kinds.map(|kind| kind.feels_grass(1.0)), [1.0; 2], "nothing is thicker");
    let [taxi, scooter] = kinds.map(|kind| gets_to(in_grass(kind)));
    assert!(scooter > 1.0 && scooter <= taxi, "{scooter} against {taxi} m/s in grass");
}

#[test]
fn small_wheels_slip_first_on_wet_ground_but_never_lose_all_grip() {
    for soil in Soil::ALL {
        let wet = soil.grip(1.0);
        let bites = BikeKind::Scooter.bites(wet);
        assert!(bites <= wet && bites > 0.1, "{soil:?}: {bites} against {wet}");
    }
    assert_eq!(BikeKind::Scooter.bites(DRY), DRY);
}

#[test]
fn six_clients_fit_on_the_giant_three_on_the_tricycle_and_two_on_every_other_bike() {
    for (kind, seats) in BikeKind::ALL.into_iter().zip([2, 2, 2, 6, 3]) {
        let free = (0..=MOST_SEATS).filter(|&clients| kind.has_a_free_seat(clients)).count();
        assert_eq!(free, seats, "{kind:?}");
    }
}

#[test]
fn a_full_giant_brakes_as_a_full_taxi_at_worst_and_shakes_its_clients_a_little_more() {
    let giant = BikeKind::Giant;
    assert_eq!((giant.braking(1), giant.patience(1), giant.felt(2.0, 1)), (1.0, 1.0, 2.0));
    assert!(giant.braking(6) < giant.braking(2) && giant.braking(6) >= 0.6);
    assert!(giant.felt(2.0, 6) > giant.felt(2.0, 2) && giant.felt(2.0, 6) < 3.0);
    assert!(giant.patience(6) > BikeKind::Taxi.patience(2), "the seat is long enough");
}

#[test]
fn the_giant_keeps_the_pace_of_a_town_but_starts_slowly_and_turns_wide() {
    let [taxi, giant] = [BikeKind::Taxi, BikeKind::Giant].map(|kind| kind.tunes(Handling::PLAYER));
    assert!(giant.top_speed > 1.5 * TOP_SPEED && giant.top_speed < taxi.top_speed);
    assert!(giant.next_speed(0.0, 1.0, STEP) < taxi.next_speed(0.0, 1.0, STEP));
    assert!(giant.next_speed(0.0, 1.0, STEP) > 0.0);
    let turns = |ride: Handling| ride.turn_rate(TOP_SPEED / 3.0, 1.0);
    assert!(turns(giant) < 0.7 * turns(taxi), "{} and {}", turns(giant), turns(taxi));
}

#[test]
fn three_clients_on_the_tricycle_have_a_place_of_their_own() {
    let keke = BikeKind::Keke;
    assert_eq!((keke.patience(3), keke.felt(2.0, 3)), (1.0, 2.0));
    assert!(keke.braking(3) < 1.0 && keke.braking(3) > BikeKind::Taxi.braking(2));
    assert_eq!([1, 2, 3].map(|clients| keke.crowd(clients)), [1, 1, 1], "none is too many");
    assert_eq!(BikeKind::Giant.crowd(6), 6);
}

#[test]
fn the_tricycle_keeps_the_pace_of_a_town_and_is_the_slowest_on_an_open_road() {
    let speeds = BikeKind::ALL.map(|kind| kind.tunes(Handling::PLAYER).top_speed);
    let [.., keke] = speeds;
    assert!(speeds[..4].iter().all(|&speed| speed > keke), "{speeds:?}");
    assert!(keke > 1.3 * TOP_SPEED, "{keke} m/s");
}

#[test]
fn the_cargo_tricycle_is_the_slowest_and_takes_one_client_beside_the_load() {
    let speeds = BikeKind::ALL.map(|kind| kind.tunes(Handling::PLAYER).top_speed);
    let slowest = speeds.into_iter().fold(f32::MAX, f32::min);
    let cargo = BikeKind::Cargo.tunes(Handling::PLAYER);
    assert_eq!(cargo.top_speed, slowest, "{speeds:?}");
    assert!(cargo.top_speed > 1.2 * TOP_SPEED, "it keeps the pace of a town");
    assert!(cargo.next_speed(0.0, 1.0, STEP) > 0.0);
    assert!(BikeKind::Cargo.has_a_free_seat(0) && !BikeKind::Cargo.has_a_free_seat(1));
}

#[test]
fn only_a_box_takes_the_weight_and_the_jolts_off_a_load() {
    for kind in BikeKind::ALL {
        let shares = [kind.feels_loads(), kind.shakes_loads()];
        assert_eq!(shares.iter().all(|&share| share < 1.0), kind.has_a_box(), "{kind:?}");
        assert!(shares.iter().all(|&share| share > 0.0), "{kind:?}");
    }
}

#[test]
fn a_tricycle_never_leans_and_is_wider_than_a_bike() {
    for kind in BikeKind::ALL {
        assert_eq!(kind.balances(), kind.width() < 1.0, "{kind:?}");
    }
}
