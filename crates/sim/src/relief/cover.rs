//! What covers the ground at a place, for whoever draws it.

use super::{
    ASPHALT, ASPHALT_AROUND_A_BUMP, EDGE_FROM_NOISE, EDGE_SEEN, KEPT, KEPT_BESIDE_A_ROAD, Relief,
    patterns::{ASPHALT_EDGE, ASPHALT_HALF_WIDTH, by_quality, dust, patch},
    road::{Road, paving},
};
use crate::{
    map::smooth,
    water::{BridgeKind, Built},
};

/// What covers the ground, in values that change little by little from place to place. A picture
/// can draw the edges between two surfaces from few of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cover {
    /// About how far inside the asphalt this place is, in metres. It is negative outside, and never
    /// further from 0 than [`Cover::FAR_INSIDE`].
    pub asphalt: f32,
    /// More than 0 where bare earth is dust, less where it is red. From -1 to 1.
    pub dust: f32,
    /// Distance from the middle of the nearest road, up to [`Cover::FAR_ACROSS`].
    pub across: f32,
    /// The same, but negative on one side of the road.
    pub side: f32,
    /// Place along the nearest road.
    pub along: f32,
    /// How well the road is cared for, from 0 to 1. It is 0 where two roads meet.
    pub kept: f32,
    /// About how far inside a road of paving stones this place is, in metres, from -1 to 1.
    pub paving: f32,
}

impl Cover {
    /// The highest `asphalt`.
    pub const FAR_INSIDE: f32 = EDGE_SEEN;
    /// The highest `across`.
    pub const FAR_ACROSS: f32 = 8.0;
}

impl Relief {
    /// What covers the ground of this map alone.
    pub(super) fn own_cover(&self, x: f32, z: f32) -> Cover {
        let far = Cover::FAR_ACROSS;
        let bare = Cover {
            asphalt: -EDGE_SEEN,
            dust: 1.0,
            across: far,
            side: far,
            along: 0.0,
            kept: 0.0,
            paving: -1.0,
        };
        let Some(seed) = self.seed else { return bare };
        let quality = self.quality(x, z);
        let from = by_quality(ASPHALT, quality) + ASPHALT_EDGE / 2.0;
        let (mut asphalt, mut nearest, mut second) = (-EDGE_SEEN, far, far);
        let (mut side, mut along) = (bare.side, bare.along);
        let roads: Vec<_> = self.roads(x, z).collect();
        for road in &roads {
            let patch = (patch(seed, road.across, road.along) - from) * EDGE_FROM_NOISE;
            let patch = match road {
                Road { paving: true, .. } => EDGE_SEEN,
                Road { is_path: true, .. } => -EDGE_SEEN,
                _ => patch,
            };
            asphalt = asphalt.max(patch.min(road.inside()));
            // Beside another road, the middle of this one goes away little by little.
            let across = road.across.abs() + (1.0 - road.share) * far;
            if across < nearest {
                (side, along) = (across.copysign(road.across), road.along);
            }
            (nearest, second) = (nearest.min(across), second.min(across.max(nearest)));
        }
        for (across, along) in self.built_bumps(x, z) {
            let (whole, none) = ASPHALT_AROUND_A_BUMP;
            let ahead = f32::midpoint(whole, none) - along;
            asphalt = asphalt.max(ahead.min(ASPHALT_HALF_WIDTH - 0.5 - across));
        }
        // A bridge has the same road from one rail to the other, and it ends there little by little, so
        // that the picture draws the edge where the rail is. Under planks there is no tar.
        let built = self.waters.built_near(x, z, EDGE_SEEN);
        let paving = paving(&roads);
        let road = match built {
            _ if self.waters.has_a_deck_at(x, z) => (-EDGE_SEEN, -1.0),
            Some(Built { kind: BridgeKind::Wood, inside: 0.0.., .. }) => (-EDGE_SEEN, -1.0),
            Some(Built { kind: BridgeKind::Wood, .. }) | None => (asphalt, paving),
            Some(Built { kind, inside, most }) => {
                let stones = if kind == BridgeKind::Paving { inside } else { -1.0 };
                let paving = if inside >= 0.0 { stones } else { paving.max(stones) };
                (asphalt.max(inside).min(most), paving.min(most))
            }
        };
        let (beside, away) = KEPT_BESIDE_A_ROAD;
        Cover {
            asphalt: road.0.min(EDGE_SEEN),
            dust: dust(seed, x, z),
            across: nearest,
            side,
            along,
            kept: smooth(KEPT.0, KEPT.1, quality) * smooth(beside, away, second),
            paving: road.1.clamp(-1.0, 1.0),
        }
    }
}
