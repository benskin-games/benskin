//! Entry point for desktop and web.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use benskin::{add_game_plugins, quality};
use bevy::prelude::*;

fn main() -> AppExit {
    #[cfg(all(feature = "self-update", any(windows, target_os = "linux", target_os = "macos")))]
    benskin_updater::start();

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Benskin".into(),
            canvas: Some("#game".into()),
            fit_canvas_to_parent: true,
            ..default()
        }),
        ..default()
    }));
    add_game_plugins(&mut app, quality::platform_store());
    app.run()
}
