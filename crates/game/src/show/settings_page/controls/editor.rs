//! What the player does on the page, and which key or button waits for its new place.

use benskin_sim::story::Language;
use bevy::{input::keyboard::KeyboardInput, prelude::*};

use super::{OnControls, PARTS, part_of};
use crate::{
    bindings::{Action, Bindings, Column, Input, PadPart, choosable, fixed, key_name, typed_name},
    gearbox::ManualGears,
    photo::Album,
    settings::beside,
    settings_page::{Page, Press, in_language},
};

/// A stick that the player pushes this far is what they choose.
const PUSHED: f32 = 0.7;
/// Every stick must first come back under this.
const RESTS: f32 = 0.3;

/// What the page tells the player.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) enum Note {
    #[default]
    Help,
    /// The page waits for a key or for a part of a gamepad.
    Waits,
    /// This already belongs to that action. The same press again swaps the two.
    Taken(Input, Action),
    /// This key always does the same.
    Fixed(KeyCode),
    /// The game cannot use this key.
    Useless,
    /// A stick cannot do this.
    NoStick,
    /// This action has no button any more.
    Lost(Action),
    Reset,
}

impl Note {
    pub(super) fn words(self, editor: &Editor, bindings: &Bindings, language: Language) -> String {
        let say = |french, english| in_language(language, french, english).to_string();
        match self {
            Self::Help => say(
                "Choisir une case, puis la nouvelle touche.",
                "Pick a box, then press the new key.",
            ),
            Self::Waits if editor.column == Column::Pad => say(
                "Appuyer sur la manette. Start\u{a0}: annuler.",
                "Press the gamepad. Start: cancel.",
            ),
            Self::Waits => {
                say("Appuyer sur une touche. Échap\u{a0}: annuler.", "Press a key. Escape: cancel.")
            }
            Self::Taken(input, action) => {
                let (input, action) = (bindings.name(input, language), action.name(language));
                match language {
                    Language::Fr => {
                        format!("{input} sert à\u{a0}: {action}. Appuyer encore\u{a0}: échanger.")
                    }
                    Language::En => format!("{input} is for: {action}. Press again: swap."),
                }
            }
            Self::Fixed(key) => {
                let name = key_name(key, bindings.typed(key), language);
                let job = fixed::job(key, language).unwrap_or_default();
                match language {
                    Language::Fr => format!("{name} sert toujours à\u{a0}: {job}."),
                    Language::En => format!("{name} is always for: {job}."),
                }
            }
            Self::Useless => {
                say("Le jeu ne peut pas utiliser cela.", "The game cannot use this one.")
            }
            Self::NoStick => {
                say("Ici, il faut un bouton, pas un stick.", "This needs a button, not a stick.")
            }
            Self::Lost(action) => {
                let action = action.name(language);
                match language {
                    Language::Fr => format!("{action}\u{a0}: plus de bouton de manette."),
                    Language::En => format!("{action}: no gamepad button left."),
                }
            }
            Self::Reset => say("Commandes d’origine remises.", "The first controls are back."),
        }
    }
}

/// Where the player is on the page.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub(super) struct Editor {
    /// The page has shown for a frame: the key that opened it does nothing more.
    open: bool,
    /// The part of the page, from 0.
    pub(super) part: usize,
    /// The row of the part. The one below the last is the button that goes back to the first controls.
    pub(super) row: usize,
    pub(super) column: Column,
    pub(super) waits: bool,
    /// Every stick has been at rest since the page began to wait.
    rested: bool,
    pub(super) note: Note,
    /// Whether the page has room for the second key.
    pub(super) wide: bool,
    /// Whether the player shifts the gears.
    pub(super) gears: bool,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            open: false,
            part: 0,
            row: 0,
            column: Column::Key,
            waits: false,
            rested: false,
            note: Note::Help,
            wide: true,
            gears: false,
        }
    }
}

impl Editor {
    fn actions(&self) -> &'static [Action] {
        part_of(self.part, self.gears)
    }

    /// The action that is chosen, or `None` on the button below the rows.
    pub(super) fn action(&self) -> Option<Action> {
        self.actions().get(self.row).copied()
    }

    fn turn_to(&mut self, part: usize) {
        *self = Self { part, open: true, wide: self.wide, gears: self.gears, ..default() };
    }

    fn wait(&mut self) {
        (self.waits, self.rested, self.note) = (true, false, Note::Waits);
    }

    fn step(&mut self, down: bool, has_photo: bool) {
        let rows = self.actions().len() + 1;
        for _ in 0..2 {
            self.row = (self.row + if down { 1 } else { rows - 1 }) % rows;
            if has_photo || self.action() != Some(Action::Photo) {
                break;
            }
        }
    }

    fn turn(&mut self, forward: bool) {
        let columns = if self.wide { &Column::ALL[..] } else { &[Column::Key, Column::Pad] };
        self.column = beside(columns, self.column, forward);
    }

    /// Takes what the player pressed while the page waited. Whatever belongs to another action
    /// needs a second press.
    fn take(&mut self, input: Input, bindings: &mut Bindings, has_photo: bool) {
        let Some(action) = self.action() else { return };
        let offered = matches!(self.note, Note::Taken(before, _) if before == input);
        let refusal = match input {
            Input::Key(key) if fixed::job(key, Language::Fr).is_some() => Some(Note::Fixed(key)),
            Input::Key(key) if !choosable().any(|known| known == key) => Some(Note::Useless),
            Input::Pad(part) if !action.takes(part) => Some(Note::NoStick),
            _ => None,
        };
        let holder = bindings.holder(input).filter(|(other, _)| *other != action);
        // Nobody sees the picture mode where the game does not have it, nor the gears of a bike that
        // shifts by itself.
        let asks = holder.filter(|(other, _)| match other {
            Action::Photo => has_photo,
            Action::GearUp | Action::GearDown => self.gears,
            _ => true,
        });
        self.note = match (refusal, asks) {
            (Some(refusal), _) => refusal,
            (None, Some((other, _))) if !offered => Note::Taken(input, other),
            _ => {
                bindings.put(action, self.column, input);
                self.waits = false;
                match asks {
                    Some((other, Column::Pad)) if bindings.at(other, Column::Pad).is_none() => {
                        Note::Lost(other)
                    }
                    _ => Note::Help,
                }
            }
        };
    }
}

