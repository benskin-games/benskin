//! Who works beside the street: their models, their clothes and their hours.

use bevy::prelude::*;

use crate::view::{BIKE_RED, CREAM, RIPE_PLANTAIN, UNIFORM};

/// The hour when those who work after dark come. A day ends in the night.
const EVENING: f32 = 18.0;

/// Someone who works beside the street.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Worker {
    /// She sells at a stall.
    StallOwner,
    /// He grills fish and meat after dark.
    GrillCook,
    /// He sits at the gate of a rich house at night.
    NightGuard,
    /// The player's bike is theirs, and they wait for the fee.
    BikeOwner,
    /// He repairs bikes at the workshop.
    Mechanic,
    /// He washes bikes beside the road.
    Washer,
    /// He waits for work at the port, in the shirt of the dockers' team.
    Docker,
}

impl Worker {
    /// Everyone.
    pub const ALL: [Self; 7] = [
        Self::StallOwner,
        Self::GrillCook,
        Self::NightGuard,
        Self::BikeOwner,
        Self::Mechanic,
        Self::Washer,
        Self::Docker,
    ];

    /// The name of their model.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::StallOwner => "stall-owner",
            Self::GrillCook => "grill-cook",
            Self::NightGuard => "night-guard",
            Self::BikeOwner => "bike-owner",
            // The same man in other clothes.
            Self::Mechanic | Self::Washer => "mechanic",
            // Off duty, one of them rides a bike.
            Self::Docker => "rider-football",
        }
    }

    /// The textures of their other clothes.
    pub(crate) fn coats(self) -> &'static [&'static str] {
        match self {
            Self::StallOwner => &[
                "models/stall-owner-indigo-small.png",
                "models/stall-owner-sunday-small.png",
                "models/stall-owner-clay-small.png",
            ],
            Self::GrillCook => {
                &["models/grill-cook-white-small.png", "models/grill-cook-green-small.png"]
            }
            Self::NightGuard => {
                &["models/night-guard-navy-small.png", "models/night-guard-olive-small.png"]
            }
            // The player must know them again, and the dockers all play in one team.
            Self::BikeOwner | Self::Mechanic | Self::Docker => &[],
            Self::Washer => &["models/mechanic-green-small.png"],
        }
    }

    /// Whether they are there at this hour.
    pub(super) fn is_at_work(self, hour: f32) -> bool {
        match self {
            Self::GrillCook | Self::NightGuard => hour >= EVENING,
            Self::StallOwner | Self::BikeOwner | Self::Mechanic | Self::Washer | Self::Docker => {
                true
            }
        }
    }

    /// The colour of the plain shape that stands in for them.
    pub(super) fn color(self) -> Color {
        match self {
            Self::StallOwner => RIPE_PLANTAIN,
            Self::GrillCook | Self::Docker => BIKE_RED,
            Self::NightGuard | Self::Mechanic | Self::Washer => UNIFORM,
            Self::BikeOwner => CREAM,
        }
    }
}
