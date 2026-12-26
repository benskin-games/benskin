//! The great trees: a rider passes under the branches and between two roots, but not over them.

use bevy::prelude::*;

use super::{Solid, arc, round, slab};

/// Where the roots stop to get narrower towards the trunk, and where they start to, in metres.
const HIGH: f32 = 1.6;
const LOW: f32 = 0.5;

/// The foot of a tree, seen from above.
struct Foot {
    middle: Vec2,
    /// How far the trunk reaches at [`LOW`], at [`HIGH`], and over the head of a rider.
    trunk: [f32; 3],
    /// Where each root ends at [`LOW`].
    roots: &'static [(f32, f32)],
    /// Half the thickness of a root.
    thick: f32,
    /// How far a root reaches at [`HIGH`], as a share of its length at [`LOW`].
    above: f32,
}

const BAOBAB: Foot = Foot {
    middle: Vec2::new(0.35, 0.0),
    trunk: [4.1, 3.2, 2.8],
    roots: &[
        (1.3, -4.5),
        (-0.85, -4.2),
        (-3.0, -3.4),
        (-3.8, -2.4),
        (-4.2, -0.7),
        (-4.7, 1.2),
        (-3.3, 3.2),
        (-1.6, 4.0),
        (-0.4, 4.6),
        (1.2, 4.6),
        (2.2, 4.1),
        (2.8, 3.0),
        (4.7, 1.6),
        (5.0, -0.7),
        (4.2, -2.9),
        (2.4, -3.6),
    ],
    thick: 0.5,
    above: 0.78,
};

const KAPOK: Foot = Foot {
    middle: Vec2::new(0.0, 0.1),
    trunk: [0.95; 3],
    roots: &[
        (0.0, -3.7),
        (2.9, -2.45),
        (4.1, 1.25),
        (1.95, 3.5),
        (0.35, 1.6),
        (-2.05, 3.5),
        (-4.1, 1.3),
        (-1.8, 0.1),
        (-3.0, -2.4),
    ],
    thick: 0.2,
    above: 0.7,
};

pub(super) fn baobab(height: f32) -> Vec<Solid> {
    BAOBAB.solids(height)
}

pub(super) fn kapok(height: f32) -> Vec<Solid> {
    KAPOK.solids(height)
}

impl Foot {
    fn solids(&self, height: f32) -> Vec<Solid> {
        let [low, high, over] = self.trunk;
        let ring = |radius| arc(self.middle, radius, 23);
        let trunk = slab(&ring(high).zip(ring(low)).collect::<Vec<_>>(), LOW, HIGH);
        let roots = self.roots.iter().filter_map(|&end| self.root(end.into()));
        roots.chain(trunk).chain([round(self.middle, over, height)]).collect()
    }

    fn root(&self, end: Vec2) -> Option<Solid> {
        let along = end - self.middle;
        let aside = along.perp().normalize_or_zero() * self.thick;
        let above = self.middle + along * self.above;
        let corners = [(self.middle, self.middle), (above, end)]
            .map(|(top, low)| [(top + aside, low + aside), (top - aside, low - aside)]);
        slab(corners.as_flattened(), LOW, HIGH)
    }
}
