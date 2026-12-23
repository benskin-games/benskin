//! Builds the Bevy app for desktop, web and Android.

use bevy::{
    asset::AssetMetaCheck,
    prelude::*,
    render::{
        RenderPlugin,
        settings::{RenderCreation, WgpuSettings},
    },
};

use crate::{
    SimulationPlugin, bike_view::BikeViewPlugin, hud::HudPlugin, props::PropsViewPlugin,
    riders::RidersPlugin, riders_view::RidersViewPlugin, view::ViewPlugin,
};

#[cfg(any(debug_assertions, feature = "android-test"))]
use crate::frame_log;

/// Starts Benskin.
///
/// The `#[bevy_main]` attribute also exports the Android entry point.
#[bevy_main]
pub fn main() -> AppExit {
    #[cfg(all(feature = "self-update", any(windows, target_os = "linux", target_os = "macos")))]
    benskin_updater::start();

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin { primary_window: Some(window()), ..default() })
            // The models have no `.meta` file: without this, a browser asks for one each time.
            .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() })
            .set(RenderPlugin {
                render_creation: RenderCreation::Automatic(Box::new(wgpu_settings())),
                ..default()
            }),
    );
    #[cfg(any(debug_assertions, feature = "android-test"))]
    app.add_plugins(frame_log::FrameLogPlugin);
    app.add_plugins((SimulationPlugin, ViewPlugin, BikeViewPlugin, PropsViewPlugin, HudPlugin))
        .add_plugins((RidersPlugin, RidersViewPlugin))
        .run()
}

fn window() -> Window {
    #[allow(unused_mut, reason = "the Android block changes the window")]
    let mut window = Window {
        title: "Benskin".into(),
        canvas: Some("#game".into()),
        fit_canvas_to_parent: true,
        ..default()
    };
    #[cfg(target_os = "android")]
    {
        use bevy::window::{MonitorSelection, WindowMode};

        window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Primary);
        window.resizable = false;
    }
    window
}

fn wgpu_settings() -> WgpuSettings {
    #[allow(unused_mut, reason = "the Android debug block changes the backends")]
    let mut settings = WgpuSettings::default();
    #[cfg(all(target_os = "android", any(debug_assertions, feature = "android-test")))]
    {
        use bevy::render::settings::Backends;

        if cfg!(feature = "android-vulkan") {
            settings.backends = Some(Backends::VULKAN);
        } else if cfg!(feature = "android-gl") {
            settings.backends = Some(Backends::GL);
        }
    }
    settings
}
