//! `just bench`: rides the street, measures it and stops. The street is empty, unless `--riders`
//! puts other moto-taxis on it, and `--crossings` people and animals who cross it.

use benskin::{
    SimulationPlugin,
    bench::RidePlugin,
    bike_motion::BikeMotionPlugin,
    bike_view::BikeViewPlugin,
    clouds::CloudsViewPlugin,
    crossing::{CrossingPlugin, Crossings},
    crossing_view::CrossingViewPlugin,
    props::PropsViewPlugin,
    riders::{RidersPlugin, Traffic},
    riders_view::RidersViewPlugin,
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
    let riders = take_count(&mut args, "--riders")?;
    let parties = take_count(&mut args, "--crossings")?;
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
    .add_plugins(RidePlugin::default())
    .add_plugins(BenchPlugin::new(options)?);
    if riders > 0 {
        app.add_plugins((RidersPlugin, RidersViewPlugin)).insert_resource(Traffic {
            from_the_front: riders.div_ceil(2),
            same_way: riders / 2,
            ..default()
        });
    }
    if parties > 0 {
        app.add_plugins((CrossingPlugin, CrossingViewPlugin))
            .insert_resource(Crossings { parties, ..default() });
    }
    if riders > 0 || parties > 0 {
        let mut scene = app.world_mut().resource_mut::<Scene>();
        let others = format!("{riders} other riders and {parties} parties who cross");
        scene.notes = vec![format!("no chase, and {others}")];
    }
    Ok(app.run())
}

/// Takes `option N` out of the command line. The other options belong to `BenchOptions`.
fn take_count(args: &mut Vec<String>, option: &str) -> Result<u8, String> {
    let Some(at) = args.iter().position(|arg| arg == option) else { return Ok(0) };
    let count = args.get(at + 1).and_then(|count| count.parse().ok());
    let count = count.ok_or_else(|| format!("{option} needs a number from 0 to 255"))?;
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
        assert_eq!(take_count(&mut args("--seconds 5"), "--riders"), Ok(0));
    }

    #[test]
    fn the_other_options_stay_after_the_riders_are_taken() {
        let mut line = args("--seconds 5 --riders 8 --size 320x180");
        assert_eq!(take_count(&mut line, "--riders"), Ok(8));
        assert_eq!(line, args("--seconds 5 --size 320x180"));
    }

    #[test]
    fn riders_without_a_number_are_refused() {
        assert!(take_count(&mut args("--riders"), "--riders").is_err());
        assert!(take_count(&mut args("--riders many"), "--riders").is_err());
    }
}
