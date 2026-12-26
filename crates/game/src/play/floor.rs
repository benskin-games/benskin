//! Where the feet of people are: on the ground, or on a veranda, a step or the floor of a hall. The
//! rule is in `benskin_sim::floors`.

use benskin_sim::floors::Floors;
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{client, ground::Shape};

/// The raised floors of the town. `way_home.rs` fills them in, because the models know them.
#[derive(Resource, Debug, Default)]
pub(crate) struct Raised(pub(crate) Floors);

/// What people walk on. Everyone who walks near a building asks here, and not the [`Shape`].
#[derive(SystemParam)]
pub(crate) struct Floor<'w> {
    shape: Res<'w, Shape>,
    raised: Option<Res<'w, Raised>>,
}

impl Floor<'_> {
    /// The height of the ground, or of the floor that lies on it, at `x` and `z`.
    pub(crate) fn height(&self, x: f32, z: f32) -> f32 {
        let ground = self.shape.0.height(x, z);
        self.raised.as_ref().map_or(ground, |raised| raised.0.height((x, z), ground))
    }

    /// The middle of the body of someone who stands at `x` and `z`.
    pub(crate) fn body(&self, (x, z): (f32, f32)) -> Transform {
        Transform::from_xyz(x, self.height(x, z) + client::SIZE.y / 2.0, z)
    }
}
