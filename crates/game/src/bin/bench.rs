//! `just bench`: rides the street, measures it and stops. The street is empty, unless `--riders`
//! puts other moto-taxis on it, and `--crossings` people and animals who cross it, with the dogs,
//! goats and hens who chase. `--tier` picks a quality tier and `--camera` a camera, as a player does. `--no-picture` opens no window, so that nothing competes with the
//! physics and the rules.

use benskin::{
    SimulationPlugin,
    adapters::MemoryStore,
    air_wave::AirWavePlugin,
    bar_view::BarViewPlugin,
    bench::RidePlugin,
    beyond::BeyondPlugin,
    bike::{Bike, Fitted},
    bike_joined::BikeJoinedPlugin,
    bike_mirrors::BikeMirrorsPlugin,
    bike_motion::BikeMotionPlugin,
    bike_view::BikeViewPlugin,
    breakage::BreakageViewPlugin,
    camera::CameraMode,
    cars::CarsPlugin,
    cars_view::CarsViewPlugin,
    chase::ChasePlugin,
    chase_view::ChaseViewPlugin,
    climbing_view::ClimbingViewPlugin,
    crossing::{CrossingPlugin, Crossings},
    crossing_view::CrossingViewPlugin,
    daylight,
    decks_view::DecksViewPlugin,
    driver_view::DriverViewPlugin,
    floored_view::FlooredViewPlugin,
    focus_view::FocusViewPlugin,
    foot_down::FootDownViewPlugin,
    forest_view::ForestViewPlugin,
    foundations::FoundationsPlugin,
    groves_view::GrovesViewPlugin,
    kick_view::KickViewPlugin,
    kit_view::KitViewPlugin,
    minister_view::MinisterViewPlugin,
    moving_view::MovingViewPlugin,
    mud_view::MudViewPlugin,
    on_foot_view::OnFootViewPlugin,
    onlookers::OnlookersPlugin,
    onlookers_view::OnlookersViewPlugin,
    parts_view::PartsViewPlugin,
    passenger_view::PassengerViewPlugin,
    pebbles::PebblesPlugin,
    poles_view::PolesViewPlugin,
    police::PolicePlugin,
    police_view::PoliceViewPlugin,
    ports::TextStore,
    props::PropsViewPlugin,
    puffs::PuffsViewPlugin,
    purse_view::PurseViewPlugin,
    quality::QualityPlugin,
    rider_models::RiderModelsPlugin,
    riders::{RidersPlugin, Traffic},
    riders_view::RidersViewPlugin,
    runaway_view::RunawayViewPlugin,
    show::dam_view::DamViewPlugin,
    stand_up::StandUpViewPlugin,
    strays::StraysPlugin,
    street_people::StreetPeoplePlugin,
    theft::TheftPlugin,
    theft_view::TheftViewPlugin,
    tired::TiredPlugin,
    town_view::TownViewPlugin,
    townsfolk::TownsfolkPlugin,
    townsfolk_view::TownsfolkViewPlugin,
    travel,
    travel_view::TravelViewPlugin,
    tricycle_drivers::TricycleDriversPlugin,
    view::ViewPlugin,
    walking::WalkingPlugin,
    wares::WaresViewPlugin,
    watering::WateringPlugin,
    watering_view::WateringViewPlugin,
    weather::FirstHour,
    weeds::WeedsPlugin,
    yards::YardsPlugin,
    yards_view::YardsViewPlugin,
};
use benskin_bench::{BenchOptions, BenchPlugin, QualityTier, Scene};
use benskin_sim::{
    quality::{Platform, Quality},
    shop::{Item, Kit},
};
use bevy::{asset::AssetMetaCheck, log::LogPlugin, prelude::*};

