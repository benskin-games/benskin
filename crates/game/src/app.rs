//! Builds the Bevy app for desktop, web and Android.

use benskin_sim::quality::Platform;
use bevy::{
    asset::AssetMetaCheck,
    prelude::*,
    render::{
        RenderPlugin,
        settings::{RenderCreation, WgpuSettings},
    },
};

use crate::{
    adapters::{platform_store, unforeseen},
    add_game_plugins,
    bike_plate::BikePlatePlugin,
    bindings::BindingsPlugin,
    counter_page::CounterPagePlugin,
    daylight,
    fallen_poles::FallenPolesMemoryPlugin,
    first_start::FirstStartPlugin,
    focus_view::FocusViewPlugin,
    fullscreen::{self, FullscreenPlugin},
    games::{Games, GamesPlugin, Kept},
    gear_view::GearShiftPlugin,
    horn::HornPlugin,
    hud::HintWordsPlugin,
    kick_view::KickButtonPlugin,
    lamp_button::LampButtonPlugin,
    look::{Device, LookPlugin},
    mini_map::MiniMapPlugin,
    minister::{KeepRiversPlugin, RiverTalkPlugin},
    money_plate::MoneyPlatePlugin,
    on_foot_view::SeatButtonPlugin,
    photo::{self, PhotoPlugin},
    poles_view::PoleButtonPlugin,
    ports::TextStore,
    rivals::KeepRespectPlugin,
    savings::SavingsPlugin,
    seeds::{SeedsPlugin, asked_seed},
    settings::SettingsPlugin,
    settings_page::{BarPagePlugin, NightPagePlugin, SettingsPagePlugin, TitlePlugin},
    shake::ShakePlugin,
    sound::SoundPlugin,
    speech::SpeechPlugin,
    speech_bubble::SpeechBubblePlugin,
    strangers::StrangersTalkPlugin,
    theft::night::NightPlugin,
    theft_view::TheftButtonsPlugin,
    tired::TiredPlugin,
    town_name::TownNamePlugin,
    travel,
    travel_view::TravelViewPlugin,
    turbo_button::TurboButtonPlugin,
    wash_button::WashButtonPlugin,
    weather::FirstHour,
    witnesses::KeepWitnessesPlugin,
    witnesses_view::WitnessesButtonPlugin,
    yards::YardsMemoryPlugin,
};

#[cfg(any(
    feature = "demo",
    feature = "android-test",
    all(debug_assertions, target_os = "android")
))]
use crate::frame_log;

/// Starts Benskin.
///
/// The `#[bevy_main]` attribute also exports the Android entry point.
#[bevy_main]
pub fn main() -> AppExit {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    crate::adapters::give_back_freed_memory();
    #[cfg(all(feature = "self-update", any(windows, target_os = "linux", target_os = "macos")))]
    benskin_updater::start();

    let mut app = build(platform_store);
    if let Some(region) = travel::asked_region() {
        travel::start_on(&mut app, region);
    }
    if let Some(hour) = daylight::asked_hour() {
        app.insert_resource(FirstHour(hour));
    }
    crate::adapters::run(&mut app)
}

/// The whole game, which keeps each text in the store that `store` gives for its name.
pub(crate) fn build<Store: TextStore>(store: impl Fn(&str) -> Store) -> App {
    build_with(store, wgpu_settings())
}

