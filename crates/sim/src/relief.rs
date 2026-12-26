//! The shape of the ground, free of any engine: its height and what covers it.
//!
//! Everything comes from a seed. The height uses no function that machines round differently, such
//! as a sine, so the same seed gives the same street everywhere. Lengths are in metres.

use crate::{
    map::{
        Area, BumpKind, Hill, MAIN_SETBACK, Map, STRIP, SpeedBump, Street, WORN, quality, smooth,
    },
    water::{Bridge, BridgeKind, Waters},
};

mod hills;
mod hole;
mod nearby;
mod patterns;
mod road;
mod sides;

pub use hole::Hole;
use nearby::Nearby;
pub(crate) use patterns::noise;
use patterns::{
    ASPHALT_EDGE, ASPHALT_HALF_WIDTH, RUT_DEPTH, asphalt, asphalt_side, by_quality, dust, mix,
    patch,
};
use road::{Road, paving};

/// Distance between two swells of the ground.
const SWELL_LENGTH: f32 = 11.0;
const SWELL_HEIGHT: f32 = 0.25;
/// Distance between two of the bumps that a wheel feels.
const ROUGH_LENGTH: f32 = 2.8;
const ROUGH_HEIGHT: f32 = 0.12;
/// Noise above which old asphalt remains. Lower means more asphalt.
const ASPHALT_FROM: f32 = 0.38;
const ASPHALT_HEIGHT: f32 = 0.03;
/// How much of the bumps remains on bare earth, on a worn street and on the best road.
const ROUGHNESS: [f32; 3] = [1.25, 1.0, 0.12];
/// How much of the depth of the ruts remains on the same roads.
const RUTS: [f32; 3] = [2.2, 1.0, 0.0];
/// Noise above which asphalt remains, on the same roads. The noise goes from -1 to 1.
const ASPHALT: [f32; 3] = [1.3, ASPHALT_FROM, -1.2];
/// How far from its ends a main street starts to become as narrow as the others.
const NARROWS: f32 = 20.0;
/// How much of the unevenness of the ground remains at the very end of a main street.
const LEFT_AT_THE_ENDS: f32 = 0.5;
/// Half the width of the uneven ground of a street that is not a main one.
/// Its houses start there.
pub const SIDE_STREET: f32 = 8.0;
/// Around a speed bump, the ground is level up to the first distance, and rough again after the
/// second.
const LEVEL_AROUND_A_BUMP: (f32, f32) = (1.5, 8.0);
/// How far across the street the ground is level there, from the middle of the bump.
const LEVEL_BESIDE_A_BUMP: f32 = 10.0;
/// Whoever built a bump put asphalt around it: all of it up to the first distance along the
/// street, and none after the second.
const ASPHALT_AROUND_A_BUMP: (f32, f32) = (1.9, 3.1);
/// The same around a hole that holds water, as a share of the size of the hole.
const LEVEL_AROUND_WATER: (f32, f32) = (1.0, 2.0);
/// Beyond this distance from its edge, all asphalt looks the same, and so does all bare earth.
const EDGE_SEEN: f32 = 2.0;
/// Metres to the edge of a patch, for each step of the noise that makes the patches.
const EDGE_FROM_NOISE: f32 = 4.0;
/// Quality above which a road starts to look cared for, and from which it fully does.
const KEPT: (f32, f32) = (0.6, 0.85);
/// Nobody cares for the middle of a crossing: up to the first distance from the second road, not
/// at all, and from the other one, as much as anywhere.
const KEPT_BESIDE_A_ROAD: (f32, f32) = (5.0, 8.0);
/// How far around a hole its wet earth spreads, as a share of the size of the hole.
const WET_AROUND: f32 = 0.5;
/// How far outside a part of the ground its slopes are looked for.
const ASKED_AROUND: f32 = 3.0;

/// What covers the ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Surface {
    /// Dry dust.
    Dust,
    /// Bare red earth.
    RedEarth,
    /// Wet earth, at the bottom of a hole.
    WetEarth,
    /// What remains of an old layer of asphalt.
    Asphalt,
    /// Interlocking stones of concrete.
    Paving,
}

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

/// The ground of one street.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Relief {
    seed: Option<u32>,
    holes: Vec<Hole>,
    bumps: Vec<SpeedBump>,
    /// The streets of the map. Without any, the ground is one endless worn street.
    streets: Vec<Street>,
    /// Whether this is a part of a map, where a place far from every street is a level yard.
    has_streets: bool,
    waters: Waters,
    /// What lifts the ground.
    hills: Vec<Hill>,
    /// Small parts of the ground of a whole map, which answer faster.
    nearby: Option<Nearby>,
}

impl Relief {
    /// Perfectly level ground at height 0, to judge one thing at a time.
    #[must_use]
    pub fn flat() -> Self {
        Self::default()
    }

    /// The uneven ground of a street. It is level around each speed bump.
    #[must_use]
    pub fn uneven(seed: u32, bumps: Vec<SpeedBump>) -> Self {
        Self { seed: Some(seed), bumps, ..Self::default() }
    }

