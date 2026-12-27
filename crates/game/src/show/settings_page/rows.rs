//! The rows of each tab: their names, their values and what a press changes.

use benskin_sim::{quality::Quality, story::Language};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    camera::CameraMode,
    dashboard::{Dashboard, Item},
    finish::ModelDetail,
    fullscreen::Fullscreen,
    gearbox::ManualGears,
    look::{LookChoice, LookSettings},
    quality::QualityPicker,
    settings::{Spoken, beside},
    shake::Shakes,
    smaller_picture::Sharpness,
    sound::{Group, Volumes},
    speech::in_language,
    touch::Halves,
};

/// One setting of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Row {
    Camera,
    Picture,
    Fullscreen,
    LookSpeed,
    LookUp,
    Thumbs,
    Language,
    Dashboard(Item),
    Volume(Group),
    Relief,
    Round,
    /// Opens [the overview of the controls](super::overview).
    Controls,
    Shakes,
    /// Who shifts, where [the build offers it](crate::gearbox::OFFERED).
    Gears,
    /// How many of its pixels the street has. Only on a computer.
    Sharpness,
}

impl Row {
    pub(super) const ALL: [Self; 25] = [
        Self::Camera,
        Self::Picture,
        Self::Fullscreen,
        Self::LookSpeed,
        Self::LookUp,
        Self::Thumbs,
        Self::Language,
        Self::Dashboard(Item::Map),
        Self::Dashboard(Item::MapPlace),
        Self::Dashboard(Item::Bike),
        Self::Dashboard(Item::Money),
        Self::Dashboard(Item::MoneySize),
        Self::Dashboard(Item::MoneyPlace),
        Self::Dashboard(Item::Hints),
        Self::Dashboard(Item::Faces),
        Self::Volume(Group::Effects),
        Self::Volume(Group::Street),
        Self::Volume(Group::Radio),
        Self::Relief,
        Self::Round,
        Self::Gears,
        // The last one of the game, so one step up from the first.
        Self::Controls,
        Self::Shakes,
        Self::Dashboard(Item::TownName),
        Self::Sharpness,
    ];

    pub(super) fn label(self, language: Language) -> &'static str {
        let (french, english) = match self {
            Self::Camera => ("Caméra", "Camera"),
            Self::Picture => ("Image", "Picture"),
            Self::Fullscreen => ("Plein écran", "Full screen"),
            Self::LookSpeed => ("Vitesse du regard", "Look speed"),
            Self::LookUp => ("Haut et bas", "Up and down"),
            Self::Thumbs => ("Pouces", "Thumbs"),
            Self::Language => ("Langue", "Language"),
            Self::Relief => ("Relief", "Relief"),
            Self::Round => ("Formes arrondies", "Rounder shapes"),
            Self::Shakes => ("Vibration de la manette", "Gamepad vibration"),
            Self::Controls => ("Commandes", "Controls"),
            Self::Gears => ("Vitesses", "Gears"),
            Self::Sharpness => ("Netteté", "Sharpness"),
            Self::Dashboard(item) => return item.label(language),
            Self::Volume(group) => return group.label(language),
        };
        in_language(language, french, english)
    }
}

pub(super) fn camera_name(mode: CameraMode, language: Language) -> &'static str {
    let (french, english) = match mode {
        CameraMode::Behind => ("Derrière", "Behind"),
        CameraMode::CloseUp => ("De près", "Close up"),
        CameraMode::Far => ("De loin", "Far"),
        CameraMode::ThreeQuarter => ("Trois quarts", "3/4 view"),
        CameraMode::Above => ("Vue du dessus", "From above"),
        CameraMode::Driver => ("Yeux du pilote", "Driver’s eyes"),
    };
    in_language(language, french, english)
}

pub(crate) fn quality_name(quality: Quality, language: Language) -> &'static str {
    let (french, english) = match quality {
        Quality::Low => ("Basse", "Low"),
        Quality::Medium => ("Moyenne", "Medium"),
        Quality::High => ("Haute", "High"),
    };
    in_language(language, french, english)
}

/// The choices for a detail of the models. Without one, the quality decides.
const ASKED: [Option<bool>; 3] = [None, Some(true), Some(false)];

/// The words for one of [`ASKED`]. Without a choice, they also say what the player gets.
fn asked_or_auto(asked: Option<bool>, shows: bool, language: Language) -> &'static str {
    let (french, english) = match (asked, shows) {
        (Some(true), _) => ("Oui", "On"),
        (Some(false), _) => ("Non", "Off"),
        (None, true) => ("Auto (oui)", "Auto (on)"),
        (None, false) => ("Auto (non)", "Auto (off)"),
    };
    in_language(language, french, english)
}

