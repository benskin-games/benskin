//! Shortcuts through strangers' yards, over many days in a row.

use super::*;

/// Days in a row of each run. The owners remember the driver from one day to the next.
const DAYS_IN_A_ROW: u32 = 5_000;

fn days_of(rider: Rider, shortcuts: Shortcuts, first_seed: u64) -> Vec<DayReport> {
    let driver = Driver { shortcuts, ..rider.into() };
    play_in_a_row(driver, &Tariffs::shipped().unwrap(), first_seed, DAYS_IN_A_ROW)
}

/// What each driver earns a day: never, always, and with an ear for the owner's warning.
fn earn(rider: Rider, first_seed: u64) -> [i64; 3] {
    [Shortcuts::Never, Shortcuts::Always, Shortcuts::HeedsTheWarning].map(|shortcuts| {
        let days = days_of(rider, shortcuts, first_seed);
        days.iter().map(|day| day.net).sum::<i64>() / i64::from(DAYS_IN_A_ROW)
    })
}

#[test]
fn neither_the_road_nor_the_shortcuts_always_win() {
    for first_seed in [0, 100_000, 200_000] {
        for rider in [Rider::ReadsClues, Rider::AlwaysStops] {
            let [never, always, heeds] = earn(rider, first_seed);
            assert!(never < heeds, "{rider:?}: never {never}, heeds the warning {heeds}");
            assert!(always < heeds, "{rider:?}: always {always}, heeds the warning {heeds}");
        }
    }
}

#[test]
fn an_owner_never_closes_the_way_for_a_driver_who_heeds_the_warning() {
    let closed = |shortcuts| {
        let days = days_of(Rider::ReadsClues, shortcuts, 0);
        days.iter().filter(|day| day.owners.iter().any(|it| it.barrier().is_some())).count()
    };
    assert_eq!(closed(Shortcuts::HeedsTheWarning), 0);
    assert!(closed(Shortcuts::Always) > DAYS_IN_A_ROW as usize / 10);
}

/// The road stays what it was: these drivers earn the same as before there were shortcuts.
#[test]
fn a_driver_who_stays_on_the_road_never_meets_an_owner() {
    let days = days_of(Rider::ReadsClues, Shortcuts::Never, 0);
    assert!(days.iter().all(|day| day.owners == Driver::from(Rider::ReadsClues).owners));
}
