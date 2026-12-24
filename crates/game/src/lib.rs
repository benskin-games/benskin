//! The playable part of Benskin: a bike, a street and a camera.

use avian3d::prelude::*;
use bevy::prelude::*;

pub mod adapters;
pub mod app;
#[cfg(feature = "bench")]
pub mod bench;
pub mod bike;
pub mod bike_joined;
pub mod bike_motion;
pub mod bike_view;
mod bounce;
pub mod breakage;
pub mod bumps;
pub mod busy;
pub mod camera;
pub mod cars;
pub mod cars_view;
pub mod chase;
pub mod chase_view;
pub mod client;
pub mod clouds;
pub mod coats;
pub mod counter;
pub mod counter_page;
pub mod crossing;
pub mod crossing_view;
pub mod dashboard;
pub mod daylight;
mod dome;
pub mod driver_view;
pub mod edge;
pub mod finish;
pub mod first_start;
pub mod frame_log;
pub mod fullscreen;
mod glow;
pub mod graphics;
pub mod ground;
mod ground_look;
pub mod hazard;
pub mod headlamp;
pub mod horn;
pub mod hud;
pub mod kit_view;
pub mod lamp_button;
pub mod lamps;
pub mod look;
pub mod mini_map;
mod mirror;
mod mirror_copies;
pub mod money_plate;
pub mod officers;
pub mod on_foot;
pub mod on_foot_view;
pub mod parts;
pub mod parts_view;
pub mod passenger_view;
mod patch;
pub mod pedestrians;
pub mod photo;
pub mod pieces;
pub mod police;
pub mod police_view;
pub mod ports;
pub mod props;
pub mod puffs;
pub mod purse;
pub mod purse_view;
pub mod quality;
pub mod rider_models;
pub mod riders;
pub mod riders_view;
pub mod rides;
mod round;
pub mod runaway;
pub mod runaway_view;
pub mod savings;
pub mod settings;
pub mod settings_page;
mod shade;
pub mod showers;
pub mod sign;
pub mod sky;
mod smooth;
pub mod soak;
mod soil_look;
pub mod sound;
mod soup;
pub mod speech;
pub mod speech_bubble;
pub mod stir;
pub mod store;
pub mod strangers;
pub mod street;
pub mod street_people;
pub mod textures;
pub mod touch;
pub mod town;
pub mod town_detail;
pub mod town_look;
pub mod town_view;
mod ui;
mod vehicle_look;
pub mod view;
pub mod walking;
pub mod wares;
mod water;
pub mod watering;
pub mod watering_view;
mod waves;
pub mod way_home;
pub mod weather;
pub mod weeds;
mod wet;
mod work;

/// What gives the world its solid things at the start, in this order. The physics adds up its forces
/// in the order in which they came, and the last digit of a sum depends on that. Without an order, a
/// plugin that only draws could change a ride.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Builds {
    Ground,
    Edge,
    Street,
    Kiosk,
    Workshop,
    Bench,
    Bike,
}

/// Everything that moves, without anything that draws.
pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        use Builds::{Bench, Bike, Edge, Ground, Kiosk, Street, Workshop};
        app.configure_sets(Startup, (Ground, Edge, Street, Kiosk, Workshop, Bench, Bike).chain());
        app.add_plugins((
            // One call takes 15 plugins at most.
            (PhysicsPlugins::default(), bike::BikePlugin),
            (breakage::BreakagePlugin, wares::WaresPlugin),
            client::ClientPlugin,
            edge::EdgePlugin,
            ground::GroundPlugin,
            (hazard::HazardPlugin, headlamp::HeadlampPlugin),
            (parts::PartsPlugin, counter::CounterPlugin),
            props::PropsPlugin,
            purse::PursePlugin,
            rides::RidesPlugin,
            runaway::RunawayPlugin,
            street::StreetPlugin,
            town::TownPlugin,
            way_home::WayHomePlugin,
            weather::WeatherPlugin,
        ))
        .add_plugins((
            on_foot::OnFootPlugin,
            busy::BusyPlugin,
            strangers::StrangersPlugin,
        ));
    }
}

/// Adds every plugin the game needs beyond the platform's defaults.
pub fn add_game_plugins(app: &mut App, store: impl ports::TextStore) {
    app.add_plugins((
        SimulationPlugin,
        view::ViewPlugin,
        (bike_view::BikeViewPlugin, kit_view::KitViewPlugin),
        (bike_motion::BikeMotionPlugin, bike_joined::BikeJoinedPlugin),
        (breakage::BreakageViewPlugin, wares::WaresViewPlugin),
        clouds::CloudsViewPlugin,
        props::PropsViewPlugin,
        hud::HudPlugin,
        riders::RidersPlugin,
        (riders_view::RidersViewPlugin, rider_models::RiderModelsPlugin),
        textures::ModelTexturesPlugin,
        on_foot_view::OnFootViewPlugin,
        // One call takes 15 plugins at most.
        (
            (runaway_view::RunawayViewPlugin, strangers::CutPlugin),
            purse_view::PurseViewPlugin,
            parts_view::PartsViewPlugin,
            police::PolicePlugin,
            police_view::PoliceViewPlugin,
            crossing::CrossingPlugin,
            crossing_view::CrossingViewPlugin,
            walking::WalkingPlugin,
            puffs::PuffsViewPlugin,
            driver_view::DriverViewPlugin,
            town_view::TownViewPlugin,
            (cars::CarsPlugin, cars_view::CarsViewPlugin, coats::CoatsPlugin),
            weeds::WeedsPlugin,
            passenger_view::PassengerViewPlugin,
            (chase::ChasePlugin, chase_view::ChaseViewPlugin),
        ),
        (
            watering::WateringPlugin,
            watering_view::WateringViewPlugin,
            street_people::StreetPeoplePlugin,
        ),
        quality::QualityPlugin::new(store),
    ));
}