/// With a space that does not break, as French asks for.
fn percent_of(share: f32) -> String {
    format!("{:.0}\u{a0}%", share * 100.0)
}

/// Everything that the page changes.
#[derive(SystemParam)]
pub(super) struct Choices<'w> {
    pub(super) camera: ResMut<'w, CameraMode>,
    pub(super) quality: QualityPicker<'w>,
    /// Only on a device that has both a window and a full screen.
    fullscreen: Option<ResMut<'w, Fullscreen>>,
    look: LookChoice<'w>,
    halves: ResMut<'w, Halves>,
    pub(super) language: ResMut<'w, Spoken>,
    dashboard: ResMut<'w, Dashboard>,
    volumes: ResMut<'w, Volumes>,
    detail: ResMut<'w, ModelDetail>,
    shakes: ResMut<'w, Shakes>,
    gears: ResMut<'w, ManualGears>,
    sharpness: ResMut<'w, Sharpness>,
}

impl Choices<'_> {
    pub(super) fn value(&self, row: Row) -> String {
        let language = self.language.0;
        let name = |french, english| in_language(language, french, english).into();
        match row {
            Row::Camera => camera_name(*self.camera, language).into(),
            Row::Picture => quality_name(self.quality.now(), language).into(),
            Row::Fullscreen if self.fullscreen.as_ref().is_some_and(|full| full.0) => {
                name("Oui", "On")
            }
            Row::Fullscreen => name("Non", "Off"),
            Row::LookSpeed => percent_of(self.look.now().speed),
            Row::LookUp if self.look.now().invert_vertical => name("Inversé", "Inverted"),
            Row::LookUp => name("Normal", "Normal"),
            Row::Thumbs if self.halves.swapped => name("Échangés", "Swapped"),
            Row::Thumbs => name("Normaux", "Normal"),
            Row::Language => name("Français", "English"),
            Row::Shakes if self.shakes.0 => name("Oui", "On"),
            Row::Shakes => name("Non", "Off"),
            Row::Controls => name("Voir", "See"),
            Row::Gears if self.gears.0 => name("Manuelles", "Manual"),
            Row::Gears => name("Automatiques", "Automatic"),
            Row::Sharpness => format!("{}\u{a0}%", self.sharpness.0),
            Row::Dashboard(item) => self.dashboard.value(item, language),
            Row::Volume(group) => percent_of(self.volumes.of(group)),
            Row::Relief => {
                let shows = self.detail.has_relief(self.quality.level());
                asked_or_auto(self.detail.relief, shows, language).into()
            }
            Row::Round => {
                let shows = self.detail.is_round(self.quality.level());
                asked_or_auto(self.detail.round, shows, language).into()
            }
        }
    }

    /// Goes to the next value of `row`, or to the one before it.
    pub(super) fn change(&mut self, row: Row, forward: bool) {
        match row {
            Row::Camera => *self.camera = beside(&CameraMode::ALL, *self.camera, forward),
            Row::Picture => {
                let next = beside(&Quality::ALL, self.quality.now(), forward);
                self.quality.choose(next);
            }
            Row::Fullscreen => {
                if let Some(fullscreen) = &mut self.fullscreen {
                    fullscreen.0 = !fullscreen.0;
                }
            }
            Row::LookSpeed => {
                let next = self.look.now().beside(forward);
                self.look.choose(next);
            }
            Row::LookUp => {
                let now = self.look.now();
                let inverted = LookSettings { invert_vertical: !now.invert_vertical, ..now };
                self.look.choose(inverted);
            }
            Row::Thumbs => self.halves.swapped = !self.halves.swapped,
            Row::Language => self.language.0 = beside(&Language::ALL, self.language.0, forward),
            Row::Dashboard(item) => self.dashboard.change(item, forward),
            Row::Volume(group) => self.volumes.turn(group, forward),
            Row::Relief => self.detail.relief = beside(&ASKED, self.detail.relief, forward),
            Row::Round => self.detail.round = beside(&ASKED, self.detail.round, forward),
            Row::Shakes => self.shakes.0 = !self.shakes.0,
            Row::Gears => self.gears.0 = !self.gears.0,
            Row::Sharpness => {
                *self.sharpness = beside(&Sharpness::ALL, *self.sharpness, !forward);
            }
            // `drive` opens its page.
            Row::Controls => {}
        }
    }
}
