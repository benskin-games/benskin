//! The setting for a player who shifts the gears.

use benskin::{
    bindings::{Action, Bindings, Column, Input, PadPart},
    gearbox::{Gearbox, ManualGears},
};

use super::*;

/// The place of the row on the page.
const ROW: usize = 20;

fn app_with_gears() -> App {
    let mut app = new_app();
    assert_eq!(gear(&app), None, "the bike shifts by itself at first");
    for wanted in [Press::Open, Press::Change { row: ROW, forward: true }, Press::Close] {
        press(&mut app, wanted);
        frames(&mut app, 2);
    }
    app
}

fn gear(app: &App) -> Option<usize> {
    app.world().resource::<Gearbox>().0.map(|gear| gear.number())
}

fn ride(app: &mut App) {
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::ArrowUp);
    frames(app, 30);
}

#[test]
fn the_row_gives_the_player_the_gears_and_two_keys_for_them() {
    let mut app = app_with_gears();
    assert_eq!((app.world().resource::<ManualGears>().0, gear(&app)), (true, Some(1)));
    ride(&mut app);
    tap(&mut app, KeyCode::KeyQ);
    tap(&mut app, KeyCode::KeyQ);
    assert_eq!(gear(&app), Some(3));
    tap(&mut app, KeyCode::KeyZ);
    assert_eq!(gear(&app), Some(2));
}

#[test]
fn a_gamepad_shifts_with_its_upper_buttons_only_while_the_player_wants_it() {
    let mut app = app_with_gears();
    let upper = Input::Pad(PadPart::Button(GamepadButton::RightTrigger));
    let at = |app: &App, action| app.world().resource::<Bindings>().at(action, Column::Pad);
    assert_eq!(at(&app, Action::GearUp), Some(upper));
    app.insert_resource(ManualGears(false));
    app.update();
    assert_eq!((at(&app, Action::GearUp), at(&app, Action::Kick)), (None, Some(upper)));
    assert_eq!(gear(&app), None);
}

#[test]
fn nobody_shifts_behind_the_settings() {
    let mut app = app_with_gears();
    ride(&mut app);
    press(&mut app, Press::Open);
    frames(&mut app, 2);
    tap(&mut app, KeyCode::KeyQ);
    assert_eq!(gear(&app), Some(1));
}
