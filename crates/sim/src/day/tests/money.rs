//! What a rider buys, and the money that stays from one day to the next.

use super::*;

#[test]
fn no_object_pays_for_itself_on_the_day_it_is_bought() {
    let tariffs = Tariffs::shipped().unwrap();
    let bare = average_net(Rider::ReadsClues, &tariffs, DAYS);
    for item in Item::ALL {
        let buyer = Driver { buys: Some(item), ..Rider::ReadsClues.into() };
        let net = average_net(buyer, &tariffs, DAYS);
        assert!(net <= bare, "{item:?}: the buyer earns {net}, the others {bare}");
    }
}

/// A hundred dry days with a padlock at `price`: rides, and evenings with the padlock.
fn days_with_a_padlock_at(price: i64, buys: Option<Item>) -> (u32, usize) {
    let mut tariffs = Tariffs::shipped().unwrap();
    tariffs.shop.padlock = price;
    let driver = Driver { buys, ..Rider::ReadsClues.into() };
    let sky = Sky::always(Weather::Dry);
    let days: Vec<_> = (0..100).map(|seed| play_under(&sky, driver, &tariffs, seed)).collect();
    let fitted = days.iter().filter(|day| day.kit.has(Item::Padlock)).count();
    (days.iter().map(|day| day.rides).sum(), fitted)
}

#[test]
fn a_purchase_takes_time_and_stays_on_the_bike() {
    let (rides, _) = days_with_a_padlock_at(1, None);
    let (rides_of_buyers, fitted) = days_with_a_padlock_at(1, Some(Item::Padlock));
    assert!(rides_of_buyers < rides, "{rides_of_buyers} rides with a purchase, {rides} without");
    assert!(fitted > 90, "only {fitted} evenings with the padlock");
}

#[test]
fn an_object_that_is_too_expensive_costs_no_time() {
    let never = days_with_a_padlock_at(i64::MAX, None);
    assert_eq!(days_with_a_padlock_at(i64::MAX, Some(Item::Padlock)), never);
}

fn umbrella_buyer() -> Driver {
    Driver { buys: Some(Item::Umbrella), ..Rider::ReadsClues.into() }
}

#[test]
fn a_purchase_is_still_on_the_bike_the_next_day() {
    let tariffs = Tariffs::shipped().unwrap();
    let reports = play_in_a_row(umbrella_buyer(), &tariffs, 0, 60);
    let bought = reports.iter().position(|day| day.kit.has(Item::Umbrella)).unwrap();
    assert!(reports[bought..].iter().all(|day| day.kit.has(Item::Umbrella)));

    let (evening, next, seed) = (reports[bought], reports[bought + 1], bought as u64 + 1);
    let Driver { kit, .. } = with_an_umbrella();
    let owner = Driver {
        kit,
        wallet: evening.wallet,
        broken: evening.broken,
        respect: evening.respect,
        closed: evening.closed,
        is_wanted: evening.is_wanted,
        ..umbrella_buyer()
    };
    assert_eq!(next, play(owner, &tariffs, seed), "paid for it again");
}

#[test]
fn an_umbrella_pays_for_itself_in_two_months_but_not_in_a_week() {
    let tariffs = Tariffs::shipped().unwrap();
    let earned = |driver: Driver, days: u32| -> i64 {
        (0..200)
            .flat_map(|run| play_in_a_row(driver, &tariffs, run * 1_000, days))
            .map(|day| day.net)
            .sum()
    };
    let bare = Driver::from(Rider::ReadsClues);
    assert!(earned(umbrella_buyer(), 7) < earned(bare, 7));
    assert!(earned(umbrella_buyer(), 60) > earned(bare, 60));
}

/// Checks each day of a run against the evening before it, and returns the last wallet.
fn wallet_after_sixty_linked_days(tariffs: &Tariffs) -> Wallet {
    let mut driver = Driver::from(Rider::ReadsClues);
    let reports = play_in_a_row(driver, tariffs, 0, 60);
    assert_eq!(reports.len(), 60);
    for (report, seed) in reports.into_iter().zip(0..) {
        assert_eq!(report, play(driver, tariffs, seed));
        assert_eq!(report.wallet.total(), driver.wallet.total() + report.net);
        driver.wallet = report.wallet;
        driver.broken = report.broken;
        driver.respect = report.respect;
        driver.closed = report.closed;
    }
    driver.wallet
}

