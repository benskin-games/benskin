//! What the player asks of the page, from any device.

use std::mem::take;

use benskin_sim::{quality::Quality, wallet::Pays};
use bevy::{
    input::touch::Touches,
    prelude::*,
    ui::UiGlobalTransform,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

mod buttons;

use buttons::ask_of_buttons;

use super::{
    Page, Sheet, Tab,
    beside_the_bike::BesideTheBike,
    controls::OnControls,
    held::hold,
    night::NightAsk,
    page::Shows,
    rows::{Choices, Row},
    title::GameAsk,
};
use crate::{
    bar::BarAsk,
    bike::Controls,
    bindings::{Action, Bindings, Column},
    counter::{AtTheCounter, Goods},
    counter_page::Till,
    headlamp::Flip,
    look::{Captured, Device, LookInput},
    photo::{Album, PhotoAsk},
    settings::beside,
    touch::OnButtons,
};

/// What a press on this part of the screen does.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub enum Press {
    /// Opens the page.
    Open,
    /// Makes the small map large.
    OpenMap,
    /// Shows this part of the settings.
    Turn(Tab),
    /// Stops the ride to take pictures.
    OpenPhoto,
    /// Takes a picture.
    Shoot,
    /// Hides the buttons of the picture mode, or shows them again.
    HideButtons,
    /// Switches the headlamp on or off.
    Lamp,
    /// Rides faster while it is held.
    Turbo,
    /// The driver stands on the footrests while it is held.
    Stand,
    /// Gets off the bike, or back on.
    ChangeSeat,
    /// Kicks an animal away.
    Kick,
    /// Mends a small part of the bike.
    Mend,
    /// Pays someone to look after the parked bike.
    Guard,
    /// Pays the crew for the fallen pole beside the player.
    RaisePole,
    /// Pays for a clean bike.
    Wash,
    /// Goes back to the ride.
    Close,
    /// Goes to the next value of a row, or to the one before it.
    Change {
        /// The place of the row on the page, from 0 at the top.
        row: usize,
        /// Whether it goes to the next value.
        forward: bool,
    },
    /// Picks a tier on the first start.
    Pick(Quality),
    /// Does this in the choice of a game.
    Game(GameAsk),
    /// Does this at the end of the day.
    Night(NightAsk),
    /// Does this at a bar.
    Bar(BarAsk),
    /// Changes the language on the first start.
    OtherLanguage,
    /// Shows which key does what.
    OpenOverview,
    /// Shows the controls of this device.
    Read(Sheet),
    /// Goes from the overview to the page that changes the controls.
    ChangeControls,
    /// Shows this part of the controls, from 0.
    TurnControls(usize),
    /// Waits for the new key or button of this action.
    Bind(Action, Column),
    /// Goes back to the first controls.
    FirstControls,
    /// Chooses something at the counter.
    Choose(Goods),
    /// Pays for it.
    Pay(Pays),
}

/// Something the player asks the page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Ask {
    Press(Press),
    /// Goes this many rows down.
    Down(usize),
    /// Changes the row that is chosen.
    Turn {
        forward: bool,
    },
    NextCamera,
    OtherTab {
        forward: bool,
    },
    OtherSheet {
        forward: bool,
    },
    /// Goes to the other way to pay.
    OtherPay,
    /// Pays the way that has the light edge.
    Pay,
    /// The driver stopped at the counter.
    Counter,
}

/// The parts of the screen that the player can press.
pub(crate) type Pressable<'a> =
    (&'a Press, &'a ComputedNode, &'a UiGlobalTransform, &'a InheritedVisibility);

/// What the player presses at this place of the window, in logical pixels.
pub(crate) fn pressed_at(
    page: &Page,
    parts: &Query<Pressable>,
    window: &Window,
    at: Vec2,
) -> Option<Press> {
    let at = at * window.scale_factor();
    parts
        .iter()
        // The large map lies under its own buttons.
        .filter(|(press, ..)| **press != Press::OpenMap || !page.stops_the_ride())
        .find(|(_, node, place, visible)| visible.get() && node.contains_point(**place, at))
        .map(|(press, ..)| *press)
}

