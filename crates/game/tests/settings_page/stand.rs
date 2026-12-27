//! The key and the stick that make the driver stand on the footrests.

use benskin::{
    bindings::{Action, Bindings, Column, Input, PadPart, Side, Toward},
    flight::StandAsked,
};

use super::*;

fn stands(app: &App) -> bool {
    app.world().resource::<StandAsked>().0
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
    tap(&mut app, KeyCode::KeyE);
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyJ);
    frames(&mut app, 5);
    assert!(!stands(&app));
}

#[test]
fn the_stick_that_steers_also_makes_him_stand() {
    let first = Bindings::default();
    let down = Input::Pad(PadPart::Stick(Side::Left, Toward::Down));
    assert_eq!(first.at(Action::Stand, Column::Pad), Some(down));
}
