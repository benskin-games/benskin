use std::collections::BTreeSet;

use bevy::input::gamepad::GamepadInput;

use super::{fixed::job, *};
use crate::{adapters::MemoryStore, bike::Controls, look::Pad, ports::TextStore};

fn key(key: KeyCode) -> Input {
    Input::Key(key)
}

fn button(button: GamepadButton) -> Input {
    Input::Pad(PadPart::Button(button))
}

/// Everything that these controls use.
fn used(bindings: &Bindings) -> Vec<Input> {
    let boxes = |action| Column::ALL.map(|column| bindings.at(action, column));
    Action::ALL.into_iter().flat_map(boxes).flatten().collect()
}

/// Controls that share nothing with the first ones.
fn others() -> Bindings {
    use GamepadButton::{DPadLeft, DPadRight, East, LeftTrigger, RightTrigger, South};
    let mut bindings = Bindings::default();
    let changes = [
        (Action::Accelerate, KeyCode::KeyI, South),
        (Action::Brake, KeyCode::KeyK, East),
        (Action::SteerLeft, KeyCode::KeyJ, DPadLeft),
        (Action::SteerRight, KeyCode::Semicolon, DPadRight),
        (Action::Horn, KeyCode::KeyB, RightTrigger),
        (Action::ChangeSeat, KeyCode::KeyU, LeftTrigger),
    ];
    for (action, its_key, its_button) in changes {
        bindings.put(action, Column::Key, key(its_key));
        bindings.put(action, Column::Pad, button(its_button));
    }
    bindings
}

#[test]
fn no_two_actions_share_anything_at_the_first_start() {
    let first = Bindings::default();
    for input in used(&first) {
        assert_eq!(used(&first).iter().filter(|other| **other == input).count(), 1, "{input:?}");
        if let Input::Key(key) = input {
            assert_eq!(job(key, Language::Fr), None, "{key:?}");
        }
    }
}

#[test]
fn a_key_that_changes_hands_leaves_the_old_one_behind() {
    let mut bindings = Bindings::default();
    bindings.put(Action::Horn, Column::Key, key(KeyCode::KeyL));
    assert_eq!(bindings.at(Action::Horn, Column::Key), Some(key(KeyCode::KeyL)));
    assert_eq!(bindings.at(Action::Lamp, Column::Key), Some(key(KeyCode::Space)));
}

#[test]
fn a_stick_never_goes_to_what_only_a_button_can_do() {
    let mut bindings = Bindings::default();
    bindings.put(Action::SteerLeft, Column::Pad, button(GamepadButton::DPadLeft));
    assert_eq!(bindings.at(Action::Lamp, Column::Pad), None);
}

#[test]
fn a_whole_ride_works_with_other_keys_and_the_first_ones_do_nothing() {
    let bindings = others();
    let first = Bindings::default();
    let rides = |held: &[Action], from: &Bindings| {
        let mut keys = ButtonInput::default();
        held.iter().flat_map(|action| from.keys_of(*action)).for_each(|key| keys.press(key));
        crate::view::keyboard_controls(&keys, &bindings)
    };
    let left = [Action::Accelerate, Action::SteerLeft];
    let keys = bindings.keys.map(|[key, _]| [key, None]);
    let new = Bindings { keys, ..default() };
    assert_eq!(rides(&left, &new), Controls { throttle: 1.0, steer: 1.0 });
    let right = [Action::Brake, Action::SteerRight];
    assert_eq!(rides(&right, &new), Controls { throttle: -1.0, steer: -1.0 });

    let mut keys = ButtonInput::default();
    keys.press(KeyCode::ArrowUp);
    assert_eq!(first.at(Action::Accelerate, Column::Key), Some(key(KeyCode::ArrowUp)));
    assert_eq!(crate::view::keyboard_controls(&keys, &bindings), Controls::default());
}

#[test]
fn a_whole_ride_works_with_other_buttons() {
    let bindings = others();
    let holding = |buttons: &[GamepadButton]| {
        let mut gamepad = Gamepad::default();
        for button in buttons {
            gamepad.analog_mut().set(GamepadInput::Button(*button), 1.0);
        }
        gamepad
    };
    let gamepad = holding(&[GamepadButton::South, GamepadButton::DPadRight]);
    let pad = Pad::read(&gamepad, &bindings);
    assert!(pad.used());
    assert_eq!(pad.controls(), Controls { throttle: 1.0, steer: -1.0 });
    let steps = pad.steps();
    assert!(steps.right > 0.5 && steps.ahead > 0.5, "the same buttons walk: {steps:?}");
    assert!(bindings.asks(Action::ChangeSeat, &press(KeyCode::KeyU), []));

    let old = holding(&[GamepadButton::RightTrigger2]);
    assert_eq!(Pad::read(&old, &bindings).controls(), Controls::default());
}

