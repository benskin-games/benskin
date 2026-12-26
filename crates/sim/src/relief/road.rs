//! The roads that shape the ground at one place, and which of them has paving stones there.

use super::{
    Relief,
    patterns::{ASPHALT_HALF_WIDTH, groove, ruts},
};
use crate::map::{HALF_WIDTH, smooth};

/// Another street starts beside the road of the main street, between these distances.
const LEAVES_THE_MAIN_ROAD: (f32, f32) = (6.0, 9.0);
/// The same where one road fades out next to another, for each step of its share of the ground.
const EDGE_FROM_SHARE: f32 = 3.0;

/// A road at one place.
pub(super) struct Road {
    /// How much of the ground it shapes there, from 0 to 1.
    pub(super) share: f32,
    pub(super) across: f32,
    pub(super) along: f32,
    /// Whether paving stones cover it.
    pub(super) paving: bool,
    /// Whether it is a path: one groove in bare earth.
    pub(super) is_path: bool,
    /// Where two roads meet, the better one goes on.
    quality: f32,
}

impl Road {
    /// How deep wheels wore the earth here.
    pub(super) fn worn(&self, seed: u32) -> f32 {
        let rule = if self.is_path { groove } else { ruts };
        rule(seed, self.across, self.along)
    }

    /// About how far inside the road a place is, in metres. It is negative beside it.
    pub(super) fn inside(&self) -> f32 {
        let share = (self.share - 0.5) * EDGE_FROM_SHARE;
        (ASPHALT_HALF_WIDTH - 0.5 - self.across.abs()).min(share)
    }
}

/// About how far inside a road of paving stones a place is with these roads. A better road that
/// they meet keeps its asphalt.
pub(super) fn paving(roads: &[Road]) -> f32 {
    let paved = roads.iter().filter(|road| road.paving);
    let inside = paved.map(|road| {
        let better = roads.iter().filter(|other| !other.paving && other.quality > road.quality);
        better.fold(road.inside(), |inside, other| inside.min(-other.inside()))
    });
    inside.fold(-1.0, f32::max).min(1.0)
}

impl Relief {
    /// The roads that shape the ground at `x`, `z`.
    pub(super) fn roads(&self, x: f32, z: f32) -> impl Iterator<Item = Road> {
        let main = self.streets.iter().filter(|street| street.main);
        // At its end, it fades out over a few metres, and another street may go on.
        let fades = |beyond| 1.0 - smooth(0.0, HALF_WIDTH, beyond);
        let nearest = main.map(|street| street.locate(x, z));
        let nearest = nearest.map(|place| (place.across.abs(), fades(place.beyond)));
        let is_endless = self.streets.is_empty() && !self.has_streets;
        let alone = if is_endless { (0.0, 1.0) } else { (f32::MAX, 0.0) };
        let nearest = nearest.fold(alone, |one, other| if other.1 > one.1 { other } else { one });
        let main = (nearest.1 > 0.0).then_some(Road {
            share: nearest.1,
            across: x,
            along: z,
            paving: false,
            is_path: false,
            quality: f32::MAX,
        });
        let (from, to) = LEAVES_THE_MAIN_ROAD;
        let away = 1.0 - nearest.1 * (1.0 - smooth(from, to, nearest.0.min(to)));
        let others = self.streets.iter().filter(move |street| !street.main && away > 0.0);
        let others = others.filter_map(move |street| {
            let place = street.locate(x, z);
            // Another place in the noise, or two streets would have the same patches.
            let along = street.before + place.along + 977.0 + 131.0 * f32::from(street.lane);
            let ends = 1.0 - smooth(0.0, HALF_WIDTH, place.beyond);
            let road = Road {
                share: away * ends,
                across: place.across,
                along,
                paving: street.paving,
                is_path: street.is_path(),
                quality: street.quality,
            };
            (place.beyond < HALF_WIDTH).then_some(road)
        });
        main.into_iter().chain(others)
    }

    /// The largest value of `rule` over the roads at `x`, `z`.
    pub(super) fn on_the_roads(&self, x: f32, z: f32, rule: impl Fn(&Road) -> f32) -> f32 {
        let values = self.roads(x, z).map(|road| road.share * rule(&road));
        values.fold(0.0, f32::max)
    }
}
