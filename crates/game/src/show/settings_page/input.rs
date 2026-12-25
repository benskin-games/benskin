//! What the player asks of the page, from any device.

use std::mem::take;

use benskin_sim::{on_foot::Push, quality::Quality, wallet::Pays};
use bevy::{
    input::touch::Touches,
    prelude::*,
    ui::UiGlobalTransform,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use super::{
    Page, Sheet, Tab,
    controls::OnControls,
    page::Shows,
    rows::{Choices, Row},
};
use crate::{
    bike::Controls,
    bindings::{Action, Bindings, Column},
    busy::Mend,
    counter::{AtTheCounter, Goods},
    counter_page::Till,
    headlamp::Flip,
    look::{Captured, Device, LookInput},
    on_foot::{ChangeSeat, Steps},
    photo::{Album, PhotoAsk},
    settings::beside,
    touch::{MOUSE, OnButtons},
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
    /// Gets off the bike, or back on.
    ChangeSeat,
    /// Mends a small part of the bike.
    Mend,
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

/// What the keyboard and the gamepads ask.
fn ask_of_buttons(
    page: &Page,
    bindings: &Bindings,
    keys: &ButtonInput<KeyCode>,
    pads: &[&Gamepad],
) -> Option<Ask> {
    use GamepadButton::{
        DPadDown, DPadLeft, DPadRight, DPadUp, East, LeftTrigger, RightTrigger, Select, South,
        Start, West,
    };
    use KeyCode::{
        ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Enter, Escape, KeyA, KeyB, KeyD, KeyS, KeyW,
        Space, Tab as TabKey,
    };

    let asks = |pressed: &[KeyCode], buttons: &[GamepadButton]| {
        keys.any_just_pressed(pressed.iter().copied())
            || pads.iter().any(|pad| pad.any_just_pressed(buttons.iter().copied()))
    };
    let turn = || {
        if asks(&[ArrowRight, KeyD], &[DPadRight]) {
            Some(Ask::Turn { forward: true })
        } else {
            asks(&[ArrowLeft, KeyA], &[DPadLeft]).then_some(Ask::Turn { forward: false })
        }
    };
    let closes = |pressed, buttons| asks(pressed, buttons).then_some(Ask::Press(Press::Close));
    // Each page looks at its own keys first, so that a key of the player never shuts them in.
    let wants = |action| bindings.asks(action, keys, pads.iter().copied());
    let opens = |action, press| wants(action).then_some(Ask::Press(press));
    match page.shows {
        Shows::FirstStart => closes(&[Enter, Space], &[Start, South])
            .or_else(turn)
            .or_else(|| asks(&[Escape], &[Select]).then_some(Ask::Press(Press::Open)))
            .or_else(|| opens(Action::Settings, Press::Open)),
        Shows::Photo if asks(&[Enter], &[South]) => Some(Ask::Press(Press::Shoot)),
        Shows::Photo if asks(&[KeyB], &[West]) => Some(Ask::Press(Press::HideButtons)),
        Shows::Photo => {
            closes(&[Escape], &[East, Start]).or_else(|| opens(Action::Photo, Press::Close))
        }
        Shows::Counter if asks(&[ArrowDown, KeyS, ArrowUp, KeyW], &[DPadDown, DPadUp]) => {
            Some(Ask::OtherPay)
        }
        Shows::Counter if asks(&[Enter], &[South]) => Some(Ask::Pay),
        Shows::Counter => closes(&[Escape], &[Start, East])
            .or_else(turn)
            .or_else(|| opens(Action::Settings, Press::Close)),
        Shows::Ride if wants(Action::Camera) => Some(Ask::NextCamera),
        Shows::Ride => (asks(&[Escape], &[Start]).then_some(Ask::Press(Press::Open)))
            .or_else(|| RIDING.iter().find_map(|(action, press)| opens(*action, *press))),
        Shows::Map if asks(&[], &[Start]) => Some(Ask::Press(Press::Open)),
        Shows::Map => closes(&[Escape, Enter], &[East])
            .or_else(|| opens(Action::Map, Press::Close))
            .or_else(|| opens(Action::Settings, Press::Open))
            .or_else(|| wants(Action::Camera).then_some(Ask::NextCamera)),
        Shows::Overview if asks(&[Enter], &[South]) => Some(Ask::Press(Press::ChangeControls)),
        Shows::Overview if asks(&[ArrowRight, KeyD, TabKey], &[DPadRight, RightTrigger]) => {
            Some(Ask::OtherSheet { forward: true })
        }
        Shows::Overview if asks(&[ArrowLeft, KeyA], &[DPadLeft, LeftTrigger]) => {
            Some(Ask::OtherSheet { forward: false })
        }
        Shows::Overview => closes(&[Escape], &[Start, East])
            .or_else(|| opens(Action::Overview, Press::Close))
            .or_else(|| opens(Action::Settings, Press::Close)),
        // It reads the keys itself.
        Shows::Controls => None,
        Shows::Settings if asks(&[ArrowDown, KeyS], &[DPadDown]) => Some(Ask::Down(1)),
        Shows::Settings if asks(&[ArrowUp, KeyW], &[DPadUp]) => Some(Ask::Down(Row::ALL.len() - 1)),
        Shows::Settings if asks(&[TabKey], &[RightTrigger]) => {
            Some(Ask::OtherTab { forward: true })
        }
        Shows::Settings if asks(&[], &[LeftTrigger]) => Some(Ask::OtherTab { forward: false }),
        Shows::Settings if Row::ALL[page.chosen] == Row::Controls && asks(&[Enter], &[South]) => {
            Some(Ask::Turn { forward: true })
        }
        Shows::Settings => closes(&[Escape, Enter], &[Start, East])
            .or_else(turn)
            .or_else(|| opens(Action::Settings, Press::Close))
            .or_else(|| wants(Action::Camera).then_some(Ask::NextCamera)),
    }
}

/// What the actions of the ride press.
const RIDING: [(Action, Press); 7] = [
    (Action::Map, Press::OpenMap),
    (Action::Photo, Press::OpenPhoto),
    (Action::Lamp, Press::Lamp),
    (Action::ChangeSeat, Press::ChangeSeat),
    (Action::Mend, Press::Mend),
    (Action::Settings, Press::Open),
    (Action::Overview, Press::OpenOverview),
];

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
    (mut seats, mut mends, mut steps): (
        MessageWriter<ChangeSeat>,
        MessageWriter<Mend>,
        ResMut<Steps>,
    ),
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
                steps.0 = Push::default();
                *look = LookInput::default();
                captured.0 = false;
                cursor.grab_mode = CursorGrabMode::None;
                cursor.visible = true;
            }
            Ask::Press(Press::Lamp) if !page.covers_the_ride() => {
                flips.write(Flip);
            }
            Ask::Press(press @ (Press::ChangeSeat | Press::Mend)) if !page.covers_the_ride() => {
                if press == Press::Mend {
                    mends.write(Mend);
                } else {
                    seats.write(ChangeSeat);
                }
                // The finger on the button neither rides nor walks.
                page.held = !resting;
                *controls = Controls::default();
                steps.0 = Push::default();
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
                press @ (Press::TurnControls(_) | Press::Bind(..) | Press::FirstControls),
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

/// Remembers what holds a button of the ride: the lamp or the turbo.
fn hold(
    on: &mut OnButtons,
    touches: &Touches,
    buttons: &ButtonInput<MouseButton>,
    clicked: Option<Vec2>,
    part_at: impl Fn(Vec2) -> Option<Press>,
) {
    let holds = |id| match id {
        MOUSE => buttons.pressed(MouseButton::Left),
        finger => touches.get_pressed(finger).is_some(),
    };
    on.fingers.retain(|finger| holds(*finger));
    on.turbo = on.turbo.filter(|id| holds(*id));
    on.mouse = false;
    let landed = touches.iter_just_pressed().map(|touch| (touch.id(), touch.position()));
    for (id, at) in landed.chain(clicked.map(|at| (MOUSE, at))) {
        let part = part_at(at);
        if !matches!(part, Some(Press::Lamp | Press::Turbo)) {
            continue;
        }
        match id {
            MOUSE => on.mouse = true,
            finger => on.fingers.push(finger),
        }
        if part == Some(Press::Turbo) {
            on.turbo = Some(id);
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