fn press(key: KeyCode) -> ButtonInput<KeyCode> {
    let mut keys = ButtonInput::default();
    keys.press(key);
    keys
}

#[test]
fn the_stick_that_steers_does_not_look_around() {
    let mut bindings = Bindings::default();
    assert_eq!(
        (bindings.steers_with(), bindings.looks_with()),
        (Some(Side::Left), Some(Side::Right))
    );
    for (action, toward) in [(Action::SteerLeft, Toward::Left), (Action::SteerRight, Toward::Right)]
    {
        bindings.put(action, Column::Pad, Input::Pad(PadPart::Stick(Side::Right, toward)));
    }
    assert_eq!(
        (bindings.steers_with(), bindings.looks_with()),
        (Some(Side::Right), Some(Side::Left))
    );
}

#[test]
fn the_controls_come_back_at_the_next_start() {
    let store = MemoryStore::default();
    let start = || {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, BindingsPlugin::new(store.clone())));
        app.update();
        app
    };
    let mut app = start();
    app.update();
    assert_eq!(store.load(), None, "a start without a change saves nothing");
    let mut wanted = others();
    wanted.learn(KeyCode::KeyW, 'Z');
    *app.world_mut().resource_mut::<Bindings>() = wanted.clone();
    app.update();
    assert_eq!(*start().world().resource::<Bindings>(), wanted);
}

#[test]
fn a_text_that_cannot_be_read_gives_the_first_controls() {
    let whole = others().to_text();
    assert_eq!(Bindings::from_text(&whole), Some(others()));
    for text in ["", "noise", "horn KeyB", "horn Banana - -", "horn - - Banana", "drone KeyB - -"] {
        assert_eq!(Bindings::from_text(text), None, "{text}");
    }
    assert_eq!(Bindings::from_text("horn KeyB - -\nlamp KeyB - -"), None, "two share a key");
    assert_eq!(Bindings::from_text("lamp - - LeftStickUp"), None, "a stick switches no lamp");
}

#[test]
fn an_action_from_a_newer_or_an_older_version_does_no_harm() {
    let read = Bindings::from_text("fly KeyQ - -\nhorn KeyL - -\n").unwrap();
    assert_eq!(read.at(Action::Horn, Column::Key), Some(key(KeyCode::KeyL)));
    assert_eq!(read.at(Action::Lamp, Column::Key), None, "the horn has its key");
    assert_eq!(read.at(Action::Lamp, Column::Pad), Some(button(GamepadButton::DPadLeft)));
    assert_eq!(read.at(Action::Map, Column::Key), Some(key(KeyCode::KeyM)));
}

#[test]
fn each_key_and_button_has_its_own_name() {
    for language in Language::ALL {
        let keys: Vec<_> = choosable().map(|key| key_name(key, None, language)).collect();
        assert!(!keys.contains(&"?".into()));
        assert_eq!(keys.iter().collect::<BTreeSet<_>>().len(), keys.len());
        let parts = PadPart::ALL.map(|part| part.name(language));
        assert!(!parts.contains(&"?"));
        assert_eq!(BTreeSet::from(parts).len(), parts.len());
        let actions = Action::ALL.map(|action| action.name(language));
        assert_eq!(BTreeSet::from(actions).len(), actions.len());
    }
}

#[test]
fn a_key_has_the_name_that_the_players_keyboard_gives_it() {
    use bevy::input::keyboard::Key;
    let types = |key, text: &str, shift| typed_name(key, &Key::Character(text.into()), shift);
    assert_eq!(types(KeyCode::KeyW, "z", false), Some('Z'));
    assert_eq!(types(KeyCode::KeyW, "Z", true), Some('Z'));
    assert_eq!(types(KeyCode::Comma, "?", true), None, "its second sign");
    assert_eq!(types(KeyCode::KeyW, "ц", false), None, "the font has no such letter");
    assert_eq!(key_name(KeyCode::KeyW, Some('Z'), Language::Fr), "Z");
}