/// Reads the fingers, the mouse, the keyboard and the gamepads, and does what they ask.
#[allow(clippy::too_many_arguments, reason = "each device has its own resource")]
pub(super) fn drive(
    (keys, buttons, touches): (
        Res<ButtonInput<KeyCode>>,
        Res<ButtonInput<MouseButton>>,
        Res<Touches>,
    ),
    (gamepads, bindings): (Query<&Gamepad>, Res<Bindings>),
    (device, mut on_controls): (Option<Res<Device>>, MessageWriter<OnControls>),
    window: Single<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
    parts: Query<Pressable>,
    mut page: ResMut<Page>,
    mut choices: Choices,
    (mut clock, mut flips, mut on_buttons): (
        ResMut<Time<Virtual>>,
        MessageWriter<Flip>,
        ResMut<OnButtons>,
    ),
    (album, mut photo): (Option<Res<Album>>, MessageWriter<PhotoAsk>),
    mut beside_the_bike: BesideTheBike,
    (mut stops, mut till): (MessageReader<AtTheCounter>, Till),
    (mut controls, mut look, mut captured): (ResMut<Controls>, ResMut<LookInput>, ResMut<Captured>),
) {
    let (window, mut cursor) = window.into_inner();
    let resting = touches.iter().next().is_none() && !buttons.pressed(MouseButton::Left);
    if page.held && resting {
        page.held = false;
    }

    let pads: Vec<_> = gamepads.iter().collect();
    let clicked = buttons.just_pressed(MouseButton::Left).then(|| window.cursor_position());
    let part_at = |at: Vec2| pressed_at(&page, &parts, window, at);
    hold(&mut on_buttons, &touches, &buttons, clicked.flatten(), part_at);
    let pointers = touches.iter_just_pressed().map(|touch| touch.position());
    let pressed = pointers.chain(clicked.flatten()).filter_map(|at| part_at(at).map(Ask::Press));
    // Only the desktop game has an album, and so the picture mode.
    let offers = |ask: &Ask| album.is_some() || *ask != Ask::Press(Press::OpenPhoto);
    let asks: Vec<_> = stops
        .read()
        .map(|_| Ask::Counter)
        .chain(pressed)
        .chain(ask_of_buttons(&page, &bindings, &keys, &pads))
        .filter(offers)
        .collect();
    let sheet = Sheet::of(device.map_or(Device::Touch, |device| *device));
    for ask in asks {
        match ask {
            // The settings do not stop the ride, so the bike can come to rest at the shop behind them.
            Ask::Counter if page.is_open() => page.counter_waits = true,
            Ask::Counter
            | Ask::Press(Press::Open | Press::OpenMap | Press::OpenPhoto | Press::OpenOverview)
                if page.can_show(ask) =>
            {
                match ask {
                    Ask::Counter => page.shows = Shows::Counter,
                    Ask::Press(Press::OpenMap) => page.shows = Shows::Map,
                    Ask::Press(Press::OpenPhoto) => page.shows = Shows::Photo,
                    Ask::Press(Press::OpenOverview) => page.open_overview(sheet),
                    _ => page.shows = Shows::Settings,
                }
                if page.shows_counter() {
                    till.open();
                }
                // The page takes the hands off the bike and frees the mouse.
                *controls = Controls::default();
                beside_the_bike.stand_still();
                *look = LookInput::default();
                captured.0 = false;
                cursor.grab_mode = CursorGrabMode::None;
                cursor.visible = true;
            }
            Ask::Press(Press::Lamp) if !page.covers_the_ride() => {
                flips.write(Flip);
            }
            // The other thumb rides on.
            Ask::Press(Press::Kick) if !page.covers_the_ride() => beside_the_bike.ask(Press::Kick),
            Ask::Press(
                press @ (Press::ChangeSeat
                | Press::Mend
                | Press::Guard
                | Press::RaisePole
                | Press::Wash),
            ) if !page.covers_the_ride() => {
                beside_the_bike.ask(press);
                // The finger on the button neither rides nor walks.
                page.held = !resting;
                *controls = Controls::default();
                beside_the_bike.stand_still();
            }
            Ask::Press(Press::Close) if page.covers_the_ride() => {
                if page.shows_first_start() {
                    // The first start asks only once, also a player who keeps the suggested tier.
                    let kept = choices.quality.now();
                    choices.quality.choose(kept);
                }
                page.close();
                if !page.is_open() && take(&mut page.counter_waits) {
                    page.shows = Shows::Counter;
                    till.open();
                }
                page.held = !resting;
            }
            Ask::Press(Press::Turn(tab)) if page.is_open() => page.turn_to(tab),
            Ask::Press(Press::Read(sheet)) if page.shows_overview() => page.sheet = sheet,
            Ask::OtherSheet { forward } => {
                page.sheet = beside(&Sheet::ALL, page.sheet, forward);
            }
            Ask::Press(Press::ChangeControls) if page.shows_overview() => {
                page.shows = Shows::Controls;
            }
            Ask::OtherTab { forward } => {
                let other = beside(&Tab::ALL, page.tab, forward);
                page.turn_to(other);
            }
            Ask::Press(Press::Change { row, forward }) if page.is_open() => {
                page.chosen = row;
                change(&mut page, &mut choices, forward, sheet);
            }
            Ask::Press(
                press @ (Press::TurnControls(_)
                | Press::Bind(..)
                | Press::FirstControls
                | Press::Game(_)
                | Press::Night(_)
                | Press::Bar(_)),
            ) => {
                on_controls.write(OnControls(press));
            }
            Ask::Press(Press::Shoot) if page.takes_pictures() => {
                photo.write(PhotoAsk::Shoot);
            }
            Ask::Press(Press::HideButtons) if page.takes_pictures() => {
                photo.write(PhotoAsk::HideButtons);
            }
            Ask::Press(Press::Pick(quality)) if page.shows_first_start() => {
                choices.quality.choose(quality);
            }
            Ask::Press(Press::OtherLanguage) if page.shows_first_start() => {
                choices.change(Row::Language, true);
            }
            Ask::Press(Press::Choose(goods)) if page.shows_counter() => till.choose(goods),
            Ask::Press(Press::Pay(pays)) if page.shows_counter() => till.pay(pays),
            Ask::Turn { forward } if page.shows_counter() => till.turn(forward),
            Ask::OtherPay => till.pay_the_other_way(),
            Ask::Pay => till.pay_as_marked(),
            Ask::Turn { forward } if page.shows_first_start() => {
                choices.change(Row::Picture, forward)
            }
            Ask::Down(rows) => page.chosen = page.below(rows),
            Ask::Turn { forward } => change(&mut page, &mut choices, forward, sheet),
            Ask::NextCamera => *choices.camera = choices.camera.next(),
            Ask::Press(_) | Ask::Counter => {}
        }
        if page.stops_the_ride() {
            clock.pause();
        } else {
            clock.unpause();
        }
    }
}

/// Changes the row that is chosen, or opens the page behind it.
fn change(page: &mut Page, choices: &mut Choices, forward: bool, sheet: Sheet) {
    match Row::ALL[page.chosen] {
        Row::Controls => page.open_overview(sheet),
        row => choices.change(row, forward),
    }
}
