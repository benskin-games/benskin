//! Which key and which part of a gamepad does what: the one table of the controls. The player changes
//! it on [a page of the settings](crate::settings_page).
//!
//! Menus, the large map and the picture mode keep their own keys, so that nobody can lock
//! themselves out: arrows, Enter, Escape and Start always work there.

use std::collections::BTreeMap;

use benskin_sim::story::Language;
use bevy::prelude::*;

use crate::speech::in_language;

pub mod fixed;
mod gears;
mod keys;
mod pad;
mod saved;

pub(crate) use keys::{choosable, key_name, typed_name};
pub use pad::{PadPart, Side, Toward};
pub use saved::BindingsPlugin;

/// How much of the throttle a bike that rides slowly gets: 18 km/h, for a bump, a crowd or a police
/// check.
pub(crate) const SLOW_THROTTLE: f32 = 0.36;

/// Something that the player does with a key or with a part of a gamepad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs, reason = "each name says it")]
pub enum Action {
    Accelerate,
    Brake,
    SteerLeft,
    SteerRight,
    /// Held with the throttle, it rides slowly. On foot, the driver walks.
    Slowly,
    /// Held, it opens the throttle and rides faster than usual for a moment.
    Turbo,
    Horn,
    LookBack,
    /// Kicks an animal away, on foot or from the bike.
    Kick,
    /// Gets off the bike, or back on.
    ChangeSeat,
    Mend,
    /// Pays someone to look after the parked bike.
    Guard,
    /// Ends the day here.
    Sleep,
    Lamp,
    Camera,
    Map,
    Photo,
    Settings,
    /// Shows which key does what.
    Overview,
    /// Only for a player who shifts the gears.
    GearUp,
    /// Only for a player who shifts the gears.
    GearDown,
    /// Held, the driver stands on the footrests.
    Stand,
}

impl Action {
    /// Every action that each player has, in the order of the page, except [standing](Self::STANDS).
    pub const ALL: [Self; 19] = [
        Self::Accelerate,
        Self::Brake,
        Self::SteerLeft,
        Self::SteerRight,
        Self::Slowly,
        Self::Turbo,
        Self::Horn,
        Self::LookBack,
        Self::Kick,
        Self::ChangeSeat,
        Self::Mend,
        Self::Guard,
        Self::Sleep,
        Self::Lamp,
        Self::Camera,
        Self::Map,
        Self::Photo,
        Self::Settings,
        Self::Overview,
    ];

    /// Those of a player who [shifts the gears](crate::gearbox).
    pub const GEARS: [Self; 2] = [Self::GearUp, Self::GearDown];

    /// Each player has this one too. The pages add it themselves, because their lists are full on the
    /// lowest phone.
    pub const STANDS: [Self; 1] = [Self::Stand];

    /// How many there are in all.
    const COUNT: usize = Self::ALL.len() + Self::GEARS.len() + Self::STANDS.len();

    /// All of them.
    pub(crate) fn every() -> impl Iterator<Item = Self> {
        Self::ALL.into_iter().chain(Self::GEARS).chain(Self::STANDS)
    }

    /// Those that make the device in use ride.
    pub(crate) const RIDES: [Self; 5] =
        [Self::Accelerate, Self::Brake, Self::SteerLeft, Self::SteerRight, Self::Turbo];

    /// The keys and the part of a gamepad at the first start.
    fn first(self) -> ([Option<KeyCode>; 2], Option<PadPart>) {
        use GamepadButton::{
            DPadDown, DPadLeft, DPadRight, DPadUp, East, LeftThumb, LeftTrigger, LeftTrigger2,
            North, RightThumb, RightTrigger, RightTrigger2, Select, South, West,
        };
        use KeyCode::{
            ArrowDown, ArrowLeft, ArrowRight, ArrowUp, ControlLeft, KeyA, KeyB, KeyC, KeyD, KeyE,
            KeyF, KeyG, KeyJ, KeyL, KeyM, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyV, KeyW, KeyX, KeyZ,
            ShiftLeft, Space,
        };
        let button = |button| Some(PadPart::Button(button));
        let left_stick = |toward| Some(PadPart::Stick(Side::Left, toward));
        match self {
            Self::Accelerate => ([Some(ArrowUp), Some(KeyW)], button(RightTrigger2)),
            Self::Brake => ([Some(ArrowDown), Some(KeyS)], button(LeftTrigger2)),
            Self::SteerLeft => ([Some(ArrowLeft), Some(KeyA)], left_stick(Toward::Left)),
            Self::SteerRight => ([Some(ArrowRight), Some(KeyD)], left_stick(Toward::Right)),
            Self::Slowly => ([Some(ShiftLeft), None], None),
            Self::Turbo => ([Some(KeyT), None], button(South)),
            Self::Horn => ([Some(Space), None], button(LeftThumb)),
            Self::LookBack => ([None, None], button(RightThumb)),
            Self::Kick => ([Some(KeyX), None], button(RightTrigger)),
            Self::ChangeSeat => ([Some(KeyE), None], button(North)),
            Self::Mend => ([Some(KeyR), None], button(West)),
            Self::Guard => ([Some(KeyG), None], button(East)),
            Self::Sleep => ([Some(KeyB), None], button(LeftTrigger)),
            Self::Lamp => ([Some(KeyL), None], button(DPadLeft)),
            Self::Camera => ([Some(KeyV), None], button(Select)),
            Self::Map => ([Some(KeyM), None], button(DPadUp)),
            Self::Photo => ([Some(KeyF), None], button(DPadDown)),
            // Escape and Start open the settings too, whatever the player changes.
            Self::Settings => ([Some(KeyP), None], None),
            Self::Overview => ([Some(KeyC), None], button(DPadRight)),
            // Their buttons come with [the setting](gears).
            Self::GearUp => ([Some(KeyQ), None], None),
            Self::GearDown => ([Some(KeyZ), None], None),
            // As a rider pulls the handlebar. Some computers keep Ctrl with an arrow for themselves.
            Self::Stand => ([Some(ControlLeft), Some(KeyJ)], left_stick(Toward::Down)),
        }
    }

