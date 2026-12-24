//! The playable part of Benskin: a bike, a street and a camera.

use avian3d::prelude::*;
use bevy::prelude::*;

pub mod app;
#[cfg(feature = "bench")]
pub mod bench;
pub mod bike;
pub mod bike_motion;
pub mod bike_view;
pub mod breakage;
pub mod bumps;
pub mod busy;
pub mod camera;
pub mod chase;
pub mod chase_view;
pub mod client;
pub mod clouds;
pub mod counter;
pub mod counter_page;
pub mod crossing;
pub mod crossing_view;
pub mod daylight;
pub mod driver_view;
pub mod edge;
pub mod first_start;
pub mod frame_log;
pub mod fullscreen;
pub mod graphics;
pub mod ground;
mod ground_look;
pub mod hazard;
pub mod hud;
pub mod kit_view;
pub mod lamps;
pub mod look;
pub mod mini_map;
pub mod money_plate;
pub mod on_foot;
pub mod on_foot_view;
pub mod parts;
pub mod parts_view;
pub mod passenger_view;
pub mod pedestrians;
pub mod police;
pub mod police_view;
pub mod props;
pub mod puffs;
pub mod purse;
pub mod purse_view;
pub mod quality;
pub mod riders;
pub mod riders_view;
pub mod rides;
pub mod runaway;
pub mod runaway_view;
pub mod savings;
pub mod settings;
pub mod settings_page;
pub mod showers;
pub mod sign;
pub mod sky;
pub mod soak;
mod soup;
pub mod speech;
pub mod speech_bubble;
pub mod store;
pub mod street;
pub mod textures;
pub mod touch;
pub mod town;
pub mod town_look;
pub mod town_view;
mod ui;
pub mod view;
pub mod walking;
mod water;
pub mod weather;
pub mod weeds;
mod wet;
mod work;

/// Everything that moves, without anything that draws.
pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            PhysicsPlugins::default(),
            bike::BikePlugin,
            breakage::BreakagePlugin,
            client::ClientPlugin,
            edge::EdgePlugin,
            ground::GroundPlugin,
            hazard::HazardPlugin,
            (parts::PartsPlugin, counter::CounterPlugin),
            props::PropsPlugin,
            purse::PursePlugin,
            rides::RidesPlugin,
            runaway::RunawayPlugin,
            street::StreetPlugin,
            town::TownPlugin,
            weather::WeatherPlugin,
        ))
        .add_plugins((on_foot::OnFootPlugin, busy::BusyPlugin));
    }
}

/// Adds every plugin the game needs beyond the platform's defaults.
pub fn add_game_plugins(app: &mut App, store: impl quality::QualityStore) {
    app.add_plugins((
        SimulationPlugin,
        view::ViewPlugin,
        bike_view::BikeViewPlugin,
        bike_motion::BikeMotionPlugin,
        breakage::BreakageViewPlugin,
        clouds::CloudsViewPlugin,
        props::PropsViewPlugin,
        hud::HudPlugin,
        riders::RidersPlugin,
        riders_view::RidersViewPlugin,
        textures::ModelTexturesPlugin,
        on_foot_view::OnFootViewPlugin,
        kit_view::KitViewPlugin,
        // One call takes 15 plugins at most.
        (
            runaway_view::RunawayViewPlugin,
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
            weeds::WeedsPlugin,
            passenger_view::PassengerViewPlugin,
            chase::ChasePlugin,
            chase_view::ChaseViewPlugin,
        ),
        quality::QualityPlugin::new(store),
    ));
}
