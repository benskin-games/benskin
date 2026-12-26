//! Plays many days without a screen and prints what each way of deciding earns.

use std::process::ExitCode;

use benskin_sim::day::Sleeps;
use benskin_sim::{
    colleagues::Opinion,
    day::{
        Care, DayReport, Drinks, Driver, FallenPole, Habit, Manners, Moves, Parks, Rider,
        SecondClient, Shortcuts, Trust, Washes, average_net, average_net_in, average_net_in_a_row,
        play, play_in_a_row,
    },
    destination::Way,
    fare::Conditions,
    hurry::Hurry,
    shop::{Item, Kit},
    tariffs::Tariffs,
    weather::Weather,
};

/// How many days in a row the other riders get to know a driver.
const MONTH: u32 = 30;

fn main() -> ExitCode {
    let days = std::env::args().nth(1).map_or(Ok(500), |arg| arg.parse::<u32>());
    let (days, tariffs) = match (days, Tariffs::shipped()) {
        (Ok(days), Ok(tariffs)) if days > 0 => (days, tariffs),
        (_, Err(error)) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
        _ => {
            eprintln!("usage: ride [days], with days greater than zero");
            return ExitCode::FAILURE;
        }
    };

    if !tariffs.calibrated {
        println!("Prices are placeholders (data/tariffs.toml, calibrated = false).");
    }
    fares(&tariffs);
    println!("\n{:<18}{:>12}{:>16}", "Rider", "Net (FCFA)", "Owner paid (%)");
    for rider in Rider::ALL {
        let paid = (0..days).filter(|&day| play(rider, &tariffs, u64::from(day)).net >= 0).count();
        let share = 100 * paid as u64 / u64::from(days);
        let name = format!("{rider:?}");
        println!("{name:<18}{:>12}{share:>16}", average_net(rider, &tariffs, days));
    }

    let bare = Driver::from(Rider::ReadsClues);
    println!("\n{:<18}{:>12}", "With strangers", "Net (FCFA)");
    for trust in Trust::ALL {
        let name = format!("{trust:?}");
        println!("{name:<18}{:>12}", average_net(Driver { trust, ..bare }, &tariffs, days));
    }

    let sheltered = Driver { kit: Kit::default().with(Item::Umbrella), ..bare };
    println!("\n{:<18}{:>12}{:>16}", "ReadsClues", "Bare bike", "With umbrella");
    for weather in [Weather::Dry, Weather::StrongSun, Weather::Rain] {
        let [without, with] =
            [bare, sheltered].map(|driver| average_net_in(weather, driver, &tariffs, days));
        let name = format!("{weather:?}");
        println!("{name:<18}{without:>12}{with:>16}");
    }
    let [without, with] = [bare, sheltered].map(|driver| average_net(driver, &tariffs, days));
    println!("{:<18}{without:>12}{with:>16}", "Any day");

    println!("\n{:<18}{:>12}{:>16}", "ReadsClues", "Net (FCFA)", "Colleague (%)");
    let runs = days.div_ceil(MONTH);
    // When days follow each other, a driver who never buys a stolen bike back would ride a slow one
    // for all the rest of them.
    let keeps_a_bike = Driver { habit: Habit { buys_back: true, ..Habit::default() }, ..bare };
    for manners in Manners::ALL {
        let driver = Driver { manners, ..keeps_a_bike };
        let net = average_net_in_a_row(driver, &tariffs, runs, MONTH);
        let evenings = (0..runs)
            .flat_map(|run| play_in_a_row(driver, &tariffs, u64::from(run * MONTH), MONTH));
        let is_colleague = |day: &DayReport| day.respect.opinion() == Opinion::Colleague;
        let share = 100 * evenings.filter(is_colleague).count() as u32 / (runs * MONTH);
        println!("{:<18}{net:>12}{share:>16}", format!("{manners:?}"));
    }

    println!("\n{:<18}{:>12}", "Shortcuts", "Net (FCFA)");
    for shortcuts in [Shortcuts::Never, Shortcuts::Always, Shortcuts::HeedsTheWarning] {
        // The owners remember the driver, so these days follow each other.
        let driver = Driver { shortcuts, ..keeps_a_bike };
        let reports = play_in_a_row(driver, &tariffs, 0, days);
        let net = reports.iter().map(|day| day.net).sum::<i64>() / i64::from(days);
        println!("{:<18}{net:>12}", format!("{shortcuts:?}"));
    }

    println!("\n{:<18}{:>12}", "Fallen poles", "Net (FCFA)");
    for pole in [FallenPole::GoesAround, FallenPole::Pays, FallenPole::PaysWhenItLasts] {
        let reports = play_in_a_row(Driver { pole, ..keeps_a_bike }, &tariffs, 0, days);
        let net = reports.iter().map(|day| day.net).sum::<i64>() / i64::from(days);
        println!("{:<18}{net:>12}", format!("{pole:?}"));
    }

    println!("\n{:<18}{:>12}", "Second client", "Net (FCFA)");
    for second in [SecondClient::Never, SecondClient::Always, SecondClient::WhenItFits] {
        let name = format!("{second:?}");
        println!("{name:<18}{:>12}", average_net(Driver { second, ..bare }, &tariffs, days));
    }
    println!("\n{:<18}{:>12}", "At the bar", "Net (FCFA)");
    for drinks in Drinks::ALL {
        let name = format!("{drinks:?}");
        println!("{name:<18}{:>12}", average_net(Driver { drinks, ..bare }, &tariffs, days));
    }
    println!("\n{:<18}{:>12}", "Moving house", "Net (FCFA)");
    for moves in [Moves::Never, Moves::RushesOn, Moves::TiesOften, Moves::LooksBack] {
        let name = format!("{moves:?}");
        println!("{name:<18}{:>12}", average_net(Driver { moves, ..bare }, &tariffs, days));
    }
    println!("\n{:<18}{:>12}{:>16}", "Washes the bike", "Net (FCFA)", "In rich streets");
    for washes in [Washes::Never, Washes::Always, Washes::WhenItPays] {
        let [anywhere, near] = [false, true].map(|stays_near| {
            average_net(Driver { care: Care { washes, stays_near }, ..bare }, &tariffs, days)
        });
        println!("{:<18}{anywhere:>12}{near:>16}", format!("{washes:?}"));
    }
    parked_bikes(&tariffs, days);
    nights(&tariffs, days);
    ExitCode::SUCCESS
}