    /// The ground of every street of a map.
    #[must_use]
    pub fn of(map: &Map) -> Self {
        let uneven = Self::uneven(map.seed, map.bumps.clone()).on_hills(map.hills.clone());
        let nearby = Some(Nearby::default());
        Self { streets: map.streets.clone(), waters: map.waters.clone(), nearby, ..uneven }
    }

    /// The same ground inside `area`, faster to ask: it forgets what is too far to matter there.
    #[must_use]
    pub fn within(&self, area: &Area) -> Self {
        let reach = |hole: &Hole| LEVEL_AROUND_WATER.1 * hole.half_width.max(hole.half_length);
        let holes = self.holes.iter().copied();
        let holes: Vec<_> =
            holes.filter(|hole| area.grown(1.0).distance(hole.x, hole.z) <= reach(hole)).collect();
        // Water is as high as the ground at the middle of its hole, which can be outside.
        let asked = area.grown(ASKED_AROUND + holes.iter().map(reach).fold(0.0, f32::max));
        let near = |street: &&Street| {
            let far = if street.main { STRIP } else { SIDE_STREET };
            street.area(0.0).grown(far).overlaps(asked)
        };
        Self {
            holes,
            streets: self.streets.iter().filter(near).copied().collect(),
            has_streets: self.has_streets || !self.streets.is_empty(),
            waters: self.waters.within(&asked),
            hills: self.hills.iter().filter(|hill| hill.touches(&asked)).copied().collect(),
            nearby: None,
            ..self.clone()
        }
    }

    /// The same ground with these holes in it.
    #[must_use]
    pub fn with_holes(self, holes: Vec<Hole>) -> Self {
        Self { holes, nearby: self.nearby.map(|_| Nearby::default()), ..self }
    }

    /// Height of what one stands on: the ground, or a bridge over it.
    #[must_use]
    pub fn height(&self, x: f32, z: f32) -> f32 {
        if let Some(near) = self.near(x, z) {
            return near.height(x, z);
        }
        if self.waters.bridge_at(x, z).is_some() {
            return Bridge::HEIGHT;
        }
        self.ground(x, z)
    }

    /// Height of the ground, also under a bridge.
    #[must_use]
    pub fn ground(&self, x: f32, z: f32) -> f32 {
        if let Some(near) = self.near(x, z) {
            return near.ground(x, z);
        }
        self.waters.bed(x, z) + self.rim(x, z)
            - self.holes.iter().map(|hole| hole.drop(x, z)).sum::<f32>()
    }

    /// Height the ground would have without its holes: at the centre of a hole, that of its rim.
    #[must_use]
    pub fn rim(&self, x: f32, z: f32) -> f32 {
        let (level, rough) = LEVEL_AROUND_WATER;
        self.holes.iter().filter(|hole| hole.holds_water).fold(
            self.unbroken(x, z),
            |height, hole| {
                let distance = hole.distance_squared(x, z);
                if distance >= rough * rough {
                    return height;
                }
                let share = smooth(level * level, rough * rough, distance);
                mix(self.unbroken(hole.x, hole.z), height, share)
            },
        )
    }

    /// What covers the ground.
    #[must_use]
    pub fn surface(&self, x: f32, z: f32) -> Surface {
        if let Some(near) = self.near(x, z) {
            return near.surface(x, z);
        }
        if self.holes.iter().any(|hole| hole.distance_squared(x, z) < 1.0) {
            return Surface::WetEarth;
        }
        let Some(seed) = self.seed else { return Surface::Dust };
        if self.asphalt(seed, self.quality(x, z), x, z) > 0.5 {
            let roads: Vec<_> = self.roads(x, z).collect();
            if paving(&roads) > 0.0 { Surface::Paving } else { Surface::Asphalt }
        } else if dust(seed, x, z) > 0.0 {
            Surface::Dust
        } else {
            Surface::RedEarth
        }
    }

    /// The same as [`Relief::surface`] without the holes, for a picture of the ground.
    #[must_use]
    pub fn cover(&self, x: f32, z: f32) -> Cover {
        if let Some(near) = self.near(x, z) {
            return near.cover(x, z);
        }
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
        // A bridge has the same road from one rail to the other. Under planks there is no tar.
        let bridge = self.waters.bridge_at(x, z).map(|bridge| bridge.kind);
        let (beside, away) = KEPT_BESIDE_A_ROAD;
        Cover {
            asphalt: match bridge {
                Some(BridgeKind::Wood) => -EDGE_SEEN,
                Some(_) => EDGE_SEEN,
                None => asphalt.min(EDGE_SEEN),
            },
            dust: dust(seed, x, z),
            across: nearest,
            side,
            along,
            kept: smooth(KEPT.0, KEPT.1, quality) * smooth(beside, away, second),
            paving: match bridge {
                Some(BridgeKind::Paving) => 1.0,
                Some(_) => -1.0,
                None => paving(&roads),
            },
        }
    }

