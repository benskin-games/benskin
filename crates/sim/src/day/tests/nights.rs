//! Where the bike sleeps, over many nights.

use crate::{
    day::{Driver, Habit, Rider, Sleeps, average_net_in_a_row, play, play_in_a_row},
    tariffs::Tariffs,
};

fn tariffs() -> Tariffs {
    Tariffs::shipped().expect("shipped tariffs are valid")
}

fn driver(sleeps: Sleeps) -> Driver {
    let habit = Habit { buys_back: true, ..Habit::default() };
    Driver { habit, sleeps: Some(sleeps), ..Rider::ReadsClues.into() }
}

#[test]
fn a_driver_who_reads_the_place_earns_more_than_one_who_always_does_the_same() {
    let tariffs = tariffs();
    let net = |sleeps| average_net_in_a_row(driver(sleeps), &tariffs, 100, 30);
    let reads = net(Sleeps::ReadsThePlace);
    for sleeps in [Sleeps::Anywhere, Sleeps::WithAGuard, Sleeps::AtHome] {
        assert!(reads > net(sleeps), "{sleeps:?} earns more than {reads}");
    }
}

#[test]
fn bikes_disappear_in_the_street_and_never_at_home() {
    let tariffs = tariffs();
    let by_day: u32 = (0..300).map(|seed| play(Rider::ReadsClues, &tariffs, seed).stolen).sum();
    let stolen =
        |sleeps| -> u32 { (0..300).map(|seed| play(driver(sleeps), &tariffs, seed).stolen).sum() };
    assert!(stolen(Sleeps::AtHome) <= by_day);
    assert!(stolen(Sleeps::Anywhere) > by_day + 5);
}

#[test]
fn the_old_bike_waits_the_next_morning_after_a_theft() {
    let mut always = driver(Sleeps::Anywhere);
    always.habit.buys_back = false;
    let days = play_in_a_row(always, &tariffs(), 0, 100);
    let robbed = days.iter().position(|day| day.stolen > 0);
    assert!(robbed.is_some_and(|day| days[day..].iter().all(|day| day.loan.is_old())));
}
