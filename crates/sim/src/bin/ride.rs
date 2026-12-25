//! Plays many days without a screen and prints what each way of deciding earns.

use std::process::ExitCode;

use benskin_sim::{
    colleagues::Opinion,
    day::{
        DayReport, Driver, Manners, Rider, SecondClient, Shortcuts, Trust, average_net,
        average_net_in, average_net_in_a_row, play, play_in_a_row,
    },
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
    println!("{:<18}{:>12}{:>16}", "Rider", "Net (FCFA)", "Owner paid (%)");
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
    for manners in Manners::ALL {
        let driver = Driver { manners, ..bare };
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
        let reports = play_in_a_row(Driver { shortcuts, ..bare }, &tariffs, 0, days);
        let net = reports.iter().map(|day| day.net).sum::<i64>() / i64::from(days);
        println!("{:<18}{net:>12}", format!("{shortcuts:?}"));
    }

    println!("\n{:<18}{:>12}", "Second client", "Net (FCFA)");
    for second in [SecondClient::Never, SecondClient::Always, SecondClient::WhenItFits] {
        let name = format!("{second:?}");
        println!("{name:<18}{:>12}", average_net(Driver { second, ..bare }, &tariffs, days));
    }
    ExitCode::SUCCESS
}
