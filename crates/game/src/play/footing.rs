//! How well anyone holds on to the ground where they are, and the grass that holds a bike back. The
//! rules are in `benskin_sim::slip` and `benskin_sim::grass`.

use benskin_sim::{
    relief::Relief,
    slip::{self, DRY},
    soil::Soils,
};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    ground::{Shape, Town},
    play::groves::GrassNearby,
    weather::Wetness,
};

/// The ground and how wet it is. Without a town or a weather, it is dry.
#[derive(SystemParam)]
pub(crate) struct Footing<'w> {
    shape: Option<Res<'w, Shape>>,
    town: Option<Res<'w, Town>>,
    wetness: Option<Res<'w, Wetness>>,
    grass: Option<Res<'w, GrassNearby>>,
}

/// The ground during one step.
pub(crate) struct Underfoot<'a> {
    /// The ground and how wet it is, unless it is dry.
    wet: Option<(&'a Relief, Soils, f32)>,
    grass: Option<&'a GrassNearby>,
}

impl Footing<'_> {
    /// Looks the soils up once, for everyone who moves in this step.
    pub(crate) fn now(&self) -> Underfoot<'_> {
        Underfoot { wet: self.wet(), grass: self.grass.as_deref() }
    }

    fn wet(&self) -> Option<(&Relief, Soils, f32)> {
        let (shape, town) = (self.shape.as_ref()?, self.town.as_ref()?);
        let wetness = self.wetness.as_ref()?.0;
        (wetness > 0.0).then(|| (&shape.0, town.0.shown().soils(), wetness))
    }
}

impl Underfoot<'_> {
    /// The share of the dry grip that is left at a place, from 0 to 1.
    pub(crate) fn grip(&self, at: Vec3) -> f32 {
        let grip = |(relief, soils, wetness): &(&Relief, Soils, f32)| {
            slip::grip(relief, soils, *wetness, (at.x, at.z))
        };
        self.wet.as_ref().map_or(DRY, grip)
    }

    /// How thick the grass is at a place, from 0 to 1.
    pub(crate) fn grass(&self, at: Vec3) -> f32 {
        self.grass.map_or(0.0, |grass| grass.thickness(at))
    }
}
