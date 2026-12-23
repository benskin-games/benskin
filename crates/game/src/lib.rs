//! The playable part of Benskin: a bike, a street and a camera.

use avian3d::prelude::*;
use bevy::prelude::*;

pub mod app;
#[cfg(feature = "bench")]
pub mod bench;
pub mod bike;
pub mod bike_motion;
pub mod bike_view;
pub mod client;
pub mod clouds;
pub mod crossing;
pub mod crossing_view;
pub mod frame_log;
pub mod ground;
pub mod hazard;
pub mod hud;
pub mod look;
pub mod props;
pub mod quality;
pub mod riders;
pub mod riders_view;
pub mod showers;
pub mod sign;
pub mod sky;
pub mod soak;
pub mod street;
pub mod textures;
pub mod touch;
pub mod tuning;
pub mod view;
pub mod weather;

/// Everything that moves, without anything that draws.
pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            PhysicsPlugins::default(),
            bike::BikePlugin,
            client::ClientPlugin,
            ground::GroundPlugin,
            hazard::HazardPlugin,
            props::PropsPlugin,
            street::StreetPlugin,
            weather::WeatherPlugin,
        ));
    }
}

/// Adds every plugin the game needs beyond the platform's defaults.
pub fn add_game_plugins(app: &mut App, store: impl quality::QualityStore) {
    app.add_plugins((
        SimulationPlugin,
        view::ViewPlugin,
        bike_view::BikeViewPlugin,
        bike_motion::BikeMotionPlugin,
        clouds::CloudsViewPlugin,
        props::PropsViewPlugin,
        hud::HudPlugin,
        riders::RidersPlugin,
        riders_view::RidersViewPlugin,
        crossing::CrossingPlugin,
        crossing_view::CrossingViewPlugin,
        tuning::TuningPlugin,
        quality::QualityPlugin::new(store),
    ));
}
