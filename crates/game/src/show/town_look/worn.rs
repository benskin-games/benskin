//! The models that wear a texture, and where they stand.

use std::f32::consts::FRAC_PI_2;

use benskin_sim::{clutter::Clutter, map::BuildingKind, quality::Platform};
use bevy::prelude::*;

use super::{Look, Part, detailed, hospital, port, quarry, scrap, village};
use crate::{goods_look, landmark_look, ministry_look, mosque_look, vehicle_look, village_look};

/// A model that wears a texture, and where it stands in its look.
pub(crate) struct Worn {
    /// The whole one, and a light copy that shows the same texture.
    pub(crate) files: [&'static str; 2],
    pub(crate) place: Transform,
}

impl Look {
    /// Its models when a texture gives their colours, as for a vehicle or a ministry. They all wear the
    /// same one. Empty for a look with plain colours.
    pub(crate) fn textured(self) -> Vec<Worn> {
        if matches!(self, Self::Detailed(..)) {
            return detailed::detailed(&self.parts()).into_iter().collect();
        }
        let files = match self {
            Self::Vehicle(kind) => Some(vehicle_look::models(kind)),
            Self::Quay(_) => port::models(self),
            Self::Building(BuildingKind::Scrapyard, _) => {
                Some(["building-scrapyard", "building-scrapyard-simple"])
            }
            Self::Building(kind, edition) => quarry::models(kind)
                .or_else(|| hospital::models(kind))
                .or_else(|| port::models(self))
                .or_else(|| scrap::models(self))
                .or_else(|| ministry_look::models(kind, edition))
                .or_else(|| village_look::models(kind, edition))
                .or_else(|| landmark_look::models(kind))
                .or_else(|| mosque_look::models(kind))
                .or_else(|| village::models(self)),
            _ => village::models(self),
        };
        let mut worn: Vec<Worn> =
            files.into_iter().map(|files| Worn { files, place: self.turned() }).collect();
        if self.is_spread_goods() {
            worn.extend(self.parts().into_iter().filter_map(|part| match part {
                Part::Model(name, place) => {
                    Some(Worn { files: goods_look::of(name)?.files, place })
                }
                Part::Plain(..) => None,
            }));
        }
        if Platform::of_this_build() == Platform::Phone {
            for it in &mut worn {
                it.files = on_a_phone(it.files);
            }
        }
        worn
    }

    /// Whether a texture gives its colours.
    pub(crate) fn is_textured(self) -> bool {
        !self.textured().is_empty()
    }

    /// Where the files of `textured` stand, seen from the middle of its ground. The front of a vehicle
    /// or a boat is at `-x` in its file, and that of anything else at `+z`.
    pub(crate) fn turned(self) -> Transform {
        match self {
            Self::Vehicle(_)
            | Self::Beside(Clutter::Boat | Clutter::BlueBoat | Clutter::OldBoat) => {
                Transform::from_rotation(Quat::from_rotation_y(FRAC_PI_2))
            }
            Self::Building(kind, edition) => {
                Transform::from_xyz(0.0, 0.0, ministry_look::ahead(kind, edition))
            }
            _ => Transform::IDENTITY,
        }
    }
}

/// What a phone shows of a model with a simple copy: only that copy. Its package leaves out the whole
/// model, so that it stays small.
fn on_a_phone([whole, light]: [&'static str; 2]) -> [&'static str; 2] {
    if light.ends_with("-simple") { [light; 2] } else { [whole, light] }
}
