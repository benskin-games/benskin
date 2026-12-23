//! `just bench`: rides the street alone, measures it and stops.

use benskin::{SimulationPlugin, bench::RidePlugin, view::ViewPlugin};
use benskin_bench::{BenchOptions, BenchPlugin};
use bevy::prelude::*;

fn main() -> AppExit {
    match bench() {
        Ok(exit) => exit,
        Err(error) => {
            eprintln!("{error}");
            AppExit::error()
        }
    }
}

fn bench() -> Result<AppExit, Box<dyn std::error::Error>> {
    let options = BenchOptions::from_args(std::env::args().skip(1))?;
    Ok(App::new()
        .add_plugins(DefaultPlugins.set(options.window("Benskin bench")))
        .add_plugins((SimulationPlugin, ViewPlugin, RidePlugin::default()))
        .add_plugins(BenchPlugin::new(options)?)
        .run())
}
