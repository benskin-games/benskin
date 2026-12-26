//! How high the water of the rivers is now: a hard rain fills them. The sea stays where it is.

use benskin_sim::water::{LEVEL, Waters};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    ground::{Shape, Town},
    weather::Day,
};

/// The rivers and the sea of this map, as high as they are now. A test may have neither map nor day.
#[derive(SystemParam)]
pub(crate) struct RiverLevel<'w> {
    town: Option<Res<'w, Town>>,
    shape: Option<Res<'w, Shape>>,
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
        let risen = self.waters().map_or(0.0, |waters| waters.risen(at.x, at.y, self.flood()));
        LEVEL + self.hill(at) + risen
    }

    /// How far a hill lifts the river and its banks at this place. In the plain and at the sea, 0.
    pub(crate) fn hill(&self, at: Vec2) -> f32 {
        self.shape.as_ref().map_or(0.0, |shape| shape.0.lifted_flat(at.x, at.y))
    }

    /// Whether the river runs down a slope here. Such water is no level mirror.
    pub(crate) fn runs_down(&self, at: Vec2) -> bool {
        const LEVEL_ENOUGH: f32 = 0.01;
        let ahead = self.waters().map_or((0.0, 0.0), |waters| waters.flow(at.x, at.y));
        self.shape.as_ref().is_some_and(|it| it.0.steep(at.x, at.y, ahead).abs() > LEVEL_ENOUGH)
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
