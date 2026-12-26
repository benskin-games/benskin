//! Rain, sun and the umbrella.

use super::*;

#[test]
fn reading_the_clues_wins_in_every_weather() {
    let tariffs = Tariffs::shipped().unwrap();
    for weather in WEATHERS {
        let reader = average_net_in(weather, Rider::ReadsClues, &tariffs, DAYS);
        for rider in [Rider::AlwaysStops, Rider::AlwaysNegotiates, Rider::AlwaysFlees] {
            let net = average_net_in(weather, rider, &tariffs, DAYS);
            assert!(net < reader, "{weather:?}: {rider:?} earns {net}, the reader {reader}");
        }
    }
}

#[test]
fn every_weather_can_be_won_with_and_without_an_umbrella() {
    let tariffs = Tariffs::shipped().unwrap();
    for weather in WEATHERS {
        for driver in [Rider::ReadsClues.into(), with_an_umbrella()] {
            let net = average_net_in(weather, driver, &tariffs, DAYS);
            assert!(net > 0, "{weather:?}: {driver:?} earns {net}");
        }
    }
}

#[test]
fn an_umbrella_earns_more_in_the_sun_and_in_the_rain() {
    let tariffs = Tariffs::shipped().unwrap();
    for weather in [Weather::StrongSun, Weather::Rain] {
        let bare = average_net_in(weather, Rider::ReadsClues, &tariffs, DAYS);
        let sheltered = average_net_in(weather, with_an_umbrella(), &tariffs, DAYS);
        assert!(sheltered > bare, "{weather:?}: {sheltered} with, {bare} without");
    }
}

#[test]
fn a_refusal_takes_time_and_brings_no_ride_unless_there_is_shelter() {
    let mut tariffs = Tariffs::shipped().unwrap();
    tariffs.time.refusal = tariffs.time.day;
    let sky = Sky::always(Weather::StrongSun);
    let lost_days = |driver: Driver| {
        (0..100).filter(|&seed| play_under(&sky, driver, &tariffs, seed).rides == 0).count()
    };
    assert!(lost_days(Rider::ReadsClues.into()) > 0);
    assert_eq!(lost_days(with_an_umbrella()), 0);
}

#[test]
fn shelter_keeps_clients_patient_even_when_a_refusal_takes_no_time() {
    let mut tariffs = Tariffs::shipped().unwrap();
    tariffs.time.refusal = 0;
    for weather in [Weather::StrongSun, Weather::Rain] {
        let bare = average_net_in(weather, Rider::ReadsClues, &tariffs, DAYS);
        let sheltered = average_net_in(weather, with_an_umbrella(), &tariffs, DAYS);
        assert!(sheltered > bare, "{weather:?}: {sheltered} with, {bare} without");
    }
}

#[test]
fn rain_makes_the_road_rougher_even_with_an_umbrella() {
    let mut tariffs = Tariffs::shipped().unwrap();
    tariffs.time.saved_by_rain = 0;
    // Clients pay more in the rain, which hides the road here.
    tariffs.income.variation.rain = 0.0;
    let dry = average_net_in(Weather::Dry, with_an_umbrella(), &tariffs, DAYS);
    let rain = average_net_in(Weather::Rain, with_an_umbrella(), &tariffs, DAYS);
    assert!(rain < dry, "{rain} in the rain, {dry} on a dry day");
}

#[test]
fn an_umbrella_changes_nothing_on_a_dry_day() {
    let tariffs = Tariffs::shipped().unwrap();
    let sky = Sky::always(Weather::Dry);
    for seed in 0..100 {
        let bare = play_under(&sky, Rider::ReadsClues, &tariffs, seed);
        let sheltered = play_under(&sky, with_an_umbrella(), &tariffs, seed);
        assert_eq!((sheltered.rides, sheltered.net), (bare.rides, bare.net));
    }
}
