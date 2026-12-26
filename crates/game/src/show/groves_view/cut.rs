//! How the plants around the camera are cut into meshes. The engine leaves out a mesh that lies outside
//! the picture, so the plants behind the player cost nothing.

use std::f32::consts::TAU;

use benskin_sim::quality::Level;
use bevy::math::Vec2;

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

    /// How many meshes go to the graphics chip in one frame. The squares of a phone are as much work
    /// together as one slice of a computer.
    pub(super) fn at_once(self) -> usize {
        match self {
            Self::Slices(_) => 1,
            Self::Squares(_) => self.count(),
        }
    }
}

/// The triangles to draw for a camera that looks in the direction with most of them: the part with a
/// shadow, once more for each step of the shadows, and half of the slices at most, with those that
/// the edge of the picture cuts. The squares count as if all of them were in the picture.
pub(super) fn in_view(level: Level, cut: Cut, copses: &[Copse]) -> usize {
    let each: Vec<usize> = copses.iter().map(Copse::triangles).collect();
    let Some((near, far)) = each.split_first() else { return 0 };
    let half = match cut {
        Cut::Slices(_) => (far.len().div_ceil(2) + 1).min(far.len()),
        Cut::Squares(_) => far.len(),
    };
    let seen = |first| (0..half).map(|it| far[(first + it) % far.len()]).sum();
    let settings = level.settings();
    let shadows = if settings.shadows { settings.cascades } else { 0 };
    near * (1 + shadows) + (0..far.len()).map(seen).fold(0, usize::max)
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
