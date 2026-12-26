//! A pole that lies across the street, over many days in a row.

use super::*;

/// Days in a row of each run: a pole lies for some nights.
const DAYS_IN_A_ROW: u32 = 5_000;

fn days_of(rider: Rider, pole: FallenPole, first_seed: u64) -> Vec<DayReport> {
    let habit = Habit { buys_back: true, ..Habit::default() };
    let driver = Driver { pole, habit, ..rider.into() };
    play_in_a_row(driver, &Tariffs::shipped().unwrap(), first_seed, DAYS_IN_A_ROW)
}

fn mornings_after(pole: FallenPole) -> usize {
    days_of(Rider::ReadsClues, pole, 0).iter().filter(|day| day.closed.is_some()).count()
}

#[test]
fn whoever_pays_finds_the_street_open_more_often() {
    let [around, pays] = [FallenPole::GoesAround, FallenPole::Pays].map(mornings_after);
    assert!(around > 0);
    assert!(2 * pays < around, "closed on {pays} mornings for who pays, {around} for the others");
}

/// The price is worth it for a street that the player needs, and never the only right answer.
#[test]
fn neither_answer_to_a_fallen_pole_decides_the_day() {
    let earns = |pole| {
        let days = days_of(Rider::ReadsClues, pole, 0);
        days.iter().map(|day| day.net).sum::<i64>() / i64::from(DAYS_IN_A_ROW)
    };
    let [around, pays, lasts] =
        [FallenPole::GoesAround, FallenPole::Pays, FallenPole::PaysWhenItLasts].map(earns);
    let far = |other: i64| (around - other).abs() * 100 > around * 5;
    assert!(!far(pays) && !far(lasts), "around {around}, pays {pays}, when it lasts {lasts}");
}