/// What rides of some lengths cost, at a moment that moves no price, and at the cheapest and the
/// dearest one.
fn fares(tariffs: &Tariffs) {
    println!("{:<18}{:>12}{:>20}", "Ride (s)", "Metres", "Price (FCFA)");
    let calm = Conditions {
        weather: Weather::Dry,
        is_dark: false,
        hour: 10.0,
        hurry: Hurry::Ordinary,
        gives_in: 0.5,
    };
    let cheap = Conditions { hour: 13.0, hurry: Hurry::Unhurried, gives_in: 0.0, ..calm };
    let dear = Conditions { weather: Weather::Rain, gives_in: 1.0, ..calm };
    for seconds in [10.0, 30.0, 60.0, 180.0, 600.0] {
        let way = Way::usual(seconds);
        let [cheap, usual, dear] =
            [cheap, calm, dear].map(|now| tariffs.income.fare(&way, &now).price);
        println!("{seconds:<18}{:>12.0}{:>20}", way.metres, format!("{usual} ({cheap}-{dear})"));
    }
}

/// What each way to look after the parked bike earns, in months of 30 days.
fn parked_bikes(tariffs: &Tariffs, days: u32) {
    const MONTH: u32 = 30;
    let months = days.div_ceil(MONTH);
    println!("\n{:<18}{:>12}{:>16}", "Stolen bikes", "Net (FCFA)", "In 1,000 days");
    for looks_back in [true, false] {
        println!("{}", if looks_back { "Looks back" } else { "Never looks back" });
        let all = Parks::ALL.map(|parks| (format!("{parks:?}"), parks, None));
        let lock = ("BuysAPadlock".to_owned(), Parks::Anywhere, Some(Item::Padlock));
        for (name, parks, buys) in all.into_iter().chain([lock]) {
            let habit = Habit { parks, looks_back, buys_back: true };
            let driver = Driver { habit, buys, ..Rider::ReadsClues.into() };
            let (mut net, mut stolen) = (0, 0);
            for month in 0..months {
                let first = u64::from(month * MONTH);
                for day in play_in_a_row(driver, tariffs, first, MONTH) {
                    net += day.net;
                    stolen += u64::from(day.stolen);
                }
            }
            let count = months * MONTH;
            let often = stolen as f64 * 1_000.0 / f64::from(count);
            println!("  {name:<16}{:>12}{often:>16.1}", net / i64::from(count));
        }
    }
}

/// What each place for the night earns, in months of 30 days.
fn nights(tariffs: &Tariffs, days: u32) {
    let months = days.div_ceil(MONTH);
    println!("\n{:<18}{:>12}{:>16}", "The night", "Bare bike", "With a padlock");
    for sleeps in Sleeps::ALL {
        let [bare, locked] = [None, Some(Item::Padlock)].map(|buys| {
            let habit = Habit { buys_back: true, ..Habit::default() };
            let driver = Driver { habit, buys, sleeps: Some(sleeps), ..Rider::ReadsClues.into() };
            average_net_in_a_row(driver, tariffs, months, MONTH)
        });
        println!("{:<18}{bare:>12}{locked:>16}", format!("{sleeps:?}"));
    }
}
