//! Plays many days without a screen and prints what each way of deciding earns.

use std::process::ExitCode;

use benskin_sim::{
    day::{Rider, average_net, play},
    tariffs::Tariffs,
};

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
    ExitCode::SUCCESS
}
