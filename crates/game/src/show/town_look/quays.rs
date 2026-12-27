//! What a quay is made of: the pieces of its wall, and the ship beside it.

use bevy::prelude::*;

/// A part of a quay that has a model. The files are in `port.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuayLook {
    /// A piece of the wall, with its tyres and its posts for the ropes.
    Wall,
    /// A ship that brings containers.
    Ship,
}

impl QuayLook {
    /// Both of them.
    pub const ALL: [Self; 2] = [Self::Wall, Self::Ship];

    /// Its size along `x`, up and along `z`, from its foot under the water.
    pub(super) fn size(self) -> Vec3 {
        match self {
            Self::Wall => Vec3::new(20.0, 3.9, 3.46),
            Self::Ship => Vec3::new(76.84, 24.4, 14.2),
        }
    }
}
