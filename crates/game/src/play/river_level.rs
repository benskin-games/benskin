//! How high the water of the rivers is now: a hard rain fills them. The sea stays where it is.

use benskin_sim::water::{LEVEL, Waters};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{ground::Town, weather::Day};

/// The rivers and the sea of this map, as high as they are now. A test may have neither map nor day.
#[derive(SystemParam)]
pub(crate) struct RiverLevel<'w> {
    town: Option<Res<'w, Town>>,
    day: Option<Res<'w, Day>>,
}

impl RiverLevel<'_> {
    /// The waters of this map, without the rain in them.
    pub(crate) fn waters(&self) -> Option<&Waters> {
        self.town.as_ref().map(|town| &town.0.shown().waters).filter(|waters| !waters.is_empty())
    }

    /// How full the rivers are, from 0 for their usual level to 1 for a flood.
    pub(crate) fn flood(&self) -> f32 {
        self.day.as_ref().map_or(0.0, |day| day.flood())
    }

    /// The height of the open water at this place, whether there is any or not.
    pub(crate) fn surface(&self, at: Vec2) -> f32 {
        LEVEL + self.waters().map_or(0.0, |waters| waters.risen(at.x, at.y, self.flood()))
    }

    /// Where a river carries what floats here, in metres per second.
    pub(crate) fn current(&self, at: Vec2) -> Vec2 {
        self.waters().map_or(Vec2::ZERO, |waters| waters.current(at.x, at.y, self.flood()).into())
    }

    /// How deep the open water is: 0 on dry ground.
    pub(crate) fn depth(&self, at: Vec2) -> f32 {
        self.waters().map_or(0.0, |waters| waters.depth_in_flood(at.x, at.y, self.flood()))
    }
}