    /// Its name in the saved text, which must never change.
    fn saved_name(self) -> &'static str {
        match self {
            Self::Accelerate => "accelerate",
            Self::Brake => "brake",
            Self::SteerLeft => "steer-left",
            Self::SteerRight => "steer-right",
            Self::Slowly => "slowly",
            Self::Turbo => "turbo",
            Self::Horn => "horn",
            Self::LookBack => "look-back",
            Self::Kick => "kick",
            Self::ChangeSeat => "change-seat",
            Self::Mend => "mend",
            Self::Guard => "guard",
            Self::Sleep => "sleep",
            Self::Lamp => "lamp",
            Self::Camera => "camera",
            Self::Map => "map",
            Self::Photo => "photo",
            Self::Settings => "settings",
            Self::Overview => "overview",
            Self::GearUp => "gear-up",
            Self::GearDown => "gear-down",
            Self::Stand => "stand",
        }
    }

    pub(crate) fn name(self, language: Language) -> &'static str {
        let (french, english) = match self {
            Self::Accelerate => ("Accélérer", "Accelerate"),
            Self::Brake => ("Freiner, reculer", "Brake, reverse"),
            Self::SteerLeft => ("Tourner à gauche", "Turn left"),
            Self::SteerRight => ("Tourner à droite", "Turn right"),
            Self::Slowly => ("Rouler doucement", "Ride slowly"),
            Self::Turbo => ("Turbo", "Turbo"),
            Self::Horn => ("Klaxon", "Horn"),
            Self::LookBack => ("Regarder derrière", "Look back"),
            Self::Kick => ("Coup de pied", "Kick"),
            Self::ChangeSeat => ("Descendre, monter", "Get off, get on"),
            Self::Mend => ("Réparer", "Mend"),
            Self::Guard => ("Payer un gardien", "Pay a guard"),
            Self::Sleep => ("Finir la journée", "End the day"),
            Self::Lamp => ("Phare", "Headlamp"),
            Self::Camera => ("Caméra", "Camera"),
            Self::Map => ("Carte", "Map"),
            Self::Photo => ("Mode photo", "Picture mode"),
            Self::Settings => ("Réglages", "Settings"),
            Self::Overview => ("Voir les touches", "See the controls"),
            Self::GearUp => ("Vitesse supérieure", "Next gear"),
            Self::GearDown => ("Vitesse inférieure", "Lower gear"),
            Self::Stand => ("Se lever sur la moto", "Stand on the bike"),
        };
        in_language(language, french, english)
    }

    /// Whether the part of a gamepad can do this. A stick only does what lasts while it is pushed.
    pub(crate) fn takes(self, part: PadPart) -> bool {
        let lasts = Self::RIDES.contains(&self) || matches!(self, Self::Slowly | Self::Stand);
        matches!(part, PadPart::Button(_)) || lasts
    }
}

/// A key, or a part of a gamepad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs, reason = "each name says it")]
pub enum Input {
    Key(KeyCode),
    Pad(PadPart),
}

/// One of the boxes that the player fills for each action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs, reason = "each name says it")]
pub enum Column {
    Key,
    OtherKey,
    Pad,
}

impl Column {
    pub(crate) const ALL: [Self; 3] = [Self::Key, Self::OtherKey, Self::Pad];
}

/// What each action uses.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct Bindings {
    keys: [[Option<KeyCode>; 2]; Action::COUNT],
    pads: [Option<PadPart>; Action::COUNT],
    /// What the player's own keyboard types with a key: the key W of one keyboard is the Z of another.
    typed: BTreeMap<KeyCode, char>,
}

impl Default for Bindings {
    fn default() -> Self {
        let mut first = Self {
            keys: [[None; 2]; Action::COUNT],
            pads: [None; Action::COUNT],
            typed: BTreeMap::new(),
        };
        for action in Action::every() {
            (first.keys[action as usize], first.pads[action as usize]) = action.first();
        }
        first
    }
}

