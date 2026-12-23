//! `just bench`: rides the street, measures it and stops. The street is empty, unless `--riders`
//! puts other moto-taxis on it.

use benskin::{
    SimulationPlugin,
    bench::RidePlugin,
    bike_motion::BikeMotionPlugin,
    bike_view::BikeViewPlugin,
    clouds::CloudsViewPlugin,
    parts_view::PartsViewPlugin,
    police::PolicePlugin,
    police_view::PoliceViewPlugin,
    props::PropsViewPlugin,
    purse_view::PurseViewPlugin,
    riders::{RidersPlugin, Traffic},
    riders_view::RidersViewPlugin,
    runaway_view::RunawayViewPlugin,
    view::ViewPlugin,
};
use benskin_bench::{BenchOptions, BenchPlugin, Scene};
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
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let riders = take_riders(&mut args)?;
    let options = BenchOptions::from_args(args)?;
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(options.window("Benskin bench"))
            // As in the game: the models have no `.meta` file.
            .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() }),
    )
    .add_plugins((
        SimulationPlugin,
        ViewPlugin,
        BikeViewPlugin,
        BikeMotionPlugin,
        CloudsViewPlugin,
        PropsViewPlugin,
    ))
    .add_plugins((
        RunawayViewPlugin,
        PurseViewPlugin,
        PartsViewPlugin,
        PoliceViewPlugin,
        RidePlugin::default(),
    ))
    .add_plugins(BenchPlugin::new(options)?);
    if riders > 0 {
        app.add_plugins((RidersPlugin, RidersViewPlugin, PolicePlugin)).insert_resource(Traffic {
            from_the_front: riders.div_ceil(2),
            same_way: riders / 2,
            ..default()
        });
        let mut scene = app.world_mut().resource_mut::<Scene>();
        scene.notes =
            vec![format!("no chase, {riders} other riders and police checks on the street")];
    }
    Ok(app.run())
}

/// Takes `--riders N` out of the command line. The other options belong to `BenchOptions`.
fn take_riders(args: &mut Vec<String>) -> Result<u8, &'static str> {
    let Some(at) = args.iter().position(|arg| arg == "--riders") else { return Ok(0) };
    let count = args.get(at + 1).and_then(|count| count.parse().ok());
    let count = count.ok_or("--riders needs a number from 0 to 255")?;
    args.drain(at..=at + 1);
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &str) -> Vec<String> {
        line.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn the_street_is_empty_by_default() {
        assert_eq!(take_riders(&mut args("--seconds 5")), Ok(0));
    }

    #[test]
    fn the_other_options_stay_after_the_riders_are_taken() {
        let mut line = args("--seconds 5 --riders 8 --size 320x180");
        assert_eq!(take_riders(&mut line), Ok(8));
        assert_eq!(line, args("--seconds 5 --size 320x180"));
    }

    #[test]
    fn riders_without_a_number_are_refused() {
        assert!(take_riders(&mut args("--riders")).is_err());
        assert!(take_riders(&mut args("--riders many")).is_err());
    }
}
