//! How well anyone holds on to the ground where they are. The rule is in `benskin_sim::slip`.

use benskin_sim::{
    relief::Relief,
    slip::{self, DRY},
    soil::Soils,
};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    ground::{Shape, Town},
    weather::Wetness,
};

/// The ground and how wet it is. Without a town or a weather, it is dry.
#[derive(SystemParam)]
pub(crate) struct Footing<'w> {
    shape: Option<Res<'w, Shape>>,
    town: Option<Res<'w, Town>>,
    wetness: Option<Res<'w, Wetness>>,
}

/// The ground during one step.
pub(crate) struct Underfoot<'a>(Option<(&'a Relief, Soils, f32)>);

impl Footing<'_> {
    /// Looks the soils up once, for everyone who moves in this step.
    pub(crate) fn now(&self) -> Underfoot<'_> {
        let (Some(shape), Some(town), Some(wetness)) = (&self.shape, &self.town, &self.wetness)
        else {
            return Underfoot(None);
        };
        let is_wet = wetness.0 > 0.0;
        Underfoot(is_wet.then(|| (&shape.0, town.0.soils(), wetness.0)))
    }
}

impl Underfoot<'_> {
    /// The share of the dry grip that is left at a place, from 0 to 1.
    pub(crate) fn grip(&self, at: Vec3) -> f32 {
        let grip = |(relief, soils, wetness): &(&Relief, Soils, f32)| {
            slip::grip(relief, soils, *wetness, (at.x, at.z))
        };
        self.0.as_ref().map_or(DRY, grip)
    }
}
