//! How the plants around the camera are cut into meshes. The engine leaves out a mesh that lies outside
//! the picture, so the plants behind the player cost nothing.

use std::f32::consts::TAU;

use benskin_sim::quality::Level;
use bevy::math::Vec2;

use super::reach::Ring;
use crate::flora::Copse;

/// How the plants further away share their meshes. Those with a shadow have a mesh of their own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Cut {
    /// This many equal slices, as of a cake.
    Slices(u8),
    /// Nine squares: a small one around the middle, up to this far from it in metres, and the eight
    /// around it. The camera is often some metres behind the middle, so it stands in most slices, but
    /// only in one or two squares. A phone draws half as many plants this way, for about three more
    /// draw calls.
    Squares(f32),
}

impl Cut {
    pub(super) fn count(self) -> usize {
        match self {
            Self::Slices(count) => count.into(),
            Self::Squares(_) => 9,
        }
    }

    /// The mesh of a plant this far from the middle.
    pub(super) fn part_of(self, away: Vec2) -> usize {
        match self {
            Self::Slices(count) => {
                let turn = away.to_angle() / TAU + 0.5;
                (turn * f32::from(count)) as usize % usize::from(count)
            }
            Self::Squares(edge) => {
                let column = |at: f32| usize::from(at > -edge) + usize::from(at > edge);
                3 * column(away.x) + column(away.y)
            }
        }
    }

    /// How many meshes go to the graphics chip in one frame. Three squares are less work than one slice
    /// of a better level.
    pub(super) fn at_once(self) -> usize {
        match self {
            Self::Slices(_) => 1,
            Self::Squares(_) => 3,
        }
    }

    /// How many of these triangles are in the meshes that a camera sees, in the direction with most of
    /// them: half of the slices, with those that the edge of the picture cuts, or all squares but the
    /// three behind it.
    fn in_view(self, each: &[usize]) -> usize {
        match self {
            Self::Slices(_) => {
                let half = (each.len().div_ceil(2) + 1).min(each.len());
                let seen = |first| (0..half).map(|it| each[(first + it) % each.len()]).sum();
                (0..each.len()).map(seen).fold(0, usize::max)
            }
            Self::Squares(_) => {
                let behind = [[0, 1, 2], [6, 7, 8], [0, 3, 6], [2, 5, 8]];
                let least = behind.map(|side| side.map(|it| each[it]).iter().sum::<usize>());
                each.iter().sum::<usize>() - least.into_iter().min().unwrap_or(0)
            }
        }
    }
}

/// The triangles of a ring to draw for a camera that looks in the direction with most of them. Those
/// with a shadow count once more for each step of the shadows.
pub(super) fn in_view(level: Level, ring: &Ring, copses: &[Copse]) -> usize {
    let each: Vec<usize> = copses.iter().map(Copse::triangles).collect();
    let (near, far) = each.split_at(usize::from(ring.casters));
    let settings = level.settings();
    let shadows = if settings.shadows { settings.cascades } else { 0 };
    near.iter().sum::<usize>() * (1 + shadows) + ring.cut.in_view(far)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_holds_only_what_lies_on_its_side() {
        let cut = Cut::Squares(8.0);
        let middle = cut.part_of(Vec2::ZERO);
        assert_eq!(cut.part_of(Vec2::new(7.0, -7.0)), middle);
        let mut around: Vec<usize> = [-20.0, 0.0, 20.0]
            .into_iter()
            .flat_map(|x| [-20.0, 0.0, 20.0].map(|z| cut.part_of(Vec2::new(x, z))))
            .collect();
        assert_eq!(cut.part_of(Vec2::new(60.0, 9.0)), cut.part_of(Vec2::splat(20.0)));
        around.sort_unstable();
        assert_eq!(around, (0..cut.count()).collect::<Vec<_>>());
    }

    #[test]
    fn each_direction_has_its_slice() {
        let cut = Cut::Slices(6);
        for degrees in -180_i16..180 {
            let part = cut.part_of(Vec2::from_angle(f32::from(degrees).to_radians()));
            assert!(part < cut.count(), "{degrees}: {part}");
        }
    }
}