#[test]
fn the_money_of_the_evening_is_there_the_next_morning() {
    let tariffs = Tariffs::shipped().unwrap();
    assert!(wallet_after_sixty_linked_days(&tariffs).total() > 0);
}

#[test]
fn a_debt_is_still_there_the_next_morning() {
    let mut tariffs = Tariffs::shipped().unwrap();
    tariffs.costs.owner_fee *= 10;
    assert!(wallet_after_sixty_linked_days(&tariffs).total() < 0);
}

#[test]
fn a_driver_with_a_debt_and_a_wreck_earns_his_way_out() {
    let tariffs = Tariffs::shipped().unwrap();
    let wallet = Wallet { cash: 0, mobile: -14_450 };
    for repairs_at_once in [true, false] {
        let driver =
            Driver { wallet, broken: Broken::ALL, repairs_at_once, ..Rider::ReadsClues.into() };
        // One driver in a thousand has two months of bad luck, so the long end has its own limit.
        let mut out: Vec<_> = (0..400)
            .map(|run| {
                let days = play_in_a_row(driver, &tariffs, run * 1_000, 120);
                days.iter()
                    .position(|day| day.wallet.total() >= 0 && day.broken.is_empty())
                    .unwrap_or_else(|| panic!("run {run}, repairs at once: {repairs_at_once}"))
            })
            .collect();
        out.sort_unstable();
        assert!(out[200] < 20 && out[395] < 45, "{out:?}, repairs at once: {repairs_at_once}");
    }
}

#[test]
fn cash_stays_cash_during_the_night() {
    let mut tariffs = Tariffs::shipped().unwrap();
    tariffs.costs.owner_fee = 0;
    wallet_after_sixty_linked_days(&tariffs);
    let reports = play_in_a_row(Rider::ReadsClues, &tariffs, 0, 60);
    assert!(reports.iter().any(|day| day.wallet.cash > 0));
}

#[test]
fn a_purchase_leaves_the_rest_of_the_savings() {
    let tariffs = Tariffs::shipped().unwrap();
    let savings = 100 * tariffs.shop.padlock;
    let wallet = Wallet { cash: 0, mobile: savings };
    let buyer = Driver { wallet, buys: Some(Item::Padlock), ..Rider::ReadsClues.into() };
    for seed in 0..100 {
        let evening = play(buyer, &tariffs, seed);
        assert!(evening.kit.has(Item::Padlock));
        assert!(evening.wallet.total() > savings / 2, "{evening:?}");
    }
}

#[test]
fn savings_are_not_earned_again_and_only_cash_is_at_risk() {
    let tariffs = Tariffs::shipped().unwrap();
    // Only a driver with money can pay after a hit, so neither of them does.
    let driver = |cash, mobile| Driver {
        wallet: Wallet { cash, mobile },
        after_a_hit: AfterAHit::Flees,
        ..Rider::ReadsClues.into()
    };
    for seed in 0..DAYS {
        let [saver, poor] =
            [driver(0, 10_000), driver(0, 0)].map(|it| play(it, &tariffs, seed.into()));
        // A driver without savings may have to leave a part broken.
        let left = poor.broken.price(&tariffs.repairs) - saver.broken.price(&tariffs.repairs);
        assert_eq!(saver.net + left, poor.net, "day {seed}");
    }
    let with = |cash, mobile| average_net(driver(cash, mobile), &tariffs, DAYS);
    assert!(with(10_000, 0) < with(0, 10_000));
}

#[test]
fn savings_pay_for_an_object_that_one_day_cannot_pay() {
    let tariffs = Tariffs::shipped().unwrap();
    let saver = Driver { buys: Some(Item::Finish), ..Rider::ReadsClues.into() };
    let runs = 200;
    let bought = |days| {
        (0..runs)
            .filter(|run| {
                let last = play_in_a_row(saver, &tariffs, run * 1_000, days).pop();
                last.is_some_and(|day| day.kit.has(Item::Finish))
            })
            .count()
    };
    assert_eq!(bought(1), 0);
    assert!(bought(30) > runs as usize * 9 / 10, "{} of {runs} savers", bought(30));
}
