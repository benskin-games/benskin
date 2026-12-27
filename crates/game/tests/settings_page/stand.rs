//! The button, the key and the stick that make the driver stand on the footrests.

use benskin::{
    bindings::{Action, Bindings, Column, Input, PadPart, Side, Toward},
    flight::StandAsked,
    hud::Learned,
};

use super::*;

fn stands(app: &App) -> bool {
    app.world().resource::<StandAsked>().0
}

#[test]
fn a_thumb_on_the_button_makes_him_stand_and_keeps_the_throttle_open() {
    let mut app = new_app();
    assert!(!button(&mut app, Press::Stand).1, "it covers the hints of a new player");
    app.insert_resource(Learned::ALL);
    frames(&mut app, 2);
    let (at, visible) = button(&mut app, Press::Stand);
    assert!(visible && Rect::from_corners(Vec2::ZERO, SCREEN).contains(at), "{at}");
    touch(&mut app, TouchPhase::Started, at);
    frames(&mut app, 3);
    assert_eq!((stands(&app), app.world().resource::<Controls>().throttle), (true, 1.0));
    touch(&mut app, TouchPhase::Ended, at);
    frames(&mut app, 3);
    assert_eq!((stands(&app), app.world().resource::<Controls>().throttle), (false, 0.0));
}

#[test]
fn the_key_only_makes_him_stand_during_the_ride() {
    let mut app = new_app();
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::ControlLeft);
    frames(&mut app, 3);
    assert_eq!((stands(&app), app.world().resource::<Controls>().throttle), (true, 0.0));
    press(&mut app, Press::Open);
    frames(&mut app, 3);
    assert!(!stands(&app));
}

#[test]
fn a_driver_on_foot_does_not_stand_on_the_bike() {
    let mut app = new_app();
    app.insert_resource(Learned::ALL);
    tap(&mut app, KeyCode::KeyE);
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyJ);
    frames(&mut app, 5);
    assert!(!stands(&app) && !button(&mut app, Press::Stand).1);
}

#[test]
fn the_stick_that_steers_also_makes_him_stand() {
    let first = Bindings::default();
    let down = Input::Pad(PadPart::Stick(Side::Left, Toward::Down));
    assert_eq!(first.at(Action::Stand, Column::Pad), Some(down));
}

#[test]
fn the_word_on_the_button_is_in_the_language_of_the_player() {
    let mut app = new_app();
    app.insert_resource(Learned::ALL);
    frames(&mut app, 2);
    assert!(words(&mut app).contains(&"Debout".into()));
    app.insert_resource(Spoken(Language::En));
    frames(&mut app, 2);
    assert!(words(&mut app).contains(&"Stand".into()));
}
