//! The page that changes the keys and the buttons.

use benskin::bindings::{Action, Bindings, Column, Input, PadPart};
use bevy::input::gamepad::{
    GamepadConnection, GamepadConnectionEvent, RawGamepadButtonChangedEvent, RawGamepadEvent,
};

use super::*;

/// The place of the row that opens the page.
const ROW: usize = 20;

fn held(app: &App, action: Action, column: Column) -> Option<Input> {
    app.world().resource::<Bindings>().at(action, column)
}

fn key_of(app: &App, action: Action) -> Option<Input> {
    held(app, action, Column::Key)
}

fn on_controls(app: &App) -> bool {
    app.world().resource::<Page>().changes_controls()
}

fn on_overview(app: &App) -> bool {
    app.world().resource::<Page>().shows_overview()
}

fn open(app: &mut App) {
    press(app, Press::Open);
    frames(app, 2);
    press(app, Press::Change { row: ROW, forward: true });
    frames(app, 2);
    press(app, Press::ChangeControls);
    frames(app, 2);
    assert!(on_controls(app));
}

fn throttle_of(app: &mut App, key: KeyCode) -> f32 {
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
    app.update();
    let throttle = app.world().resource::<Controls>().throttle;
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(key);
    app.update();
    throttle
}

#[test]
fn a_player_gives_the_throttle_another_key_and_rides_with_it() {
    let mut app = new_app();
    open(&mut app);
    press(&mut app, Press::Bind(Action::Accelerate, Column::Key));
    tap(&mut app, KeyCode::KeyI);
    assert_eq!(key_of(&app, Action::Accelerate), Some(Input::Key(KeyCode::KeyI)));
    press(&mut app, Press::Close);
    assert!(on_overview(&app), "it goes back to the overview");
    press(&mut app, Press::Close);
    assert!(page_open(&app) && !on_overview(&app), "then to the settings");
    press(&mut app, Press::Close);
    frames(&mut app, 2);
    assert_eq!(throttle_of(&mut app, KeyCode::KeyI), 1.0);
    assert_eq!(throttle_of(&mut app, KeyCode::ArrowUp), 0.0);
}

#[test]
fn a_key_that_another_action_has_needs_a_second_press() {
    let mut app = new_app();
    open(&mut app);
    press(&mut app, Press::Bind(Action::Accelerate, Column::Key));
    tap(&mut app, KeyCode::KeyL);
    assert_eq!(key_of(&app, Action::Accelerate), Some(Input::Key(KeyCode::ArrowUp)));
    let told = words(&mut app);
    assert!(
        told.iter().any(|words| words.contains("L sert à") && words.contains("Phare")),
        "{told:?}"
    );
    tap(&mut app, KeyCode::KeyL);
    assert_eq!(key_of(&app, Action::Accelerate), Some(Input::Key(KeyCode::KeyL)));
    assert_eq!(key_of(&app, Action::Lamp), Some(Input::Key(KeyCode::ArrowUp)));
}

#[test]
fn a_key_that_always_does_the_same_stays_and_does_nothing_now() {
    let mut app = new_app();
    let tier = app.world().resource::<QualityChoice>().tier;
    open(&mut app);
    press(&mut app, Press::Bind(Action::Accelerate, Column::Key));
    tap(&mut app, KeyCode::Digit1);
    assert_eq!(key_of(&app, Action::Accelerate), Some(Input::Key(KeyCode::ArrowUp)));
    assert_eq!(app.world().resource::<QualityChoice>().tier, tier);
}

#[test]
fn escape_gives_up_then_goes_back_one_page_at_a_time() {
    let mut app = new_app();
    open(&mut app);
    press(&mut app, Press::Bind(Action::Accelerate, Column::Key));
    tap(&mut app, KeyCode::Escape);
    assert!(on_controls(&app));
    tap(&mut app, KeyCode::Escape);
    assert!(on_overview(&app));
    tap(&mut app, KeyCode::Escape);
    assert!(page_open(&app) && !on_overview(&app));
    tap(&mut app, KeyCode::Escape);
    assert!(!page_open(&app));
}