    /// How wet the earth of the holes is: 1 inside a hole, 0 away from them, half on the rim.
    #[must_use]
    pub fn wet_earth(&self, x: f32, z: f32) -> f32 {
        let wet = self.holes.iter().map(|hole| {
            let from_the_middle = hole.distance_squared(x, z).sqrt();
            0.5 + (1.0 - from_the_middle) / (2.0 * WET_AROUND)
        });
        wet.fold(0.0, f32::max).min(1.0)
    }

    /// How much cars wore the ground here into a rut, from 0 to 1.
    #[must_use]
    pub fn worn(&self, x: f32, z: f32) -> f32 {
        let Some(seed) = self.seed else { return 0.0 };
        self.on_the_roads(x, z, |road| road.worn(seed)) / RUT_DEPTH
    }

    /// Height of the ground without any hole.
    fn unbroken(&self, x: f32, z: f32) -> f32 {
        self.lifted(x, z) + self.unevenness(x, z)
    }

    /// The ground as if every place was on a road: how far a street reaches is in `sides`.
    fn rough(&self, seed: u32, x: f32, z: f32) -> f32 {
        let (level, rough) = LEVEL_AROUND_A_BUMP;
        let share = self.bumps.iter().map(|bump| {
            let (across, along) = bump.locate(x, z);
            smooth(level, rough, along.max(across - LEVEL_BESIDE_A_BUMP))
        });
        let share = share.fold(self.flatter_at_the_ends(x, z), f32::min);
        let share = share * self.waters.unevenness(x, z);
        let swell = SWELL_HEIGHT * noise(seed, x / SWELL_LENGTH, z / SWELL_LENGTH);
        let bumps = ROUGH_HEIGHT * noise(seed ^ 0x17, x / ROUGH_LENGTH, z / ROUGH_LENGTH);
        let quality = self.quality(x, z);
        let (ruts, asphalt) = (self.ruts(seed, quality, x, z), self.asphalt(seed, quality, x, z));
        let bumps = bumps * by_quality(ROUGHNESS, quality) * self.driven_on(x, z);
        share * (swell + bumps - ruts + ASPHALT_HEIGHT * asphalt)
    }

    fn quality(&self, x: f32, z: f32) -> f32 {
        if self.streets.is_empty() { WORN } else { quality(&self.streets, x, z) }
    }

    /// How much of the unevenness remains near an end of a main street. The ground is made of other
    /// cells there than on the street that goes on, and a small unevenness fits both.
    fn flatter_at_the_ends(&self, x: f32, z: f32) -> f32 {
        let main = self.streets.iter().filter(|street| street.main);
        let away = main.map(|street| {
            let place = street.locate(x, z);
            // Another street that passes the same line far away stays as it is.
            self.to_an_end(street, place.along).abs().max(place.across.abs() - MAIN_SETBACK)
        });
        mix(LEFT_AT_THE_ENDS, 1.0, smooth(0.0, NARROWS, away.fold(NARROWS, f32::min)))
    }

    /// How far this place on a part of the main street is from the nearest end of the whole street.
    fn to_an_end(&self, street: &Street, along: f32) -> f32 {
        let goes_on = |end: (f32, f32)| {
            let mut main = self.streets.iter().filter(|it| it.main && *it != street);
            main.any(|it| it.from == end || it.to == end)
        };
        let ends = [(street.from, along), (street.to, street.length() - along)];
        let ends = ends.into_iter().filter(|(end, _)| !goes_on(*end));
        ends.map(|(_, away)| away)
            .min_by(|one, other| one.abs().total_cmp(&other.abs()))
            .unwrap_or(NARROWS)
    }

    /// Depth of the two ruts that cars left, side by side.
    fn ruts(&self, seed: u32, quality: f32, x: f32, z: f32) -> f32 {
        let depth = by_quality(RUTS, quality);
        depth * self.on_the_roads(x, z, |road| road.worn(seed))
    }

    /// How much of the asphalt remains: 0 for none, 1 for its full height.
    fn asphalt(&self, seed: u32, quality: f32, x: f32, z: f32) -> f32 {
        let from = by_quality(ASPHALT, quality);
        let road = self.on_the_roads(x, z, |road| {
            if road.is_path {
                return 0.0;
            }
            asphalt(seed, if road.paving { ASPHALT[2] } else { from }, road.across, road.along)
        });
        self.built_bumps(x, z).fold(road, |most, (across, along)| {
            let (whole, none) = ASPHALT_AROUND_A_BUMP;
            most.max(asphalt_side(across) * (1.0 - smooth(whole, none, along)))
        })
    }

    /// How far `x`, `z` is across and along the street from each bump that is made of asphalt.
    fn built_bumps(&self, x: f32, z: f32) -> impl Iterator<Item = (f32, f32)> {
        let built = self.bumps.iter().filter(|bump| bump.kind == BumpKind::Built);
        built.map(move |bump| bump.locate(x, z))
    }
}

#[cfg(test)]
mod tests;
