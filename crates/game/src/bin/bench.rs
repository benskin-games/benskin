//! `just bench`: rides the street alone, measures it and stops.

use benskin::{
    SimulationPlugin, bench::RidePlugin, bike_view::BikeViewPlugin, props::PropsViewPlugin,
    view::ViewPlugin,
};
use benskin_bench::{BenchOptions, BenchPlugin};
use bevy::{asset::AssetMetaCheck, prelude::*};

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
        .add_plugins(
            DefaultPlugins
                .set(options.window("Benskin bench"))
                // As in the game: the models have no `.meta` file.
                .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() }),
        )
        .add_plugins((SimulationPlugin, ViewPlugin, BikeViewPlugin, PropsViewPlugin))
        .add_plugins(RidePlugin::default())
        .add_plugins(BenchPlugin::new(options)?)
        .run())
}
