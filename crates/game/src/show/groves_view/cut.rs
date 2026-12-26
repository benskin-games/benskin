//! How the plants around the camera are cut into meshes. The engine leaves out a mesh that lies outside
//! the picture, so the plants behind the player cost nothing.

use std::f32::consts::TAU;

use benskin_sim::quality::Level;
use bevy::math::Vec2;

use super::reach::Ring;
use crate::flora::Copse;

/// Slices go to the graphics chip together up to this many bytes in a frame of 60 in a second. More
/// makes the frame too long.
const TOGETHER: f32 = 2.0 * 1024.0 * 1024.0;
/// Where frames take longer, more go in each, or the plants would come after the bike. Up to so many times
/// as many.
const MOST_LATE: f32 = 3.0;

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

    /// How many of the next meshes, of these sizes in bytes, go to the graphics chip in a frame that
    /// takes so many seconds.
    pub(super) fn at_once(self, sizes: impl Iterator<Item = usize>, frame: f32) -> usize {
        match self {
            // A large slice goes alone, and small ones go together.
            Self::Slices(_) => {
                let most = TOGETHER * (frame * 60.0).clamp(1.0, MOST_LATE);
                let sums = sizes.scan(0, |sum, size| {
                    *sum += size;
                    Some(*sum)
                });
                sums.take_while(|sum| *sum as f32 <= most).count().max(1)
            }
            Self::Squares(_) => 3,
        }
    }

    /// How many of these triangles are in the meshes that a camera sees, in the direction with most of
    /// them: half of the slices, with those that the edge of the picture cuts, or all squares, because
    /// the camera may stand in an outer one and look across.
    fn in_view(self, each: &[usize]) -> usize {
        match self {
            Self::Slices(_) => {
                let half = (each.len().div_ceil(2) + 1).min(each.len());
                let seen = |first| (0..half).map(|it| each[(first + it) % each.len()]).sum();
                (0..each.len()).map(seen).fold(0, usize::max)
            }
            Self::Squares(_) => each.iter().sum(),
        }
    }
}

/// The triangles of a ring to draw for a camera that looks in the direction with most of them. Those
/// with a shadow count once more for each step of the shadows.
pub(super) fn in_view(level: Level, ring: &Ring, copses: &[Copse]) -> usize {
    let each: Vec<usize> = copses.iter().map(Copse::triangles).collect();
    let (near, rest) = each.split_at(usize::from(ring.casters));
    let (far, portraits) = rest.split_at(ring.cut.count());
    let settings = level.settings();
    let shadows = if settings.shadows { settings.cascades } else { 0 };
    near.iter().sum::<usize>() * (1 + shadows)
        + ring.cut.in_view(far)
        + Cut::Slices(ring.portraits).in_view(portraits)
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
    fn small_slices_go_together_and_a_large_one_goes_alone() {
        let together = TOGETHER as usize;
        let at_once = |sizes: &[usize]| Cut::Slices(6).at_once(sizes.iter().copied(), 1.0 / 120.0);
        assert_eq!(at_once(&[together / 4; 6]), 4);
        assert_eq!(at_once(&[together * 3, 1]), 1);
        assert_eq!(at_once(&[1, together * 3]), 1);
        let late = Cut::Slices(6).at_once([together / 2; 6].into_iter(), 1.0 / 30.0);
        assert_eq!(late, 4, "a slow device never falls behind");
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