impl Bindings {
    /// What fills this box.
    #[must_use]
    pub fn at(&self, action: Action, column: Column) -> Option<Input> {
        let row = action as usize;
        match column {
            Column::Key => self.keys[row][0].map(Input::Key),
            Column::OtherKey => self.keys[row][1].map(Input::Key),
            Column::Pad => self.pads[row].map(Input::Pad),
        }
    }

    fn set(&mut self, action: Action, column: Column, input: Option<Input>) {
        let row = action as usize;
        match (column, input) {
            (Column::Pad, Some(Input::Pad(part))) => self.pads[row] = Some(part),
            (Column::Pad, _) => self.pads[row] = None,
            (_, Some(Input::Key(key))) => self.keys[row][column as usize] = Some(key),
            (..) => self.keys[row][column as usize] = None,
        }
    }

    /// The box that already holds this.
    #[must_use]
    pub fn holder(&self, input: Input) -> Option<(Action, Column)> {
        let boxes = |action| Column::ALL.map(|column| (action, column));
        let mut boxes = Action::every().flat_map(boxes);
        boxes.find(|(action, column)| self.at(*action, *column) == Some(input))
    }

    /// Fills a box. Whatever held `input` gets what this box held, when it can use it, so that two
    /// actions never share a key.
    pub fn put(&mut self, action: Action, column: Column, input: Input) {
        let had = self.at(action, column);
        if let Some((other, its_column)) = self.holder(input) {
            let fits = |had: &Input| !matches!(had, Input::Pad(part) if !other.takes(*part));
            self.set(other, its_column, had.filter(fits));
        }
        self.set(action, column, Some(input));
    }

    /// Goes back to the first controls. What the keyboard types stays known.
    pub fn reset(&mut self) {
        *self = Self { typed: std::mem::take(&mut self.typed), ..Self::default() };
    }

    fn keys_of(&self, action: Action) -> impl Iterator<Item = KeyCode> {
        self.keys[action as usize].into_iter().flatten()
    }

    /// Whether a key of this action is down.
    #[must_use]
    pub fn holds_key(&self, keys: &ButtonInput<KeyCode>, action: Action) -> bool {
        keys.any_pressed(self.keys_of(action))
    }

    /// Whether a key or a gamepad holds this action.
    #[must_use]
    pub fn holds<'a>(
        &self,
        action: Action,
        keys: &ButtonInput<KeyCode>,
        pads: impl IntoIterator<Item = &'a Gamepad>,
    ) -> bool {
        self.holds_key(keys, action) || pads.into_iter().any(|pad| self.pushes(pad, action))
    }

    /// Whether a key or a button has just asked for this action.
    #[must_use]
    pub fn asks<'a>(
        &self,
        action: Action,
        keys: &ButtonInput<KeyCode>,
        pads: impl IntoIterator<Item = &'a Gamepad>,
    ) -> bool {
        let button = match self.pads[action as usize] {
            Some(PadPart::Button(button)) => Some(button),
            _ => None,
        };
        keys.any_just_pressed(self.keys_of(action))
            || button.is_some_and(|button| pads.into_iter().any(|pad| pad.just_pressed(button)))
    }

    /// How far the gamepad pushes this action, from 0 to 1.
    pub(crate) fn push(&self, pad: &Gamepad, action: Action) -> f32 {
        self.pads[action as usize].map_or(0.0, |part| part.push(pad))
    }

    pub(crate) fn pushes(&self, pad: &Gamepad, action: Action) -> bool {
        self.pads[action as usize].is_some_and(|part| part.is_down(pad))
    }

    /// The stick that steers, if one does.
    pub(crate) fn steers_with(&self) -> Option<Side> {
        [Action::SteerLeft, Action::SteerRight]
            .into_iter()
            .find_map(|action| self.pads[action as usize]?.stick())
    }

    /// The stick that looks around: the right one, unless the player gave it something else to do. Standing
    /// needs only its way down, so it can share the stick.
    pub(crate) fn looks_with(&self) -> Option<Side> {
        let taken = |side| {
            let mut others = Action::every().filter(|action| *action != Action::Stand);
            others.any(|action| self.pads[action as usize].and_then(PadPart::stick) == Some(side))
        };
        [Side::Right, Side::Left].into_iter().find(|side| !taken(*side))
    }

    /// Remembers what a key types.
    pub(crate) fn learn(&mut self, key: KeyCode, typed: char) {
        self.typed.insert(key, typed);
    }

    /// What this key types, when the game has seen it.
    pub(crate) fn typed(&self, key: KeyCode) -> Option<char> {
        self.typed.get(&key).copied()
    }

    /// The words for a key or a part of a gamepad.
    pub(crate) fn name(&self, input: Input, language: Language) -> String {
        match input {
            Input::Key(key) => key_name(key, self.typed(key), language),
            Input::Pad(part) => part.name(language).into(),
        }
    }
}

#[cfg(test)]
mod tests;
