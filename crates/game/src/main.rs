//! Entry point for desktop and web.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use benskin::{
    SimulationPlugin,
    quality::{self, QualityPlugin},
    view::ViewPlugin,
};
use bevy::prelude::*;

fn main() -> AppExit {
    #[cfg(all(feature = "self-update", any(windows, target_os = "linux", target_os = "macos")))]
    benskin_updater::start();

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Benskin".into(),
                canvas: Some("#game".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins((SimulationPlugin, ViewPlugin, QualityPlugin::new(quality::platform_store())))
        .run()
}
