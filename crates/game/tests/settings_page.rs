//! Opens the settings page, the map and the picture mode, without a window.

use std::time::Duration;

use avian3d::prelude::{Collider, LinearVelocity, Position, RigidBody, TransformInterpolation};
use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    camera::CameraMode,
    client::Client,
    dashboard::{Dashboard, MapPlace, MoneyShows, Size},
    finish::ModelDetail,
    first_start::FirstStartPlugin,
    fullscreen::{Fullscreen, FullscreenPlugin},
    ground::Shape,
    headlamp::HeadlampSwitch,
    hud::{HintWordsPlugin, HudPlugin},
    lamp_button::LampButtonPlugin,
    look::{Captured, LookPlugin, LookSettings, MemoryLookStore},
    mini_map::{Found, MiniMapPlugin, Tool},
    money_plate::MoneyPlatePlugin,
    on_foot::{OnFoot, Steps},
    on_foot_view::SeatButtonPlugin,
    photo::PhotoPlugin,
    police::Check,
    purse::Purse,
    quality::{MemoryQualityStore, QualityChoice, QualityPlugin, QualityStore},
    settings::{SettingsPlugin, Spoken},
    settings_page::{Page, Press, SettingsPagePlugin, Tab},
    sound::Volumes,
    store::MemoryStore,
    touch::Halves,
    view::ViewPlugin,
};
use benskin_sim::{
    checkpoint::Officer, known::Road, quality::Quality, relief::Relief, story::Language,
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

const SCREEN: Vec2 = Vec2::new(844.0, 390.0);

/// The whole game but its window, on flat ground, with a bike that stands still.
fn new_app() -> App {
    app_with(MemoryQualityStore::default(), MemoryStore::default(), false)
}

/// The same, on a computer: it has both a window and a full screen, and the picture mode.
fn new_computer() -> App {
    let mut app = App::new();
    app.add_plugins((FullscreenPlugin, PhotoPlugin::new(std::env::temp_dir())));
    fill(app, MemoryQualityStore::default(), MemoryStore::default(), false)
}

/// The same, with the shortcuts of this store.
fn app_with_map(map: MemoryStore) -> App {
    app_with(MemoryQualityStore::default(), map, false)
}

/// The same, with the tier of this store. The first start only asks for one when `asks` is true.
fn app_with(tier: MemoryQualityStore, map: MemoryStore, asks: bool) -> App {
    fill(App::new(), tier, map, asks)
}

fn fill(mut app: App, tier: MemoryQualityStore, map: MemoryStore, asks: bool) -> App {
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
            LookPlugin::new(MemoryLookStore::default()),
            QualityPlugin::new(tier),
            SettingsPlugin::new(MemoryStore::default()),
            (SettingsPagePlugin, LampButtonPlugin),
            HintWordsPlugin,
            MiniMapPlugin::new(map),
            MoneyPlatePlugin,
            SeatButtonPlugin,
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

#[test]
fn a_finger_opens_the_page_changes_the_camera_and_goes_back_to_the_ride() {
    let mut app = new_app();
    press(&mut app, Press::Open);
    assert!(page_open(&app));
    frames(&mut app, 2);
    press(&mut app, Press::Change { row: 0, forward: true });
    assert_eq!(mode(&app), CameraMode::CloseUp);
    press(&mut app, Press::Change { row: 0, forward: false });
    press(&mut app, Press::Change { row: 0, forward: false });
    assert_eq!(mode(&app), CameraMode::Driver);
    press(&mut app, Press::Close);
    assert!(!page_open(&app));
}

#[test]
fn a_finger_on_the_page_or_its_buttons_never_rides() {
    let mut app = new_app();
    for wanted in [Press::Open, Press::Change { row: 0, forward: true }, Press::Close] {
        let (at, _) = button(&mut app, wanted);
        touch(&mut app, TouchPhase::Started, at);
        for _ in 0..20 {
            app.update();
            assert_eq!(*app.world().resource::<Controls>(), Controls::default(), "{wanted:?}");
        }
        touch(&mut app, TouchPhase::Ended, at);
        app.update();
    }
    assert!(!page_open(&app));
    touch(&mut app, TouchPhase::Started, SCREEN * 0.75);
    app.update();
    assert_eq!(app.world().resource::<Controls>().throttle, 1.0, "the next finger rides");
}

fn lamp_is_on(app: &mut App) -> bool {
    let world = app.world_mut();
    let mut switches = world.query_filtered::<&HeadlampSwitch, With<Bike>>();
    switches.single(world).is_ok_and(|switch| switch.0)
}

#[test]
fn a_finger_switches_the_headlamp_while_the_other_one_rides() {
    let mut app = new_app();
    finger(&mut app, 2, TouchPhase::Started, SCREEN * 0.75);
    let (at, visible) = button(&mut app, Press::Lamp);
    assert!(visible);
    for expected in [true, false] {
        // A finger on the button that slides down does not brake.
        touch(&mut app, TouchPhase::Started, at);
        touch(&mut app, TouchPhase::Moved, at + Vec2::Y * 100.0);
        frames(&mut app, 5);
        assert_eq!(app.world().resource::<Controls>().throttle, 1.0);
        assert_eq!(lamp_is_on(&mut app), expected);
        touch(&mut app, TouchPhase::Ended, at);
    }
    assert!(!page_open(&app));
}

#[test]
fn a_key_switches_the_headlamp_during_the_ride_only() {
    let mut app = new_app();
    tap(&mut app, KeyCode::KeyL);
    frames(&mut app, 2);
    assert!(lamp_is_on(&mut app));
    tap(&mut app, KeyCode::KeyP);
    tap(&mut app, KeyCode::KeyL);
    frames(&mut app, 2);
    assert!(lamp_is_on(&mut app), "the page takes the keys");
}

#[test]
fn the_ride_goes_on_behind_the_page_without_hands() {
    let mut app = new_app();
    let ride = |app: &App| app.world().resource::<Time<Virtual>>().elapsed();
    touch(&mut app, TouchPhase::Started, SCREEN * 0.75);
    frames(&mut app, 60);
    let before = ride(&app);
    tap(&mut app, KeyCode::Escape);
    frames(&mut app, 30);
    assert!(page_open(&app) && ride(&app) > before);
    assert_eq!(app.world().resource::<Controls>(), &Controls::default());
}

#[test]
fn the_button_shows_during_the_ride_and_over_the_map() {
    let mut app = new_app();
    touch(&mut app, TouchPhase::Started, SCREEN * 0.75);
    frames(&mut app, 90);
    assert!(button(&mut app, Press::Open).1);
    tap(&mut app, KeyCode::KeyM);
    press(&mut app, Press::Open);
    assert!(page_open(&app) && !app.world().resource::<Time<Virtual>>().is_paused());
}

/// Where the driver is off the bike.
fn walker(app: &mut App) -> Option<Vec3> {
    let world = app.world_mut();
    let mut walkers = world.query_filtered::<&Transform, With<OnFoot>>();
    walkers.single(world).ok().map(|place| place.translation)
}

#[test]
fn one_button_gets_off_and_on_and_its_finger_never_walks() {
    let mut app = new_app();
    let (at, visible) = button(&mut app, Press::ChangeSeat);
    assert!(visible && SCREEN.x - at.x > 72.0, "{at}");
    touch(&mut app, TouchPhase::Started, at);
    frames(&mut app, 10);
    assert!(walker(&mut app).is_some());
    assert_eq!(*app.world().resource::<Steps>(), Steps::default());
    touch(&mut app, TouchPhase::Ended, at);
    assert_eq!(button(&mut app, Press::ChangeSeat), (at, true), "the button never moves");
    press(&mut app, Press::ChangeSeat);
    frames(&mut app, 5);
    assert_eq!(walker(&mut app), None);
}

#[test]
fn the_button_leaves_while_the_bike_rides_or_is_far() {
    let mut app = new_app();
    touch(&mut app, TouchPhase::Started, SCREEN * 0.75);
    frames(&mut app, 60);
    assert!(!button(&mut app, Press::ChangeSeat).1);

    let mut app = new_app();
    tap(&mut app, KeyCode::KeyE);
    let thumb = Vec2::new(200.0, 300.0);
    touch(&mut app, TouchPhase::Started, thumb);
    touch(&mut app, TouchPhase::Moved, thumb - Vec2::Y * 80.0);
    frames(&mut app, 120);
    assert!(!button(&mut app, Press::ChangeSeat).1);
}

#[test]
fn the_left_thumb_walks_and_the_camera_follows_him() {
    let mut app = new_app();
    app.insert_resource(CameraMode::Driver);
    tap(&mut app, KeyCode::KeyE);
    frames(&mut app, 60);
    let from = walker(&mut app).unwrap();
    let thumb = Vec2::new(200.0, 300.0);
    touch(&mut app, TouchPhase::Started, thumb);
    touch(&mut app, TouchPhase::Moved, thumb - Vec2::Y * 80.0);
    frames(&mut app, 180);
    let to = walker(&mut app).unwrap();
    assert!(to.z < from.z - 10.0, "he went from {from} to {to}");
    // Nobody sees through his eyes on foot: the camera goes behind him.
    let camera = camera(&mut app);
    let away = camera.translation - to;
    assert!((3.0..7.0).contains(&away.length()) && away.z > 2.0, "{away}");
}

#[test]
fn the_player_sees_each_camera_behind_the_page() {
    let mut app = new_app();
    tap(&mut app, KeyCode::KeyP);
    for expected in CameraMode::ALL {
        assert_eq!(mode(&app), expected);
        frames(&mut app, 150);
        let from_bike = camera_from_bike(&mut app);
        let (near, far) = match expected {
            CameraMode::Behind => (8.0, 10.0),
            CameraMode::CloseUp => (4.0, 6.0),
            CameraMode::Far => (13.0, 16.0),
            CameraMode::ThreeQuarter => (6.0, 8.0),
            CameraMode::Above => (16.0, 18.0),
            CameraMode::Driver => (0.0, 2.0),
        };
        let away = from_bike.length();
        assert!((near..far).contains(&away), "{expected:?} is at {from_bike}, {away} m away");
        tap(&mut app, KeyCode::ArrowRight);
    }
}

#[test]
fn the_driver_sees_the_road_ahead_from_his_seat() {
    let mut app = new_app();
    app.insert_resource(CameraMode::Driver);
    frames(&mut app, 2);
    let from_bike = camera_from_bike(&mut app);
    assert!(from_bike.xz().length() < 0.5 && from_bike.y > 0.8, "his eyes are at {from_bike}");
    let ahead = *camera(&mut app).forward();
    assert!(ahead.z < -0.9 && ahead.x.abs() < 0.01, "he looks towards {ahead}");
}

#[test]
fn a_key_goes_to_the_next_camera_during_the_ride() {
    let mut app = new_app();
    tap(&mut app, KeyCode::KeyV);
    assert_eq!(mode(&app), CameraMode::CloseUp);
    assert!(!page_open(&app));
}

#[test]
fn the_keyboard_changes_every_setting() {
    let mut app = new_computer();
    tap(&mut app, KeyCode::Escape);
    let quality = app.world().resource::<QualityChoice>().tier;
    let turn_every_row = |app: &mut App, rows| {
        for _ in 0..rows {
            tap(app, KeyCode::ArrowRight);
            tap(app, KeyCode::ArrowDown);
        }
    };
    turn_every_row(&mut app, 5);
    tap(&mut app, KeyCode::Tab);
    turn_every_row(&mut app, 4);
    let world = app.world();
    let detail = ModelDetail { relief: Some(true), round: Some(true) };
    assert_eq!(*world.resource::<ModelDetail>(), detail);
    assert_eq!(*world.resource::<CameraMode>(), CameraMode::CloseUp);
    assert_eq!((quality, world.resource::<QualityChoice>().tier), (Quality::Medium, Quality::High));
    assert_eq!(
        world.resource::<LookSettings>(),
        &LookSettings { speed: 1.5, invert_vertical: true }
    );
    assert!(world.resource::<Halves>().swapped);
    assert_eq!(world.resource::<Spoken>().0, Language::En);
    assert!(world.resource::<Fullscreen>().0);
}

fn window_mode(app: &mut App) -> Option<WindowMode> {
    let window = window(app);
    app.world().get::<Window>(window).map(|window| window.mode)
}

const FULLSCREEN_ROW: Press = Press::Change { row: 2, forward: true };

#[test]
fn the_player_goes_to_the_full_screen_and_back_from_the_page() {
    let mut app = new_computer();
    assert_eq!(window_mode(&mut app), Some(WindowMode::Windowed), "every start is in a window");
    press(&mut app, Press::Open);
    press(&mut app, Press::Turn(Tab::Graphics));
    frames(&mut app, 2);
    let (at, _) = button(&mut app, FULLSCREEN_ROW);
    touch(&mut app, TouchPhase::Started, at);
    assert_eq!(window_mode(&mut app), Some(WindowMode::Windowed), "a browser refuses it so early");
    touch(&mut app, TouchPhase::Ended, at);
    assert!(matches!(window_mode(&mut app), Some(WindowMode::BorderlessFullscreen(_))));
    press(&mut app, FULLSCREEN_ROW);
    assert_eq!(window_mode(&mut app), Some(WindowMode::Windowed));
}

#[test]
fn the_page_is_a_rail_or_the_whole_screen() {
    let mut app = new_computer();
    press(&mut app, Press::Open);
    press(&mut app, Press::Turn(Tab::Graphics));
    frames(&mut app, 2);
    let panel = |app: &mut App| {
        let world = app.world_mut();
        let mut panels = world.query::<(&Name, &ComputedNode)>();
        let page = panels.iter(world).find(|(name, _)| name.as_str() == "Settings page");
        page.map(|(_, node)| node.size()).unwrap()
    };
    assert_eq!(panel(&mut app), Vec2::new(486.0, SCREEN.y));
    press(&mut app, FULLSCREEN_ROW);
    frames(&mut app, 2);
    assert_eq!(panel(&mut app), SCREEN);
}

#[test]
fn the_settings_open_on_the_first_start_and_go_back_to_it() {
    let store = MemoryQualityStore::default();
    let mut app = start(&store);
    press(&mut app, Press::Open);
    frames(&mut app, 2);
    assert!(page_open(&app) && !words(&mut app).contains(&"Qualité de l’image".into()));
    assert!(app.world().resource::<Time<Virtual>>().is_paused(), "no ride has started");
    press(&mut app, Press::Close);
    frames(&mut app, 2);
    assert!(words(&mut app).contains(&"Qualité de l’image".into()));
    assert_eq!(store.load(), None);
    press(&mut app, Press::Close);
    frames(&mut app, 2);
    assert!(!asks_first(&app) && !app.world().resource::<Time<Virtual>>().is_paused());
}

#[test]
fn a_device_without_a_choice_has_no_row_for_the_full_screen() {
    let mut app = new_app();
    tap(&mut app, KeyCode::Escape);
    tap(&mut app, KeyCode::Tab);
    frames(&mut app, 2);
    let world = app.world_mut();
    let mut arrows = world.query::<(&Press, &ComputedNode)>();
    let arrow = arrows.iter(world).find(|(press, _)| **press == FULLSCREEN_ROW);
    assert_eq!(arrow.map(|(_, node)| node.size()), Some(Vec2::ZERO));
    // From the picture to the relief.
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowRight);
    assert_eq!(app.world().resource::<ModelDetail>().relief, Some(true));
}

#[test]
fn the_page_frees_the_mouse_and_a_click_on_it_does_not_take_it_again() {
    let mut app = new_app();
    let window = window(&mut app);
    let click = |app: &mut App, at: Vec2| {
        app.world_mut().get_mut::<Window>(window).unwrap().set_cursor_position(Some(at));
        for state in [ButtonState::Pressed, ButtonState::Released] {
            let button = MouseButton::Left;
            app.world_mut().write_message(MouseButtonInput { button, state, window });
            app.update();
        }
    };
    click(&mut app, SCREEN / 2.0);
    assert!(app.world().resource::<Captured>().0);
    tap(&mut app, KeyCode::Escape);
    frames(&mut app, 2);
    assert!(!app.world().resource::<Captured>().0);
    assert!(app.world().get::<CursorOptions>(window).unwrap().visible);
    let (at, _) = button(&mut app, Press::Change { row: 0, forward: true });
    click(&mut app, at);
    assert_eq!(mode(&app), CameraMode::CloseUp);
    let (at, _) = button(&mut app, Press::Close);
    click(&mut app, at);
    assert!(!page_open(&app) && !app.world().resource::<Captured>().0);
}

/// The words that the player sees, in the order of the alphabet.
fn words(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    let mut texts = world.query::<(&Text, &InheritedVisibility)>();
    let seen = texts.iter(world).filter(|(_, visible)| visible.get());
    let mut words: Vec<_> = seen.map(|(text, _)| text.0.clone()).collect();
    words.sort();
    words
}

#[test]
fn the_hints_have_words_in_the_language_of_the_player_until_the_gesture_is_used() {
    let mut app = new_app();
    assert_eq!(words(&mut app), ["Glisser\u{a0}: tourner", "Maintenir\u{a0}: accélérer"]);
    app.insert_resource(Spoken(Language::En));
    touch(&mut app, TouchPhase::Started, SCREEN * 0.75);
    frames(&mut app, 2);
    assert_eq!(words(&mut app), ["Slide: brake", "Slide: steer"]);
}

#[test]
fn the_page_hides_the_words_of_the_hints() {
    let mut app = new_app();
    press(&mut app, Press::Open);
    frames(&mut app, 2);
    let words = words(&mut app);
    assert!(!words.iter().any(|text| text.contains("tourner")), "{words:?}");
}

fn map_open(app: &App) -> bool {
    app.world().resource::<Page>().shows_map()
}

#[test]
fn a_finger_makes_the_map_large_and_stops_the_ride() {
    let mut app = new_app();
    let ride = |app: &App| app.world().resource::<Time<Virtual>>().elapsed();
    press(&mut app, Press::OpenMap);
    assert!(map_open(&app) && !page_open(&app));
    let before = ride(&app);
    frames(&mut app, 30);
    assert_eq!((ride(&app), app.world().resource::<Controls>()), (before, &Controls::default()));
    press(&mut app, Press::Close);
    frames(&mut app, 2);
    assert!(!map_open(&app) && ride(&app) > before);
}

#[test]
fn a_key_opens_and_closes_the_map() {
    let mut app = new_app();
    for close in [KeyCode::KeyM, KeyCode::Escape] {
        tap(&mut app, KeyCode::KeyM);
        assert!(map_open(&app));
        tap(&mut app, close);
        assert!(!map_open(&app) && !page_open(&app), "{close:?}");
    }
}

#[test]
fn the_settings_page_hides_the_map() {
    let mut app = new_app();
    assert!(button(&mut app, Press::OpenMap).1);
    press(&mut app, Press::Open);
    frames(&mut app, 2);
    assert!(!button(&mut app, Press::OpenMap).1);
}

#[test]
fn a_shortcut_stays_on_the_map_at_the_next_start() {
    let store = MemoryStore::default();
    let shortcuts = |app: &App| {
        let map = benskin_sim::map::Map::first(1);
        let known = &app.world().resource::<Found>().0;
        map.streets.iter().filter(|street| known.road(street) == Some(Road::Shortcut)).count()
    };
    let mut app = app_with_map(store.clone());
    assert_eq!(shortcuts(&app), 0);
    let world = app.world_mut();
    let bike = world.query_filtered::<Entity, With<Bike>>().single(world).unwrap();
    // The smoothing may take it back to where the physics left it.
    let mut bike = world.entity_mut(bike);
    bike.remove_with_requires::<TransformInterpolation>();
    bike.get_mut::<Transform>().unwrap().translation = Vec3::new(-124.0, 1.0, 4.0);
    frames(&mut app, 2);
    // One lane, with each of its parts between two bends.
    let found = shortcuts(&app);
    assert!(found > 0);
    assert_eq!(shortcuts(&app_with_map(store)), found);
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

/// Reading the clues in the street must stay useful.
#[test]
fn the_map_never_shows_the_police() {
    let mut app = new_app();
    let before = on_the_map(&mut app);
    assert!(before.iter().filter(|(_, shows)| *shows).count() > 4, "{before:?}");
    let check = Check::new(Officer::Honest, 1.0);
    app.world_mut().spawn((check, Transform::from_xyz(7.0, 0.0, -60.0)));
    frames(&mut app, 5);
    assert_eq!(on_the_map(&mut app), before);
}

/// A start of the game that asks for a tier when `store` has none.
fn start(store: &MemoryQualityStore) -> App {
    app_with(store.clone(), MemoryStore::default(), true)
}

fn asks_first(app: &App) -> bool {
    app.world().resource::<Page>().asks_first()
}

#[test]
fn a_new_player_picks_a_tier_once_and_then_rides() {
    let store = MemoryQualityStore::default();
    let mut app = start(&store);
    assert!(asks_first(&app));
    assert!(app.world().resource::<Time<Virtual>>().is_paused());
    press(&mut app, Press::Pick(Quality::High));
    assert_eq!(app.world().resource::<QualityChoice>().tier, Quality::High);
    assert!(asks_first(&app), "the player may change their mind");
    press(&mut app, Press::Close);
    frames(&mut app, 2);
    assert!(!asks_first(&app) && !app.world().resource::<Time<Virtual>>().is_paused());
    assert!(!words(&mut app).iter().any(|text| text == "Jouer"), "the screen is still there");
    assert_eq!(store.load(), Some(Quality::High));
    assert!(!asks_first(&start(&store)));
}

#[test]
fn one_key_keeps_the_suggested_tier() {
    let store = MemoryQualityStore::default();
    let mut app = start(&store);
    tap(&mut app, KeyCode::Enter);
    assert!(!asks_first(&app));
    assert_eq!(store.load(), Some(Quality::Medium));
}

#[test]
fn the_first_start_speaks_english_too() {
    let mut app = start(&MemoryQualityStore::default());
    assert!(words(&mut app).contains(&"Qualité de l’image".into()));
    press(&mut app, Press::OtherLanguage);
    frames(&mut app, 2);
    assert!(words(&mut app).contains(&"Picture quality".into()));
}

#[test]
fn the_money_shows_when_it_changes_and_not_over_the_page() {
    let mut app = new_app();
    let shows = |app: &mut App, wanted: &str| words(app).iter().any(|text| text == wanted);
    let (cash, change) = ("12\u{a0}000", "+12\u{a0}000\u{a0}FCFA");
    assert!(!shows(&mut app, "0"), "a new player has no money to look at");
    app.world_mut().resource_mut::<Purse>().update(|wallet| wallet.cash += 12_000);
    frames(&mut app, 2);
    assert!(shows(&mut app, cash) && shows(&mut app, change));
    // The bike has not moved: the amount stays, and the change goes away after two seconds.
    frames(&mut app, 130);
    assert!(shows(&mut app, cash) && !shows(&mut app, change));
    press(&mut app, Press::Open);
    frames(&mut app, 2);
    assert!(!shows(&mut app, cash));
}

#[test]
fn the_map_shows_where_the_client_goes_only_while_one_sits_there() {
    let mut app = new_app();
    let signs = |app: &mut App| on_the_map(app).iter().filter(|(_, shows)| *shows).count();
    let before = signs(&mut app);
    let world = app.world_mut();
    let client = world.query_filtered::<Entity, With<Client>>().single(world).unwrap();
    app.world_mut().despawn(client);
    frames(&mut app, 2);
    assert_eq!(signs(&mut app), before - 1);
}

/// The middle and the width of the small map.
fn small_map(app: &mut App) -> (Vec2, f32) {
    let world = app.world_mut();
    let mut parts =
        world.query::<(&Press, &UiGlobalTransform, &ComputedNode, &InheritedVisibility)>();
    let map = parts.iter(world).find(|(press, .., seen)| **press == Press::OpenMap && seen.get());
    map.map_or((Vec2::NAN, 0.0), |(_, place, node, _)| (place.translation, node.size().x))
}

fn set(app: &mut App, change: impl FnOnce(&mut Dashboard)) {
    change(&mut app.world_mut().resource_mut::<Dashboard>());
    frames(app, 2);
}

#[test]
fn the_small_map_leaves_the_corners_to_the_thumbs_and_goes_where_a_computer_wants_it() {
    let mut app = new_app();
    let middle = SCREEN / 2.0;
    let touched = small_map(&mut app).0;
    assert!(touched.x < middle.x && touched.y < middle.y, "{touched}");
    // A key of the bike shows that the player has a keyboard.
    tap(&mut app, KeyCode::ArrowUp);
    frames(&mut app, 2);
    let at = small_map(&mut app).0;
    assert!(at.x < middle.x && at.y > middle.y, "{at}");
    set(&mut app, |dashboard| dashboard.map_place = MapPlace::BottomRight);
    let at = small_map(&mut app).0;
    assert!(at.x > middle.x && at.y > middle.y, "{at}");
    touch(&mut app, TouchPhase::Started, SCREEN * Vec2::new(0.8, 0.5));
    touch(&mut app, TouchPhase::Ended, SCREEN * Vec2::new(0.8, 0.5));
    frames(&mut app, 2);
    assert_eq!(small_map(&mut app).0, touched);
}

#[test]
fn the_player_resizes_and_hides_the_small_map_and_still_opens_the_large_one() {
    let mut app = new_app();
    let before = small_map(&mut app).1;
    set(&mut app, |dashboard| dashboard.map_size = Size::new(150));
    assert!((small_map(&mut app).1 / before - 1.5).abs() < 0.02);
    set(&mut app, |dashboard| dashboard.map = false);
    assert_eq!(small_map(&mut app).1, 0.0);
    tap(&mut app, KeyCode::KeyM);
    assert!(small_map(&mut app).1 > before);
}

#[test]
fn the_money_shows_always_or_never_and_grows() {
    let mut app = new_app();
    let zeros = |app: &mut App| words(app).iter().filter(|text| *text == "0").count();
    assert_eq!(zeros(&mut app), 0);
    set(&mut app, |dashboard| dashboard.money = MoneyShows::Always);
    assert_eq!(zeros(&mut app), 2, "cash and mobile money, and no change");
    set(&mut app, |dashboard| dashboard.money_size = Size::new(200));
    assert_eq!(zeros(&mut app), 2);
    set(&mut app, |dashboard| dashboard.money = MoneyShows::Never);
    app.world_mut().resource_mut::<Purse>().update(|wallet| wallet.cash += 12_000);
    frames(&mut app, 2);
    assert!(!words(&mut app).iter().any(|text| text.contains("12")));
}

#[test]
fn a_player_hides_the_hints() {
    let mut app = new_app();
    assert_eq!(words(&mut app).len(), 2);
    set(&mut app, |dashboard| dashboard.hints = false);
    assert!(words(&mut app).is_empty());
}

/// Opens the map over the whole screen. The street under the bike goes up and down in its middle.
fn open_map(app: &mut App) {
    press(app, Press::OpenMap);
    frames(app, 2);
}

fn picked(app: &App) -> Option<Vec2> {
    app.world().resource::<Found>().0.picked().map(Vec2::from)
}

fn tap_at(app: &mut App, at: Vec2) {
    touch(app, TouchPhase::Started, at);
    touch(app, TouchPhase::Ended, at);
}

#[test]
fn the_map_covers_the_whole_screen_and_its_words_fit() {
    let mut app = new_app();
    open_map(&mut app);
    let (at, width) = small_map(&mut app);
    assert_eq!((at, width), (SCREEN / 2.0, SCREEN.x));
    let words = words(&mut app);
    for wanted in ["En pause", "Déjà visité"] {
        assert!(words.iter().any(|text| text == wanted), "{wanted} in {words:?}");
    }
}

#[test]
fn a_tap_on_the_large_map_picks_a_point_and_a_second_one_takes_it_away() {
    let mut app = new_app();
    open_map(&mut app);
    assert_eq!(picked(&app), None, "the finger that opened the map picks nothing");
    let ahead = SCREEN * Vec2::new(0.5, 0.35);
    tap_at(&mut app, ahead);
    let at = picked(&app).unwrap();
    assert!(at.x == 0.0 && at.y < -30.0, "{at} is not ahead on the street");
    tap_at(&mut app, ahead);
    assert_eq!(picked(&app), None);
}

#[test]
fn a_finger_that_moves_the_map_picks_nothing() {
    let mut app = new_app();
    open_map(&mut app);
    let from = SCREEN / 2.0;
    touch(&mut app, TouchPhase::Started, from);
    touch(&mut app, TouchPhase::Moved, from + Vec2::Y * 60.0);
    touch(&mut app, TouchPhase::Ended, from + Vec2::Y * 60.0);
    assert_eq!(picked(&app), None);
    // What was above the middle is there now.
    tap_at(&mut app, from);
    assert!(picked(&app).is_some_and(|at| at.y < -30.0), "{:?}", picked(&app));
}

#[test]
fn no_button_on_the_large_map_covers_another_one() {
    let mut app = new_app();
    open_map(&mut app);
    let world = app.world_mut();
    let mut parts = world.query::<(
        &UiGlobalTransform,
        &ComputedNode,
        &InheritedVisibility,
        Option<&Press>,
        Option<&Tool>,
    )>();
    let buttons: Vec<Rect> = parts
        .iter(world)
        .filter(|(.., seen, press, tool)| {
            seen.get() && (tool.is_some() || press.is_some_and(|press| *press != Press::OpenMap))
        })
        .map(|(place, node, ..)| Rect::from_center_size(place.translation, node.size()))
        .collect();
    assert_eq!(buttons.len(), 5, "back, settings, two to zoom and one to the driver");
    for (number, one) in buttons.iter().enumerate() {
        for other in &buttons[number + 1..] {
            assert!(one.intersect(*other).is_empty(), "{one:?} and {other:?}");
        }
    }
}

#[test]
fn the_buttons_on_the_large_map_pick_nothing() {
    let mut app = new_app();
    open_map(&mut app);
    for wanted in [Tool::Closer, Tool::Farther, Tool::ToMe] {
        let world = app.world_mut();
        let mut tools = world.query::<(&Tool, &UiGlobalTransform)>();
        let place = tools.iter(world).find(|(tool, _)| **tool == wanted).unwrap().1.translation;
        tap_at(&mut app, place);
        assert_eq!(picked(&app), None, "{wanted:?}");
    }
}

#[test]
fn a_player_without_a_pointer_moves_the_map_and_picks_its_middle() {
    let mut app = new_app();
    open_map(&mut app);
    tap(&mut app, KeyCode::Space);
    assert_eq!(picked(&app), None, "the driver is there already");
    let window = window(&mut app);
    let key = |state| KeyboardInput {
        key_code: KeyCode::ArrowUp,
        logical_key: Key::Unidentified(NativeKey::Unidentified),
        state,
        text: None,
        repeat: false,
        window,
    };
    app.world_mut().write_message(key(ButtonState::Pressed));
    frames(&mut app, 12);
    app.world_mut().write_message(key(ButtonState::Released));
    tap(&mut app, KeyCode::Space);
    assert!(map_open(&app));
    let at = picked(&app).unwrap();
    assert!(at.x == 0.0 && at.y < -30.0, "{at}");
}

#[test]
fn a_stop_marks_the_place_and_the_ridden_road_stays_at_the_next_start() {
    let store = MemoryStore::default();
    let mut app = app_with_map(store.clone());
    let kiosk = Vec2::from(benskin_sim::map::KIOSK);
    let world = app.world_mut();
    let rider = world.query_filtered::<Entity, With<Bike>>().single(world).unwrap();
    // The smoothing may take it back to where the physics left it.
    world.entity_mut(rider).remove_with_requires::<TransformInterpolation>();
    let mut bike = world.query_filtered::<(&mut Transform, &mut LinearVelocity), With<Bike>>();
    let (mut place, mut speed) = bike.single_mut(world).unwrap();
    place.translation = Vec3::new(kiosk.x - 6.0, 1.0, kiosk.y);
    speed.z = -6.0;
    app.update();
    let world = app.world_mut();
    bike.single_mut(world).unwrap().1.0 = Vec3::ZERO;
    frames(&mut app, 3);
    let next = app_with_map(store);
    let known = &next.world().resource::<Found>().0;
    assert_eq!(known.visited().map(Vec2::from).collect::<Vec<_>>(), [kiosk]);
    assert!(known.ridden().len() > 0);
}

/// Whether the page has a row with these words.
fn has_row(app: &mut App, label: &str) -> bool {
    words(app).iter().any(|text| text == label)
}

#[test]
fn a_finger_opens_the_dashboard_and_sees_each_change_beside_the_page() {
    let mut app = new_app();
    press(&mut app, Press::Open);
    frames(&mut app, 2);
    assert_eq!(small_map(&mut app).1, 0.0, "the settings hide the map");
    press(&mut app, Press::Turn(Tab::Dashboard));
    frames(&mut app, 2);
    let (at, before) = small_map(&mut app);
    let page = app.world().resource::<Page>();
    assert!(page.is_open() && at.x > SCREEN.x / 2.0 && before > 0.0, "{at} {before}");
    // The first row of the dashboard is the map, after the seven rows of the game and the graphics.
    press(&mut app, Press::Change { row: 7, forward: true });
    frames(&mut app, 2);
    assert!(small_map(&mut app).1 > before);
    for _ in 0..3 {
        press(&mut app, Press::Change { row: 7, forward: false });
    }
    frames(&mut app, 2);
    assert_eq!(small_map(&mut app).1, 0.0);
    assert!(!app.world().resource::<Dashboard>().map);
}

#[test]
fn a_keyboard_goes_to_the_dashboard_and_places_the_map() {
    let mut app = new_app();
    tap(&mut app, KeyCode::ArrowUp);
    tap(&mut app, KeyCode::Escape);
    tap(&mut app, KeyCode::Tab);
    tap(&mut app, KeyCode::Tab);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowRight);
    assert_eq!(app.world().resource::<Dashboard>().map_place, MapPlace::BottomRight);
    tap(&mut app, KeyCode::ArrowUp);
    tap(&mut app, KeyCode::ArrowUp);
    tap(&mut app, KeyCode::ArrowRight);
    assert!(!app.world().resource::<Dashboard>().faces, "the last row comes after the first");
}

#[test]
fn a_player_with_a_touchscreen_has_no_place_to_choose_for_the_map() {
    let mut app = new_app();
    press(&mut app, Press::Open);
    press(&mut app, Press::Turn(Tab::Dashboard));
    frames(&mut app, 2);
    let world = app.world_mut();
    let mut arrows = world.query::<(&Press, &ComputedNode)>();
    let row = |wanted| {
        let wanted = Press::Change { row: wanted, forward: true };
        arrows.iter(world).find(|(press, _)| **press == wanted).map(|(_, node)| node.size().y)
    };
    let mut row = row;
    assert_eq!(row(8), Some(0.0));
    assert!(row(9).is_some_and(|height| height >= 43.0));
    assert!(has_row(&mut app, "Tableau"));
}

fn ride_time(app: &App) -> Duration {
    app.world().resource::<Time<Virtual>>().elapsed()
}

fn takes_pictures(app: &App) -> bool {
    app.world().resource::<Page>().takes_pictures()
}

/// Holds a key for this many frames.
fn hold(app: &mut App, key: KeyCode, count: u32) {
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
    frames(app, count);
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(key);
    app.update();
}

/// Moves the mouse sideways while its left button is down.
fn drag(app: &mut App, from: Vec2, by: f32) {
    let window = window(app);
    if let Some(mut window) = app.world_mut().get_mut::<Window>(window) {
        window.set_cursor_position(Some(from));
    }
    let button = MouseButton::Left;
    app.world_mut().write_message(MouseButtonInput { button, state: ButtonState::Pressed, window });
    app.update();
    app.world_mut().write_message(MouseMotion { delta: Vec2::X * by });
    app.update();
    app.world_mut().write_message(MouseButtonInput {
        button,
        state: ButtonState::Released,
        window,
    });
    app.update();
}

#[test]
fn the_picture_mode_stops_the_ride_and_leaves_only_its_own_buttons() {
    let mut app = new_computer();
    press(&mut app, Press::OpenPhoto);
    let before = ride_time(&app);
    frames(&mut app, 30);
    assert!(takes_pictures(&app));
    assert_eq!((ride_time(&app), app.world().resource::<Controls>()), (before, &default()));
    for gone in [Press::Open, Press::OpenMap, Press::OpenPhoto] {
        assert!(!button(&mut app, gone).1, "{gone:?} still shows");
    }
    assert!(button(&mut app, Press::Shoot).1);
    press(&mut app, Press::Close);
    frames(&mut app, 2);
    assert!(!takes_pictures(&app) && ride_time(&app) > before);
}

#[test]
fn the_player_flies_the_camera_and_the_ride_takes_it_back() {
    let mut app = new_computer();
    frames(&mut app, 120);
    tap(&mut app, KeyCode::KeyF);
    let (start, bike) = (camera(&mut app), camera_from_bike(&mut app));
    hold(&mut app, KeyCode::ArrowRight, 60);
    let side = camera(&mut app).translation - start.translation;
    assert!(side.dot(*start.right()) > 1.0, "it went {side}");
    // The mouse turns it, and the street follows the cursor.
    drag(&mut app, SCREEN / 4.0, 100.0);
    assert!(camera(&mut app).forward().dot(*start.right()) < -0.1);
    tap(&mut app, KeyCode::Escape);
    frames(&mut app, 2);
    let back = camera_from_bike(&mut app);
    assert!(!page_open(&app) && back.distance(bike) < 0.5, "{back} is not {bike}");
}

#[test]
fn the_camera_does_not_fly_through_the_ground_or_a_wall() {
    let mut app = new_computer();
    frames(&mut app, 60);
    tap(&mut app, KeyCode::KeyF);
    let start = camera(&mut app).translation;
    let wall = start + Vec3::X * 3.0;
    app.world_mut().spawn((
        RigidBody::Static,
        Collider::cuboid(1.0, 50.0, 50.0),
        Position(wall),
        Transform::from_translation(wall),
    ));
    // The physics learns of the wall in the ride.
    tap(&mut app, KeyCode::KeyF);
    frames(&mut app, 5);
    tap(&mut app, KeyCode::KeyF);
    hold(&mut app, KeyCode::ArrowRight, 120);
    let at = camera(&mut app).translation;
    assert!(at.x > start.x + 1.0 && at.x < wall.x - 0.7, "{at} beside a wall at {wall}");
    hold(&mut app, KeyCode::KeyC, 180);
    let low = camera(&mut app).translation.y;
    assert!((0.2..0.5).contains(&low), "{low} m above the ground");
}

#[test]
fn nothing_lies_over_the_picture() {
    let mut app = new_computer();
    tap(&mut app, KeyCode::KeyF);
    frames(&mut app, 2);
    assert!(!words(&mut app).is_empty());
    let (at, _) = button(&mut app, Press::Shoot);
    touch(&mut app, TouchPhase::Started, at);
    let world = app.world_mut();
    assert_eq!(world.query::<&Screenshot>().iter(world).count(), 1);
    assert_eq!(words(&mut app), [""; 0]);
    touch(&mut app, TouchPhase::Ended, at);
    assert!(button(&mut app, Press::Shoot).1, "the buttons come back");
}

#[test]
fn a_click_brings_the_hidden_buttons_back_and_a_drag_does_not() {
    let mut app = new_computer();
    tap(&mut app, KeyCode::KeyF);
    frames(&mut app, 2);
    press(&mut app, Press::HideButtons);
    frames(&mut app, 2);
    assert_eq!(words(&mut app), [""; 0]);
    drag(&mut app, SCREEN / 4.0, 60.0);
    frames(&mut app, 2);
    assert_eq!(words(&mut app), [""; 0]);
    drag(&mut app, SCREEN / 4.0, 0.0);
    frames(&mut app, 2);
    assert!(button(&mut app, Press::Shoot).1);
}

/// The browser version and the Android app do not add the mode.
#[test]
fn a_phone_or_a_browser_has_no_picture_mode() {
    let mut app = new_app();
    assert!(!button(&mut app, Press::OpenPhoto).1);
    tap(&mut app, KeyCode::KeyF);
    assert!(!takes_pictures(&app) && !app.world().resource::<Time<Virtual>>().is_paused());
}

#[test]
fn a_finger_sets_the_volumes_in_their_own_tab() {
    let mut app = new_app();
    press(&mut app, Press::Open);
    press(&mut app, Press::Turn(Tab::Sound));
    frames(&mut app, 2);
    // The volumes come after the seven rows of the game and the graphics, and the seven of the dashboard.
    press(&mut app, Press::Change { row: 16, forward: false });
    press(&mut app, Press::Change { row: 14, forward: true });
    assert_eq!(*app.world().resource::<Volumes>(), Volumes { radio: 0.75, ..Volumes::default() });
}

#[test]
fn a_keyboard_goes_to_the_volumes() {
    let mut app = new_app();
    tap(&mut app, KeyCode::Escape);
    for _ in 0..3 {
        tap(&mut app, KeyCode::Tab);
    }
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowLeft);
    assert_eq!(*app.world().resource::<Volumes>(), Volumes { street: 0.75, ..Volumes::default() });
}
