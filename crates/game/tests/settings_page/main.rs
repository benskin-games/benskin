//! Opens the settings page, the map and the picture mode, without a window.

use std::time::Duration;

use avian3d::prelude::{Collider, LinearVelocity, Position, RigidBody, TransformInterpolation};
use benskin::{
    SimulationPlugin,
    adapters::MemoryStore,
    bike::{Bike, Controls},
    bike_plate::{BikePlate, BikePlatePlugin, Lights},
    camera::CameraMode,
    client::Client,
    dashboard::{Dashboard, MapPlace, MoneyShows, Size},
    finish::ModelDetail,
    first_start::FirstStartPlugin,
    fullscreen::{Fullscreen, FullscreenPlugin},
    gear_view::GearShiftPlugin,
    ground::Shape,
    headlamp::HeadlampSwitch,
    hud::{HintWordsPlugin, HudPlugin},
    lamp_button::LampButtonPlugin,
    look::{Captured, LookPlugin, LookSettings},
    mini_map::{Found, MiniMapPlugin, Tool},
    money_plate::MoneyPlatePlugin,
    on_foot::{OnFoot, Steps},
    on_foot_view::SeatButtonPlugin,
    parts::{Damage, PartBroke},
    photo::PhotoPlugin,
    police::Check,
    ports::TextStore,
    purse::Purse,
    quality::{QualityChoice, QualityPlugin},
    runaway::Prices,
    settings::{SettingsPlugin, Spoken},
    settings_page::{Page, Press, SettingsPagePlugin, Sheet, Tab},
    show::asleep::AsleepPlugin,
    sound::Volumes,
    touch::Halves,
    turbo::Turbo,
    turbo_button::TurboButtonPlugin,
    view::ViewPlugin,
    witnesses::Witnesses,
    witnesses_view::WitnessesButtonPlugin,
};
use benskin_sim::{
    checkpoint::Officer, known::Road, parts::Part, quality::Quality, relief::Relief,
    story::Language, wallet::Wallet,
};
use bevy::{
    a11y::AccessibilityPlugin,
    camera::CameraPlugin,
    gizmos::GizmoAsset,
    input::{
        ButtonState, InputPlugin,
        keyboard::{Key, KeyboardInput, NativeKey},
        mouse::{MouseButtonInput, MouseMotion},
        touch::{TouchInput, TouchPhase},
    },
    mesh::MeshPlugin,
    prelude::*,
    render::view::screenshot::Screenshot,
    text::TextPlugin,
    time::TimeUpdateStrategy,
    ui::{UiGlobalTransform, UiPlugin},
    window::{CursorOptions, PrimaryWindow, WindowMode, WindowResolution},
};

mod bike_plate;
mod controls;
mod dashboard;
mod first_start;
mod gears;
mod lamp_and_seat;
mod map;
mod page;
mod picture_mode;
mod pull;
mod screen;
mod sharpness;
mod stand;
mod town_name;
mod turbo;

const SCREEN: Vec2 = Vec2::new(844.0, 390.0);

/// The whole game but its window, on flat ground, with a bike that stands still.
fn new_app() -> App {
    app_with(MemoryStore::default(), MemoryStore::default(), false)
}

/// The same, on a computer: it has both a window and a full screen, and the picture mode.
fn new_computer() -> App {
    let mut app = App::new();
    app.add_plugins((FullscreenPlugin, PhotoPlugin::new(std::env::temp_dir())));
    fill(app, MemoryStore::default(), MemoryStore::default(), false)
}

/// The same, with the shortcuts of this store.
fn app_with_map(map: MemoryStore) -> App {
    app_with(MemoryStore::default(), map, false)
}

/// The same, with the tier of this store. The first start only asks for one when `asks` is true.
fn app_with(tier: MemoryStore, map: MemoryStore, asks: bool) -> App {
    fill(App::new(), tier, map, asks)
}

fn fill(mut app: App, tier: MemoryStore, map: MemoryStore, asks: bool) -> App {
    app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin))
        .add_plugins((AssetPlugin::default(), ImagePlugin::default(), CameraPlugin))
        .add_plugins(MeshPlugin)
        .init_asset::<Shader>()
        .init_asset::<StandardMaterial>()
        .init_asset::<GizmoAsset>()
        .init_asset::<TextureAtlasLayout>()
        .add_plugins((AccessibilityPlugin, TextPlugin, UiPlugin))
        .add_plugins((
            SimulationPlugin,
            ViewPlugin,
            HudPlugin,
            LookPlugin::new(MemoryStore::default()),
            QualityPlugin::new(tier),
            SettingsPlugin::new(MemoryStore::default()),
            (SettingsPagePlugin, LampButtonPlugin, TurboButtonPlugin, GearShiftPlugin),
            HintWordsPlugin,
            MiniMapPlugin::new(map),
            (MoneyPlatePlugin, BikePlatePlugin),
            (SeatButtonPlugin, WitnessesButtonPlugin, AsleepPlugin),
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
        .insert_resource(Shape(Relief::flat()))
        .init_resource::<Purse>();
    if asks {
        app.add_plugins(FirstStartPlugin);
    }
    let resolution = WindowResolution::new(SCREEN.x as u32, SCREEN.y as u32);
    app.world_mut().spawn((PrimaryWindow, Window { resolution, ..default() }));
    app.finish();
    app.cleanup();
    frames(&mut app, 30);
    app
}

fn frames(app: &mut App, count: u32) {
    (0..count).for_each(|_| app.update());
}

fn window(app: &mut App) -> Entity {
    let world = app.world_mut();
    world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(world)
        .unwrap_or(Entity::PLACEHOLDER)
}

/// Presses and releases a key in two frames.
fn tap(app: &mut App, key_code: KeyCode) {
    let window = window(app);
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window,
        });
        app.update();
    }
}

