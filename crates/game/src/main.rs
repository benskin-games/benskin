//! Entry point for desktop and web.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use benskin::{
    SimulationPlugin,
    bike_motion::BikeMotionPlugin,
    bike_view::BikeViewPlugin,
    hud::HudPlugin,
    look::{self, LookPlugin},
    props::PropsViewPlugin,
    riders::RidersPlugin,
    riders_view::RidersViewPlugin,
    view::ViewPlugin,
};
use bevy::{asset::AssetMetaCheck, prelude::*};

fn main() -> AppExit {
    #[cfg(all(feature = "self-update", any(windows, target_os = "linux", target_os = "macos")))]
    benskin_updater::start();

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Benskin".into(),
                        canvas: Some("#game".into()),
                        fit_canvas_to_parent: true,
                        ..default()
                    }),
                    ..default()
                })
                // The models have no `.meta` file: without this, a browser asks for one each time.
                .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() }),
        )
        .add_plugins((
            SimulationPlugin,
            ViewPlugin,
            BikeViewPlugin,
            PropsViewPlugin,
            HudPlugin,
            LookPlugin::new(look::platform_store()),
        ))
        .add_plugins((BikeMotionPlugin, RidersPlugin, RidersViewPlugin))
        .run()
}