fn main() -> AppExit {
    // As in the game, or the report would count memory that no player loses.
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    benskin::adapters::give_back_freed_memory();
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
    let tier = take_tier(&mut args)?;
    let platform = take_platform(&mut args)?;
    let camera = take_camera(&mut args)?;
    let has_picture = !take_flag(&mut args, "--no-picture");
    let in_the_market = take_flag(&mut args, "--market");
    if tier.is_some() && !has_picture {
        return Err("--tier changes the picture, so it needs one".into());
    }
    if platform.is_some() && tier.is_none() {
        return Err("--platform says what a tier draws, so it needs --tier".into());
    }
    let platform = platform.unwrap_or(Platform::of_this_build());
    let options = BenchOptions::from_args(args)?;
    let mut app = App::new();
    if has_picture {
        let number = |name: &str| std::env::var(name).ok().and_then(|it| it.parse::<usize>().ok());
        let mut plugins = DefaultPlugins
            .set(options.window("Benskin bench"))
            // As in the game: the models have no `.meta` file.
            .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() });
        if let Some(threads) = number("BENSKIN_THREADS") {
            let task_pool_options = bevy::app::TaskPoolOptions::with_num_threads(threads);
            plugins = plugins.set(TaskPoolPlugin { task_pool_options });
        }
        if benskin::probe::without("engineparts") {
            plugins = plugins
                .disable::<bevy::anti_alias::AntiAliasPlugin>()
                .disable::<bevy::post_process::PostProcessPlugin>()
                .set(bevy::pbr::PbrPlugin {
                    add_default_deferred_lighting_plugin: false,
                    ..default()
                });
        }
        if let Some(sharpness) = number("BENSKIN_SHARPNESS") {
            app.insert_resource(benskin::smaller_picture::Sharpness(sharpness as u32));
        }
        app.add_plugins(plugins)
            .add_plugins((
                ViewPlugin,
                (BikeViewPlugin, BikeMirrorsPlugin),
                (BikeMotionPlugin, BikeJoinedPlugin, MudViewPlugin),
                (BreakageViewPlugin, WaresViewPlugin),
                // One call takes 15 plugins at most.
                (
                    TownViewPlugin,
                    WeedsPlugin,
                    PebblesPlugin,
                    ForestViewPlugin,
                    GrovesViewPlugin,
                    BeyondPlugin,
                ),
                (FoundationsPlugin, DecksViewPlugin, DamViewPlugin),
                PropsViewPlugin,
                PurseViewPlugin,
                RunawayViewPlugin,
                PartsViewPlugin,
                PoliceViewPlugin,
                WalkingPlugin,
                (PuffsViewPlugin, AirWavePlugin),
                (DriverViewPlugin, FootDownViewPlugin, StandUpViewPlugin),
                (PassengerViewPlugin, ClimbingViewPlugin),
            ))
            .add_plugins((
                StreetPeoplePlugin,
                KitViewPlugin,
                MovingViewPlugin,
                KickViewPlugin,
                OnFootViewPlugin,
                BarViewPlugin,
                (PolesViewPlugin, MinisterViewPlugin),
                TravelViewPlugin,
                YardsViewPlugin,
            ))
            .add_plugins((
                bevy::render::diagnostic::RenderDiagnosticsPlugin,
                benskin::probe::PassesPlugin,
            ))
            .add_plugins((TiredPlugin, FocusViewPlugin))
            .insert_resource(camera.unwrap_or_default());
    } else {
        app.add_plugins((MinimalPlugins, LogPlugin::default(), TransformPlugin));
    }
    app.add_plugins((SimulationPlugin, YardsPlugin));
    // Before the ride, which asks how long the main street is.
    let region = travel::asked_region();
    travel::start_on(&mut app, region.unwrap_or_default());
    app.add_plugins((
        RidePlugin { in_the_market, ..default() },
        BenchPlugin::for_platform(options, platform.name())?,
    ))
    // With no picture too, so that the path of the ride stays the same.
    .add_observer(fit_everything);
    if riders > 0 {
        app.add_plugins((RidersPlugin, PolicePlugin, CarsPlugin, TheftPlugin))
            .add_plugins((OnlookersPlugin, TownsfolkPlugin))
            .insert_resource(Traffic {
                from_the_front: riders.div_ceil(2),
                same_way: riders / 2,
                ..default()
            });
        if has_picture {
            app.add_plugins((
                RidersViewPlugin,
                RiderModelsPlugin,
                (CarsViewPlugin, TricycleDriversPlugin),
                TheftViewPlugin,
                OnlookersViewPlugin,
                TownsfolkViewPlugin,
            ));
        }
    }
    if parties > 0 {
        app.add_plugins((CrossingPlugin, ChasePlugin, WateringPlugin))
            .insert_resource(Crossings { parties, ..default() });
        if has_picture {
            app.add_plugins((
                (CrossingViewPlugin, FlooredViewPlugin),
                ChaseViewPlugin,
                WateringViewPlugin,
                StraysPlugin,
            ));
        }
    }
    if riders > 0 || parties > 0 {
        let mut scene = app.world_mut().resource_mut::<Scene>();
        let police = if riders > 0 {
            ", with police checks on the street and cars on the main roads"
        } else {
            ""
        };
        let others = format!("{riders} other riders, {parties} parties who cross{police}");
        scene.notes = vec![format!("no chase, {others}")];
    }
    if let Some(tier) = tier {
        // The choice stays in memory: a bench must not change the settings of the player.
        let store = MemoryStore::default();
        store.save(tier.name())?;
        app.add_plugins(QualityPlugin::new(store).on(platform));
        app.world_mut().resource_mut::<Scene>().quality_tier = Some(QualityTier {
            name: tier.name().to_owned(),
            lowest: Some(&tier) == Quality::ALL.first(),
        });
    }
    if let Some(camera) = camera.filter(|_| has_picture) {
        let note = format!("seen from the camera {}", camera.name());
        app.world_mut().resource_mut::<Scene>().notes.push(note);
    }
    if let Some(region) = region {
        app.world_mut().resource_mut::<Scene>().notes.push(format!("on the map {}", region.key()));
    }
    if let Some(hour) = daylight::asked_hour() {
        app.insert_resource(FirstHour(hour));
        app.world_mut()
            .resource_mut::<Scene>()
            .notes
            .push(format!("the ride starts at hour {hour}"));
    }
    Ok(app.run())
}

