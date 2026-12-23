//! The playable part of Benskin: a bike, a street and a camera.

use avian3d::prelude::*;
use bevy::prelude::*;

pub mod bike;
pub mod client;
pub mod hazard;
pub mod quality;
pub mod street;
pub mod touch;
pub mod view;

/// Everything that moves, without anything that draws.
pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            PhysicsPlugins::default(),
            bike::BikePlugin,
            client::ClientPlugin,
            hazard::HazardPlugin,
            street::StreetPlugin,
        ));
    }
}

/// Adds every plugin the game needs beyond the platform's defaults.
pub fn add_game_plugins(app: &mut App, store: impl quality::QualityStore) {
    app.add_plugins((SimulationPlugin, view::ViewPlugin, quality::QualityPlugin::new(store)));
}
