//! Who loses the parked bike, and what each protection is worth.

use super::*;

const RUNS: u64 = 150;

/// What a day brings on average, and how many bikes are stolen in 1,000 days.
fn over(days: u32, habit: Habit, buys: Option<Item>) -> (i64, i64) {
    let tariffs = Tariffs::shipped().unwrap();
    let driver = Driver { habit, buys, ..Rider::ReadsClues.into() };
    let reports: Vec<_> =
        (0..RUNS).flat_map(|run| play_in_a_row(driver, &tariffs, run * 1_000, days)).collect();
    let count = reports.len() as i64;
    let stolen: i64 = reports.iter().map(|day| i64::from(day.stolen)).sum();
    (reports.iter().map(|day| day.net).sum::<i64>() / count, stolen * 1_000 / count)
}

const CAREFUL: Habit = Habit { parks: Parks::Anywhere, looks_back: true, buys_back: true };
const CARELESS: Habit = Habit { looks_back: false, ..CAREFUL };

#[test]
fn a_careful_driver_rarely_loses_the_bike_and_a_careless_one_does() {
    let ((careful, few), (careless, many)) = (over(60, CAREFUL, None), over(60, CARELESS, None));
    assert!(few < 10, "{few} in 1,000 days");
    assert!((20..100).contains(&many), "{many} in 1,000 days");
    assert!(careful > careless);
}

#[test]
fn a_padlock_pays_for_a_careless_driver_who_keeps_it_and_not_for_a_careful_one() {
    let lock = Some(Item::Padlock);
    assert!(over(60, CARELESS, lock).0 > over(60, CARELESS, None).0);
    assert!(over(5, CARELESS, lock).0 < over(5, CARELESS, None).0);
    assert!(over(60, CAREFUL, lock).0 < over(60, CAREFUL, None).0);
}

/// Each protection costs a careful driver more than it saves.
#[test]
fn no_protection_wins_every_time() {
    let nothing = over(60, CAREFUL, None).0;
    for parks in [Parks::WithAGuard, Parks::BesideColleagues] {
        let every_time = over(60, Habit { parks, ..CAREFUL }, None).0;
        assert!(every_time < nothing, "{parks:?}: {every_time}, nothing: {nothing}");
    }
}

#[test]
fn colleagues_are_worth_their_time_to_a_careless_driver() {
    let beside = Habit { parks: Parks::BesideColleagues, ..CARELESS };
    let ((net, stolen), (alone, _)) = (over(60, beside, None), over(60, CARELESS, None));
    assert!(net > alone, "{net}, {alone} anywhere");
    assert_eq!(stolen, 0);
}

#[test]
fn protection_in_the_dark_only_beats_nothing_and_beats_every_time() {
    let with = |parks| over(60, Habit { parks, ..CARELESS }, None).0;
    let reads = with(Parks::ReadsThePlace);
    assert!(reads > with(Parks::Anywhere) && reads > with(Parks::WithAGuard), "{reads}");
}

#[test]
fn a_careless_driver_still_earns_money() {
    let (net, _) = over(60, CARELESS, None);
    assert!(net > 0, "{net}");
}

#[test]
fn buying_the_bike_back_pays_in_the_long_run_only() {
    let keeps = Habit { buys_back: false, ..CAREFUL };
    let tariffs = Tariffs::shipped().unwrap();
    let after_a_theft = |habit, days| -> i64 {
        let loan = Loan::OldBike { waits: Kit::default() };
        let driver = Driver { habit, loan, ..Rider::ReadsClues.into() };
        (0..RUNS)
            .flat_map(|run| play_in_a_row(driver, &tariffs, run * 1_000, days))
            .map(|day| day.net)
            .sum()
    };
    assert!(after_a_theft(CAREFUL, 10) < after_a_theft(keeps, 10));
    assert!(after_a_theft(CAREFUL, 60) > after_a_theft(keeps, 60));
}