/// The same, drawn as `graphics` says.
fn build_with<Store: TextStore>(store: impl Fn(&str) -> Store, graphics: WgpuSettings) -> App {
    let mut app = App::new();
    let engine = DefaultPlugins
        .set(WindowPlugin { primary_window: Some(window()), ..default() })
        // The models have no `.meta` file: without this, a browser asks for one each time.
        .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() })
        .set(RenderPlugin {
            render_creation: RenderCreation::Automatic(Box::new(graphics)),
            ..default()
        });
    #[cfg(feature = "demo")]
    let engine = engine.set(crate::play::one_thread::asked_threads());
    #[cfg(target_os = "linux")]
    let engine = crate::sound::loudspeaker::without_waiting(engine);
    app.add_plugins(engine);
    #[cfg(any(
        feature = "demo",
        feature = "android-test",
        all(debug_assertions, target_os = "android")
    ))]
    app.add_plugins(frame_log::FrameLogPlugin);
    #[cfg(target_arch = "wasm32")]
    app.insert_resource(bevy::render::error_handler::RenderErrorHandler(tell_the_page));
    // Nobody has touched anything yet. A finger on the screen of a computer still brings the hints for thumbs.
    if Platform::of_this_build().is_computer() {
        app.insert_resource(Device::Keys);
    }
    add_game_plugins(&mut app, store("quality"));
    let games = Games::new(&store);
    app.add_plugins((
        // One call takes 15 plugins at most.
        (LookPlugin::new(store("look")), BindingsPlugin::new(store("controls"))),
        SettingsPlugin::new(store("settings")),
        SettingsPagePlugin,
        (
            LampButtonPlugin,
            (TurboButtonPlugin, GearShiftPlugin),
            KickButtonPlugin,
            NightPlugin,
            NightPagePlugin,
        ),
        (SoundPlugin, ShakePlugin),
        HornPlugin,
        (HintWordsPlugin, TiredPlugin, FocusViewPlugin),
        (FirstStartPlugin, TitlePlugin, GamesPlugin(games.clone())),
        (MoneyPlatePlugin, BarPagePlugin),
        (
            SeatButtonPlugin,
            TheftButtonsPlugin,
            PoleButtonPlugin,
            WashButtonPlugin,
            WitnessesButtonPlugin,
        ),
        (
            SeedsPlugin::new(games.store(Kept::Seed), unforeseen).asked(asked_seed()),
            SavingsPlugin::new(games.store(Kept::Savings)),
            KeepRespectPlugin::new(games.store(Kept::Riders)),
            KeepRiversPlugin::new(games.store(Kept::Rivers)),
            KeepWitnessesPlugin::new(games.store(Kept::Witnesses)),
        ),
        CounterPagePlugin,
        (
            YardsMemoryPlugin::new(games.store(Kept::Yards)),
            FallenPolesMemoryPlugin::new(games.store(Kept::Poles)),
        ),
        (SpeechPlugin, StrangersTalkPlugin, RiverTalkPlugin, SpeechBubblePlugin),
        MiniMapPlugin::new(games.store(Kept::Map)),
    ));
    if photo::platform_offers() {
        app.add_plugins(PhotoPlugin::new(photo::platform_folder()));
    }
    if fullscreen::platform_offers() {
        app.add_plugins(FullscreenPlugin);
    }
    app.add_plugins((TravelViewPlugin, TownNamePlugin));
    app.add_plugins(BikePlatePlugin);
    // Not through `store`: the command looks in the folder of this device, also beside a demo.
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins(crate::memory_parts::MemoryPartsPlugin::new(platform_store));
    crate::play::one_thread::prepare_drawing_on_one_thread_on_android(&mut app);
    #[cfg(feature = "demo")]
    crate::play::one_thread::prepare_drawing_on_few_threads(&mut app);
    app
}

/// The whole game with nothing on the screen, to measure how long its own work takes.
#[cfg(feature = "bench")]
pub(crate) fn build_unseen<Store: TextStore>(store: impl Fn(&str) -> Store) -> App {
    build_with(store, WgpuSettings { backends: None, ..default() })
}

/// Stops the game after a drawing error, as Bevy does, and lets `web/index.html` tell the player.
/// Without this, the page keeps the last picture and looks frozen.
#[cfg(target_arch = "wasm32")]
fn tell_the_page(
    _: &bevy::render::error_handler::RenderError,
    world: &mut World,
    _: &mut World,
) -> bevy::render::error_handler::RenderErrorPolicy {
    if let (Some(window), Ok(stopped)) = (web_sys::window(), web_sys::Event::new("benskin-stopped"))
    {
        // It fails only for an event that is already on its way, and this one is new.
        let _ = window.dispatch_event(&stopped);
    }
    world.write_message(AppExit::error());
    bevy::render::error_handler::RenderErrorPolicy::StopRendering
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
    #[allow(unused_mut, reason = "the Android block changes the backends")]
    let mut settings = WgpuSettings::default();
    #[cfg(target_os = "android")]
    {
        use bevy::render::settings::Backends;

        use crate::graphics;

        let test_build = cfg!(any(debug_assertions, feature = "android-test"));
        if test_build && cfg!(feature = "android-vulkan") {
            settings.backends = Some(Backends::VULKAN);
        } else if test_build && cfg!(feature = "android-gl") || graphics::needs_opengl() {
            graphics::use_opengl(&mut settings);
        }
    }
    settings
}