#[test]
fn the_first_controls_come_back_with_a_pointer_alone_whatever_the_keys_do() {
    let mut app = new_app();
    {
        // Every menu key now rides, and the settings have no key.
        let mut bindings = app.world_mut().resource_mut::<Bindings>();
        bindings.put(Action::Accelerate, Column::Key, Input::Key(KeyCode::Enter));
        bindings.put(Action::Brake, Column::Key, Input::Key(KeyCode::Tab));
        bindings.put(Action::Settings, Column::Key, Input::Key(KeyCode::Insert));
    }
    tap(&mut app, KeyCode::Escape);
    assert!(page_open(&app), "Escape always opens the settings");
    tap(&mut app, KeyCode::Enter);
    assert!(!page_open(&app), "Enter still closes them");
    open(&mut app);
    press(&mut app, Press::FirstControls);
    assert_eq!(*app.world().resource::<Bindings>(), Bindings::default());
}

#[test]
fn the_keyboard_alone_changes_a_key() {
    let mut app = new_app();
    tap(&mut app, KeyCode::Escape);
    tap(&mut app, KeyCode::ArrowUp);
    tap(&mut app, KeyCode::Enter);
    assert!(on_overview(&app), "the last row opens the overview");
    tap(&mut app, KeyCode::Enter);
    assert!(on_controls(&app));
    tap(&mut app, KeyCode::Tab);
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::ArrowRight);
    tap(&mut app, KeyCode::Enter);
    tap(&mut app, KeyCode::KeyB);
    let look_back = held(&app, Action::LookBack, Column::OtherKey);
    assert_eq!(look_back, Some(Input::Key(KeyCode::KeyB)));
}

fn pad_button(app: &mut App, pad: Entity, button: GamepadButton) {
    for value in [1.0, 0.0] {
        let event = RawGamepadButtonChangedEvent::new(pad, button, value);
        app.world_mut().write_message(RawGamepadEvent::Button(event));
        app.update();
    }
}

#[test]
fn a_gamepad_alone_changes_its_own_buttons() {
    let mut app = new_app();
    let pad = app.world_mut().spawn_empty().id();
    let connection =
        GamepadConnection::Connected { name: "test pad".into(), vendor_id: None, product_id: None };
    app.world_mut().write_message(GamepadConnectionEvent::new(pad, connection));
    app.update();
    use GamepadButton::{DPadRight, DPadUp, East, South, Start};
    for button in [Start, DPadUp, South, South] {
        pad_button(&mut app, pad, button);
    }
    assert!(on_controls(&app));
    // The turbo has this button, so the page asks for a second press.
    for button in [DPadRight, DPadRight, South, South, South] {
        pad_button(&mut app, pad, button);
    }
    let throttle = held(&app, Action::Accelerate, Column::Pad);
    assert_eq!(throttle, Some(Input::Pad(PadPart::Button(South))));
    for _ in 0..3 {
        pad_button(&mut app, pad, East);
    }
    assert!(!page_open(&app));
    let event = RawGamepadButtonChangedEvent::new(pad, South, 1.0);
    app.world_mut().write_message(RawGamepadEvent::Button(event));
    app.update();
    assert_eq!(app.world().resource::<Controls>().throttle, 1.0);
}

#[test]
fn a_key_shows_every_control_during_the_ride_and_goes_back_to_it() {
    let mut app = new_app();
    tap(&mut app, KeyCode::KeyC);
    frames(&mut app, 2);
    assert!(on_overview(&app) && !app.world().resource::<Time<Virtual>>().is_paused());
    press(&mut app, Press::Read(Sheet::Keys));
    frames(&mut app, 2);
    let seen = words(&mut app);
    for wanted in ["Accélérer", "↑", "Klaxon", "Espace", "F2"] {
        assert!(seen.iter().any(|words| words == wanted), "{wanted} in {seen:?}");
    }
    tap(&mut app, KeyCode::KeyC);
    assert!(!page_open(&app));
}

#[test]
fn a_finger_opens_the_controls_of_the_thumbs() {
    let mut app = new_app();
    press(&mut app, Press::OpenOverview);
    frames(&mut app, 2);
    assert!(words(&mut app).contains(&"Tenir à droite".into()));
    press(&mut app, Press::Close);
    assert!(!page_open(&app), "it goes back to the ride");
}