/// The bike has all that shows on it, or the bench would not measure what that costs.
fn fit_everything(new: On<Add<Bike>>, mut commands: Commands) {
    let kit = Kit::default().with(Item::Umbrella).with(Item::Finish);
    commands.entity(new.entity).insert(Fitted(kit));
}

/// Takes `name N` out of the command line. The other options belong to `BenchOptions`.
fn take_count(args: &mut Vec<String>, name: &str) -> Result<u8, String> {
    let read = |count: &str| count.parse().ok();
    let count = take(args, name, read, "it needs a number from 0 to 255");
    Ok(count.map_err(|refusal| format!("{name}: {refusal}"))?.unwrap_or_default())
}

/// Takes `--tier NAME` out of the command line. Without it, no tier is applied.
fn take_tier(args: &mut Vec<String>) -> Result<Option<Quality>, &'static str> {
    take(args, "--tier", Quality::from_name, "--tier needs low, medium or high")
}

/// Takes `--platform NAME` out of the command line. Without it, a tier draws what it draws here.
fn take_platform(args: &mut Vec<String>) -> Result<Option<Platform>, &'static str> {
    take(args, "--platform", Platform::from_name, "--platform needs browser, phone or computer")
}

/// Takes `--camera NAME` out of the command line. Without it, the camera is behind the bike.
fn take_camera(args: &mut Vec<String>) -> Result<Option<CameraMode>, &'static str> {
    take(args, "--camera", CameraMode::from_name, "--camera needs a camera, such as driver")
}

/// Takes the option `name`, which has no value, out of the command line, and says if it was there.
fn take_flag(args: &mut Vec<String>, name: &str) -> bool {
    let before = args.len();
    args.retain(|arg| arg != name);
    args.len() < before
}

/// Takes the option `name` and its value out of the command line.
fn take<T>(
    args: &mut Vec<String>,
    name: &str,
    read: impl Fn(&str) -> Option<T>,
    refusal: &'static str,
) -> Result<Option<T>, &'static str> {
    let Some(at) = args.iter().position(|arg| arg == name) else { return Ok(None) };
    let value = args.get(at + 1).and_then(|value| read(value)).ok_or(refusal)?;
    args.drain(at..=at + 1);
    Ok(Some(value))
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

    #[test]
    fn no_tier_is_applied_by_default() {
        assert_eq!(take_tier(&mut args("--seconds 5")), Ok(None));
    }

    #[test]
    fn the_other_options_stay_after_the_tier_is_taken() {
        let mut line = args("--seconds 5 --tier low --size 320x180");
        assert_eq!(take_tier(&mut line), Ok(Some(Quality::Low)));
        assert_eq!(line, args("--seconds 5 --size 320x180"));
    }

    #[test]
    fn an_unknown_tier_is_refused() {
        assert!(take_tier(&mut args("--tier")).is_err());
        assert!(take_tier(&mut args("--tier ultra")).is_err());
    }

    #[test]
    fn the_platform_is_taken_by_its_name() {
        let mut line = args("--platform phone --tier low");
        assert_eq!(take_platform(&mut line), Ok(Some(Platform::Phone)));
        assert_eq!(line, args("--tier low"));
        assert!(take_platform(&mut args("--platform console")).is_err());
    }

    #[test]
    fn the_camera_is_taken_by_its_name() {
        let mut line = args("--camera driver --tier low");
        assert_eq!(take_camera(&mut line), Ok(Some(CameraMode::Driver)));
        assert_eq!(line, args("--tier low"));
        assert!(take_camera(&mut args("--camera drone")).is_err());
    }

    #[test]
    fn a_picture_is_drawn_unless_the_command_line_refuses_it() {
        let mut line = args("--seconds 5");
        assert!(!take_flag(&mut line, "--no-picture"));
        let mut line = args("--no-picture --seconds 5");
        assert!(take_flag(&mut line, "--no-picture"));
        assert_eq!(line, args("--seconds 5"));
    }
}
