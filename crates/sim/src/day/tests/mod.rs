use super::*;
use crate::{checkpoint::Response, comfort::Mood, weather::Weather};

mod drinks;
mod looks;
mod money;
mod moving;
mod others;
mod poles;
mod second;
mod shortcuts;
mod strangers;
mod theft;
mod weather;

mod nights;

/// Everyone who does the same at each check.
const REFLEXES: [Rider; 4] =
    [Rider::AlwaysStops, Rider::AlwaysNegotiates, Rider::AlwaysFlees, Rider::AlwaysTurnsOff];

#[test]
fn same_seed_gives_the_same_day() {
    let tariffs = Tariffs::shipped().unwrap();
    assert_eq!(play(Rider::ReadsClues, &tariffs, 7), play(Rider::ReadsClues, &tariffs, 7));
}

#[test]
fn no_fixed_reflex_beats_reading_the_clues() {
    let tariffs = Tariffs::shipped().unwrap();
    let reader = average_net(Rider::ReadsClues, &tariffs, 5_000);
    for rider in REFLEXES {
        let net = average_net(rider, &tariffs, 5_000);
        assert!(net < reader, "{rider:?} earns {net}, reading the clues earns {reader}");
    }
}

#[test]
fn no_fixed_reflex_earns_more_than_85_percent_of_reading_the_clues() {
    let tariffs = Tariffs::shipped().unwrap();
    let reader = average_net(Rider::ReadsClues, &tariffs, 5_000);
    assert!(reader > 0, "reading the clues must earn something, earns {reader}");
    for rider in REFLEXES {
        let net = average_net(rider, &tariffs, 5_000);
        assert!(
            net * 100 <= reader * 85,
            "{rider:?} earns {net}, more than 85% of {reader} (reading the clues)"
        );
    }
}

/// The second officer on the way around is what keeps this true.
#[test]
fn turning_off_every_time_earns_less_than_reading_the_clues_at_the_check() {
    let tariffs = Tariffs::shipped().unwrap();
    let [turns_off, reader] =
        [Rider::TurnsOffThenReads, Rider::ReadsClues].map(|it| average_net(it, &tariffs, 5_000));
    assert!(0 < turns_off && turns_off < reader, "{turns_off}, reading earns {reader}");
}

#[test]
fn the_way_around_a_check_costs_money_through_its_time_and_its_bad_road() {
    let tariffs = Tariffs::shipped().unwrap();
    let mut free = tariffs.clone();
    free.time.detour = 0;
    let [net, without_time] =
        [&tariffs, &free].map(|it| average_net(Rider::AlwaysTurnsOff, it, 5_000));
    assert!(net < without_time, "{net}, {without_time} with a detour that takes no time");
    let mut rng = Rng::with_seed(7);
    let mut happy = |turned_off| {
        (0..5_000)
            .filter(|_| {
                let broken = Broken::default();
                on_arrival(&mut rng, Weather::Dry, false, broken, turned_off, false, 1).mood()
                    == Mood::Calm
            })
            .count()
    };
    let (around, straight) = (happy(true), happy(false));
    assert!(around * 10 < straight * 9, "{around} happy clients, {straight} without a detour");
}

/// The net of the clue reader on a day that starts with these parts broken.
fn net_with(broken: Broken, repairs_at_once: bool) -> i64 {
    let tariffs = Tariffs::shipped().unwrap();
    let driver = Driver { broken, repairs_at_once, ..Rider::ReadsClues.into() };
    average_net(driver, &tariffs, 5_000)
}

#[test]
fn a_broken_bike_does_not_ruin_the_day() {
    for part in Part::ALL {
        for repairs_at_once in [true, false] {
            let net = net_with(Broken::default().with(part), repairs_at_once);
            assert!(net > 0, "{part:?} broken, repairs at once: {repairs_at_once}, net {net}");
        }
    }
}

#[test]
fn two_broken_parts_do_not_ruin_the_day() {
    for first in Part::ALL {
        for second in Part::ALL.into_iter().filter(|&part| part != first) {
            let net = net_with(Broken::default().with(first).with(second), true);
            assert!(net > 0, "{first:?} and {second:?} broken, net {net}");
        }
    }
}

