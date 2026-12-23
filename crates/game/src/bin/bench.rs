//! `just bench`: rides the street alone, measures it and stops.

use benskin::{
    SimulationPlugin,
    bench::{RidePlugin, note_the_time},
    bike_view::BikeViewPlugin,
    light,
    props::PropsViewPlugin,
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
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(options.window("Benskin bench"))
            // As in the game: the models have no `.meta` file.
            .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() }),
    )
    .add_plugins((SimulationPlugin, ViewPlugin, BikeViewPlugin, PropsViewPlugin))
    .add_plugins(RidePlugin::default())
    .add_plugins(BenchPlugin::new(options)?);
    // As in the game: `BENSKIN_TIME=21:00 just bench` rides at night.
    if let Some(exit) = light::choose_start_time(&mut app) {
        return Ok(exit);
    }
    note_the_time(&mut app);
    Ok(app.run())
}