/// Remembers what the keys of this keyboard type, for their names on the page.
pub(super) fn learn(
    mut typed: MessageReader<KeyboardInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mut bindings: ResMut<Bindings>,
) {
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    for key in typed.read() {
        if let Some(sign) = typed_name(key.key_code, &key.logical_key, shift)
            && bindings.typed(key.key_code) != Some(sign)
        {
            bindings.learn(key.key_code, sign);
        }
    }
}

/// The part of a gamepad that the player has just pressed or pushed.
fn pushed(pads: &[&Gamepad], rested: &mut bool) -> Option<PadPart> {
    let sticks = || PadPart::ALL.into_iter().filter(|part| matches!(part, PadPart::Stick(..)));
    let farthest = sticks()
        .map(|part| (part, pads.iter().map(|pad| part.push(pad)).fold(0.0, f32::max)))
        .max_by(|one, other| one.1.total_cmp(&other.1));
    let button = PadPart::ALL.into_iter().find(|part| {
        matches!(part, PadPart::Button(button) if pads.iter().any(|pad| pad.just_pressed(*button)))
    });
    let (stick, push) = farthest?;
    *rested |= push < RESTS;
    if button.is_none() && *rested && push > PUSHED {
        // The next push is a new one.
        *rested = false;
        return Some(stick);
    }
    button
}

/// Does what the player asks the page.
pub(super) fn edit(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut presses: MessageReader<OnControls>,
    mut page: ResMut<Page>,
    mut editor: ResMut<Editor>,
    mut bindings: ResMut<Bindings>,
    (album, gears): (Option<Res<Album>>, Res<ManualGears>),
) {
    use GamepadButton::{
        DPadDown, DPadLeft, DPadRight, DPadUp, East, LeftTrigger, RightTrigger, South, Start,
    };
    use KeyCode::{
        ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Enter, Escape, KeyA, KeyD, KeyS, KeyW, Space,
        Tab,
    };

    let mut next = *editor;
    if !page.changes_controls() || !next.open {
        presses.clear();
        let open = page.changes_controls();
        next = Editor { open, wide: next.wide, gears: gears.0, ..default() };
        editor.set_if_neq(next);
        return;
    }
    let has_photo = album.is_some();
    let pads: Vec<_> = gamepads.iter().collect();
    let asks = |pressed: &[KeyCode], buttons: &[GamepadButton]| {
        keys.any_just_pressed(pressed.iter().copied())
            || pads.iter().any(|pad| pad.any_just_pressed(buttons.iter().copied()))
    };
    let mut resets = false;
    let mut touched = false;
    for OnControls(press) in presses.read() {
        touched = true;
        match *press {
            Press::TurnControls(part) if part < PARTS.len() => next.turn_to(part),
            Press::Bind(action, column) => {
                next.row = next.actions().iter().position(|its| *its == action).unwrap_or(0);
                next.column = column;
                next.wait();
            }
            Press::FirstControls => resets = true,
            _ => {}
        }
    }
    if touched {
    } else if next.waits {
        let input = match next.column {
            Column::Pad => pushed(&pads, &mut next.rested).map(Input::Pad),
            _ => keys.get_just_pressed().next().copied().map(Input::Key),
        };
        if asks(&[Escape], &[Start]) {
            (next.waits, next.note) = (false, Note::Help);
        } else if let Some(input) = input {
            next.take(input, &mut bindings, has_photo);
            // The keys that always do the same must not do it now.
            if let Input::Key(key) = input {
                keys.clear_just_pressed(key);
            }
        }
    } else if asks(&[ArrowDown, KeyS], &[DPadDown]) {
        next.step(true, has_photo);
    } else if asks(&[ArrowUp, KeyW], &[DPadUp]) {
        next.step(false, has_photo);
    } else if asks(&[ArrowRight, KeyD], &[DPadRight]) {
        next.turn(true);
    } else if asks(&[ArrowLeft, KeyA], &[DPadLeft]) {
        next.turn(false);
    } else if asks(&[Tab], &[RightTrigger]) {
        next.turn_to((next.part + 1) % PARTS.len());
    } else if asks(&[], &[LeftTrigger]) {
        next.turn_to((next.part + PARTS.len() - 1) % PARTS.len());
    } else if asks(&[Enter, Space], &[South]) {
        if next.action().is_some() { next.wait() } else { resets = true }
    } else if asks(&[Escape], &[Start, East]) {
        page.close();
    }
    if resets {
        bindings.reset();
        (next.waits, next.note) = (false, Note::Reset);
    }
    editor.set_if_neq(next);
}
