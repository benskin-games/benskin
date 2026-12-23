//! Entry point for desktop and web.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use benskin::{SimulationPlugin, light, props::PropsViewPlugin, view::ViewPlugin};
use bevy::{asset::AssetMetaCheck, prelude::*};

fn main() -> AppExit {
    #[cfg(all(feature = "self-update", any(windows, target_os = "linux", target_os = "macos")))]
    benskin_updater::start();

    let arguments = std::env::args_os().map(|argument| argument.to_string_lossy().into_owned());
    let start = match light::start_time(arguments, option_env!("BENSKIN_TIME")) {
        Ok(start) => start,
        Err(text) => {
            eprintln!("benskin: {text:?} is not a time. Use hours and minutes: --time 13:00");
            return AppExit::error();
        }
    };

    App::new()
        .insert_resource(start)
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
        .add_plugins((SimulationPlugin, ViewPlugin, PropsViewPlugin))
        .run()
}