fn touch(app: &mut App, phase: TouchPhase, position: Vec2) {
    finger(app, 1, phase, position);
}

fn finger(app: &mut App, id: u64, phase: TouchPhase, position: Vec2) {
    let window = window(app);
    app.world_mut().write_message(TouchInput { phase, position, window, force: None, id });
    app.update();
}

/// The middle of what does `wanted` when the player presses it, and whether it shows.
fn button(app: &mut App, wanted: Press) -> (Vec2, bool) {
    let world = app.world_mut();
    let mut buttons = world.query::<(&Press, &UiGlobalTransform, &InheritedVisibility)>();
    // The page and the large map each have a button that closes them.
    let found = buttons
        .iter(world)
        .filter(|(press, ..)| **press == wanted)
        .max_by_key(|(.., visible)| visible.get());
    found.map_or((Vec2::NAN, false), |(_, place, visible)| (place.translation, visible.get()))
}

/// Touches a button and lifts the finger.
fn press(app: &mut App, wanted: Press) {
    let (at, visible) = button(app, wanted);
    assert!(visible, "{wanted:?} does not show");
    touch(app, TouchPhase::Started, at);
    touch(app, TouchPhase::Ended, at);
}

fn page_open(app: &App) -> bool {
    app.world().resource::<Page>().is_open()
}

fn mode(app: &App) -> CameraMode {
    *app.world().resource::<CameraMode>()
}

fn camera(app: &mut App) -> Transform {
    let world = app.world_mut();
    let cameras = world.query_filtered::<&Transform, With<Camera3d>>().single(world).copied();
    cameras.unwrap_or_default()
}

fn camera_from_bike(app: &mut App) -> Vec3 {
    let world = app.world_mut();
    let bike = world.query_filtered::<&Transform, With<Bike>>().single(world).copied();
    camera(app).translation - bike.unwrap_or_default().translation
}

/// The words that the player sees, in the order of the alphabet.
fn words(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    // The button of the overview and the speed have their own, and show during the ride.
    let mut parts = world.query::<(Entity, &Name)>();
    let speed = parts.iter(world).find(|(_, name)| name.as_str() == "Speed in words");
    let speed = speed.map(|(speed, _)| speed);
    let mut inside = world.query::<&Children>();
    let inside = inside.query(world);
    let of_the_speed: Vec<Entity> =
        speed.into_iter().flat_map(|speed| inside.iter_descendants(speed)).collect();
    let mut texts = world.query::<(Entity, &Text, &InheritedVisibility)>();
    let seen =
        texts.iter(world).filter(|(at, _, visible)| visible.get() && !of_the_speed.contains(at));
    let seen = seen.map(|(_, text, _)| text.0.clone()).filter(|text| text != "?");
    let mut words: Vec<_> = seen.collect();
    words.sort();
    words
}

/// All that the map draws: where each part is, and whether it shows.
fn on_the_map(app: &mut App) -> Vec<(IVec2, bool)> {
    let world = app.world_mut();
    let mut maps = world.query::<(&Press, &Children)>();
    let map = maps.iter(world).find(|(press, _)| **press == Press::OpenMap);
    let parts: Vec<Entity> = map.into_iter().flat_map(|(_, parts)| parts.iter()).collect();
    let mut places = world.query::<(&UiGlobalTransform, &InheritedVisibility)>();
    let parts = parts.into_iter().filter_map(|part| places.get(world, part).ok());
    parts.map(|(place, visible)| (place.translation.round().as_ivec2(), visible.get())).collect()
}

/// A start of the game that asks for a tier when `store` has none.
fn start(store: &MemoryStore) -> App {
    app_with(store.clone(), MemoryStore::default(), true)
}

fn asks_first(app: &App) -> bool {
    app.world().resource::<Page>().asks_first()
}

/// The middle and the width of the small map.
fn small_map(app: &mut App) -> (Vec2, f32) {
    let world = app.world_mut();
    let mut parts =
        world.query::<(&Press, &UiGlobalTransform, &ComputedNode, &InheritedVisibility)>();
    let map = parts.iter(world).find(|(press, .., seen)| **press == Press::OpenMap && seen.get());
    map.map_or((Vec2::NAN, 0.0), |(_, place, node, _)| (place.translation, node.size().x))
}