#[test]
fn repairing_at_once_beats_waiting_for_the_evening() {
    let wreck = Broken::default().with(Part::Mudguard).with(Part::Seat).with(Part::Mirror);
    let (at_once, evening) = (net_with(wreck, true), net_with(wreck, false));
    assert!(at_once > evening, "{at_once} at once, {evening} in the evening");
}

/// Even a bike with every part broken, and no repair before the evening, keeps earning.
#[test]
fn a_bike_with_every_part_broken_still_finishes_most_of_its_rides() {
    let tariffs = Tariffs::shipped().unwrap();
    let rides = |broken| -> u32 {
        let driver = Driver { broken, repairs_at_once: false, ..Rider::ReadsClues.into() };
        (0..500).map(|seed| play(driver, &tariffs, seed).rides).sum()
    };
    let (whole, wreck) = (rides(Broken::default()), rides(Broken::ALL));
    assert!(wreck < whole && wreck * 4 > whole * 3, "{wreck} rides, {whole} on a whole bike");
}

#[test]
fn each_part_that_clients_or_officers_notice_costs_more_than_its_repair() {
    let tariffs = Tariffs::shipped().unwrap();
    let whole = net_with(Broken::default(), false);
    let only_at_the_handlebar = [Part::Headlamp, Part::Wheel];
    for part in Part::ALL.into_iter().filter(|part| !only_at_the_handlebar.contains(part)) {
        let net = net_with(Broken::default().with(part), false);
        let price = part.price(&tariffs.repairs);
        assert!(net + price < whole, "{part:?}: {net} and {price}, {whole} on a whole bike");
    }
}

#[test]
fn riding_without_a_light_costs_money_in_the_rain_and_never_ruins_the_day() {
    let tariffs = Tariffs::shipped().unwrap();
    let careful = Driver::from(Rider::ReadsClues);
    let careless = Driver { forgets_the_light: true, ..careful };
    let nets = |weather| [careful, careless].map(|it| average_net_in(weather, it, &tariffs, DAYS));
    let [lit, unlit] = nets(Weather::Rain);
    assert!(0 < unlit && unlit * 10 < lit * 9, "{lit} with a light, {unlit} without");
    let [lit, unlit] = nets(Weather::Dry);
    assert_eq!(lit, unlit);
}

/// Only the last rides of the day are dark, so it costs little, and less than the repair.
#[test]
fn a_broken_headlamp_costs_something_at_night_and_does_not_ruin_the_day() {
    let whole = net_with(Broken::default(), false);
    let price = Part::Headlamp.price(&Tariffs::shipped().unwrap().repairs);
    let net = net_with(Broken::default().with(Part::Headlamp), false) + price;
    assert!(net < whole && net > whole / 2, "{net} before the repair, {whole} on a whole bike");
}

#[test]
fn a_careful_rider_can_pay_the_owner() {
    let tariffs = Tariffs::shipped().unwrap();
    let net = average_net(Rider::ReadsClues, &tariffs, 5_000);
    assert!(net > 0, "average net is {net}");
}

#[test]
fn the_reader_bargains_with_a_corrupt_officer() {
    let mut rng = Rng::with_seed(7);
    let draws = 10_000;
    let bargains = (0..draws)
        .filter(|_| {
            Rider::ReadsClues.at_checkpoint(Officer::Corrupt, true, &mut rng) == Response::Negotiate
        })
        .count();
    assert!(
        bargains * 100 > draws * 40,
        "{bargains} bargains in {draws} draws: the reader should bargain with a corrupt officer"
    );
}

#[test]
fn the_reader_is_wrong_one_time_in_five() {
    // An impostor is fled when the clues are read right, and stopped when they are not.
    let mut rng = Rng::with_seed(7);
    let draws = 10_000;
    let wrong = (0..draws)
        .filter(|_| {
            Rider::ReadsClues.at_checkpoint(Officer::Impostor, true, &mut rng) == Response::Stop
        })
        .count();
    assert!(
        (1_500..=2_500).contains(&wrong),
        "{wrong} stops at an impostor in {draws} draws, expected about one in five"
    );
}

const WEATHERS: [Weather; 3] = [Weather::Dry, Weather::StrongSun, Weather::Rain];
const DAYS: u32 = 5_000;

fn with_an_umbrella() -> Driver {
    Driver { kit: Kit::default().with(Item::Umbrella), ..Rider::ReadsClues.into() }
}
