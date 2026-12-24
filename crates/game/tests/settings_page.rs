//! Opens the settings page and changes the camera, without a window.

use std::time::Duration;

use benskin::{
    SimulationPlugin,
    bike::{Bike, Controls},
    camera::CameraMode,
    ground::Shape,
    hud::{HintWordsPlugin, HudPlugin},
    look::{Captured, LookPlugin, LookSettings, MemoryLookStore},
    quality::{MemoryQualityStore, QualityChoice, QualityPlugin},
    settings::{SettingsPlugin, Spoken},
    settings_page::{Page, Press, SettingsPagePlugin},
    store::MemoryStore,
    touch::Halves,
    view::ViewPlugin,
};
use benskin_sim::{quality::Quality, relief::Relief, story::Language};
use bevy::{
    a11y::AccessibilityPlugin,
    camera::CameraPlugin,
    gizmos::GizmoAsset,
    input::{
        ButtonState, InputPlugin,
        keyboard::{Key, KeyboardInput, NativeKey},
        mouse::MouseButtonInput,
        touch::{TouchInput, TouchPhase},
    },
    mesh::MeshPlugin,
    prelude::*,
    text::TextPlugin,
    time::TimeUpdateStrategy,
    ui::{UiGlobalTransform, UiPlugin},
    window::{CursorOptions, PrimaryWindow, WindowResolution},
};

const SCREEN: Vec2 = Vec2::new(844.0, 390.0);

/// The whole game but its window, on flat ground, with a bike that stands still.
fn new_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin))
        .add_plugins((AssetPlugin::default(), ImagePlugin::default(), CameraPlugin))
        .add_plugins(MeshPlugin)
        .init_asset::<StandardMaterial>()
        .init_asset::<GizmoAsset>()
        .init_asset::<TextureAtlasLayout>()
        .add_plugins((AccessibilityPlugin, TextPlugin, UiPlugin))
        .add_plugins((
            SimulationPlugin,
            ViewPlugin,
            HudPlugin,
            LookPlugin::new(MemoryLookStore::default()),
            QualityPlugin::new(MemoryQualityStore::default()),
            SettingsPlugin::new(MemoryStore::default()),
            SettingsPagePlugin,
            HintWordsPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
        .insert_resource(Shape(Relief::flat()));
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
    let window = window(app);
    app.world_mut().write_message(TouchInput { phase, position, window, force: None, id: 1 });
    app.update();
}

/// The middle of what does `wanted` when the player presses it, and whether it shows.
fn button(app: &mut App, wanted: Press) -> (Vec2, bool) {
    let world = app.world_mut();
    let mut buttons = world.query::<(&Press, &UiGlobalTransform, &InheritedVisibility)>();
    let found = buttons.iter(world).find(|(press, ..)| **press == wanted);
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

#[test]
fn the_ride_stops_while_the_page_is_open() {
    let mut app = new_app();
    let ride = |app: &App| app.world().resource::<Time<Virtual>>().elapsed();
    tap(&mut app, KeyCode::Escape);
    let before = ride(&app);
    frames(&mut app, 30);
    assert_eq!(ride(&app), before);
    tap(&mut app, KeyCode::Escape);
    frames(&mut app, 2);
    assert!(ride(&app) > before);
}

#[test]
fn the_button_shows_only_while_the_bike_has_stopped() {
    let mut app = new_app();
    assert!(button(&mut app, Press::Open).1);
    touch(&mut app, TouchPhase::Started, SCREEN * 0.75);
    frames(&mut app, 90);
    assert!(!button(&mut app, Press::Open).1);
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
    let mut app = new_app();
    tap(&mut app, KeyCode::Escape);
    let quality = app.world().resource::<QualityChoice>().0;
    for _ in 0..6 {
        tap(&mut app, KeyCode::ArrowRight);
        tap(&mut app, KeyCode::ArrowDown);
    }
    let world = app.world();
    assert_eq!(*world.resource::<CameraMode>(), CameraMode::CloseUp);
    assert_eq!((quality, world.resource::<QualityChoice>().0), (Quality::Medium, Quality::High));
    assert_eq!(
        world.resource::<LookSettings>(),
        &LookSettings { speed: 1.5, invert_vertical: true }
    );
    assert!(world.resource::<Halves>().swapped);
    assert_eq!(world.resource::<Spoken>().0, Language::En);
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
