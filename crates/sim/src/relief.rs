//! The shape of the ground, free of any engine: its height and what covers it.
//!
//! Everything comes from a seed. The height uses no function that machines round differently, such
//! as a sine, so the same seed gives the same street everywhere. Lengths are in metres.

use crate::map::{Area, HALF_WIDTH, Map, STRIP, Street, WORN, quality, smooth};

/// Distance between two swells of the ground.
const SWELL_LENGTH: f32 = 11.0;
const SWELL_HEIGHT: f32 = 0.25;
/// Distance between two of the bumps that a wheel feels.
const ROUGH_LENGTH: f32 = 2.8;
const ROUGH_HEIGHT: f32 = 0.12;

/// Distance from the middle of the street to each of the two ruts.
const RUT_OFFSET: f32 = 1.0;
const RUT_HALF_WIDTH: f32 = 0.45;
const RUT_DEPTH: f32 = 0.045;
/// How far the ruts wander sideways.
const RUT_WANDER: f32 = 0.5;
const RUT_WANDER_LENGTH: f32 = 17.0;

/// Size of the patches of asphalt, and of the areas of dust and red earth.
const PATCH_LENGTH: f32 = 6.0;
/// Noise above which old asphalt remains. Lower means more asphalt.
const ASPHALT_FROM: f32 = 0.38;
/// Noise over which the broken edge of the asphalt climbs to its full height.
const ASPHALT_EDGE: f32 = 0.12;
const ASPHALT_HEIGHT: f32 = 0.03;
/// Half the width of the strip that was once asphalted.
const ASPHALT_HALF_WIDTH: f32 = 5.0;

/// How much of the bumps remains on bare earth, on a worn street and on the best road.
const ROUGHNESS: [f32; 3] = [1.25, 1.0, 0.12];
/// How much of the depth of the ruts remains on the same roads.
const RUTS: [f32; 3] = [2.2, 1.0, 0.0];
/// Noise above which asphalt remains, on the same roads. The noise goes from -1 to 1.
const ASPHALT: [f32; 3] = [1.3, ASPHALT_FROM, -1.2];

/// The ground beside the main street goes down to level ground between these distances from its
/// middle. The yards behind are level.
const MAIN_SIDES: (f32, f32) = (19.0, STRIP);
/// The same for the other streets.
const SIDES: (f32, f32) = (6.0, SIDE_STREET);
/// Half the width of the uneven ground of a street that is not a main one.
pub const SIDE_STREET: f32 = 10.0;
/// Another street starts beside the road of the main street, between these distances.
const LEAVES_THE_MAIN_ROAD: (f32, f32) = (6.0, 9.0);

/// Around a speed bump, the ground is level up to the first distance, and rough again after the
/// second.
const LEVEL_AROUND_A_BUMP: (f32, f32) = (1.5, 8.0);
/// The same around a hole that holds water, as a share of the size of the hole.
const LEVEL_AROUND_WATER: (f32, f32) = (1.0, 2.0);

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
}

/// A round hole: a pothole, or a dip that holds a puddle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hole {
    /// Centre, across the street.
    pub x: f32,
    /// Centre, along the street.
    pub z: f32,
    /// From the centre to the rim, across the street.
    pub half_width: f32,
    /// From the centre to the rim, along the street.
    pub half_length: f32,
    /// From the rim to the bottom.
    pub depth: f32,
    /// Whether the ground around it is level, so water lies in it.
    pub holds_water: bool,
}

impl Hole {
    /// Squared distance to the centre: 0 there, 1 on the rim.
    fn distance_squared(&self, x: f32, z: f32) -> f32 {
        let across = (x - self.x) / self.half_width;
        let along = (z - self.z) / self.half_length;
        across * across + along * along
    }

    /// How far water reaches from the centre when its level is `below` the rim, as a share of the
    /// distance to the rim: 1 when the hole is full, 0 when it is empty.
    #[must_use]
    pub fn reach(&self, below: f32) -> f32 {
        let empty = (below / self.depth).clamp(0.0, 1.0).sqrt();
        (1.0 - empty).sqrt()
    }

    fn drop(&self, x: f32, z: f32) -> f32 {
        let inside = (1.0 - self.distance_squared(x, z)).max(0.0);
        self.depth * inside * inside
    }
}

/// The ground of one street.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Relief {
    seed: Option<u32>,
    holes: Vec<Hole>,
    bumps: Vec<f32>,
    /// The streets of the map. Without any, the ground is one endless worn street.
    streets: Vec<Street>,
    /// Whether this is a part of a map, where a place far from every street is a level yard.
    has_streets: bool,
}

impl Relief {
    /// Perfectly level ground at height 0, to judge one thing at a time.
    #[must_use]
    pub fn flat() -> Self {
        Self::default()
    }

    /// The uneven ground of a street. It is level around each speed bump, given by its place along
    /// the street.
    #[must_use]
    pub fn uneven(seed: u32, bumps: Vec<f32>) -> Self {
        Self { seed: Some(seed), bumps, ..Self::default() }
    }

    /// The ground of every street of a map, with speed bumps on the main street.
    #[must_use]
    pub fn of(map: &Map, bumps: Vec<f32>) -> Self {
        Self { streets: map.streets.clone(), ..Self::uneven(map.seed, bumps) }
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
            street.area(0.0).grown(far).overlaps(&asked)
        };
        Self {
            holes,
            streets: self.streets.iter().filter(near).copied().collect(),
            has_streets: self.has_streets || !self.streets.is_empty(),
            ..self.clone()
        }
    }

    /// The same ground with these holes in it.
    #[must_use]
    pub fn with_holes(self, holes: Vec<Hole>) -> Self {
        Self { holes, ..self }
    }

    /// Height of the ground.
    #[must_use]
    pub fn height(&self, x: f32, z: f32) -> f32 {
        self.rim(x, z) - self.holes.iter().map(|hole| hole.drop(x, z)).sum::<f32>()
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
        if self.holes.iter().any(|hole| hole.distance_squared(x, z) < 1.0) {
            return Surface::WetEarth;
        }
        let Some(seed) = self.seed else { return Surface::Dust };
        if self.asphalt(seed, self.quality(x, z), x, z) > 0.5 {
            Surface::Asphalt
        } else if noise(seed ^ 0x51, x / PATCH_LENGTH, z / PATCH_LENGTH) > 0.0 {
            Surface::Dust
        } else {
            Surface::RedEarth
        }
    }

    /// Angle at which something `length` long rests on the ground, in radians: positive when it
    /// climbs. It is centred at `x`, `z` and points along the unit vector `towards`.
    #[must_use]
    pub fn climb(&self, x: f32, z: f32, towards: (f32, f32), length: f32) -> f32 {
        let (ahead_x, ahead_z) = (towards.0 * length / 2.0, towards.1 * length / 2.0);
        let rise = self.height(x + ahead_x, z + ahead_z) - self.height(x - ahead_x, z - ahead_z);
        (rise / length).atan()
    }

    fn unbroken(&self, x: f32, z: f32) -> f32 {
        let Some(seed) = self.seed else { return 0.0 };
        let sides = self.sides(x, z);
        if sides == 0.0 {
            return 0.0;
        }
        let (level, rough) = LEVEL_AROUND_A_BUMP;
        let share = self.bumps.iter().map(|bump| smooth(level, rough, (z - bump).abs()));
        let share = share.fold(1.0, f32::min);
        let swell = SWELL_HEIGHT * noise(seed, x / SWELL_LENGTH, z / SWELL_LENGTH);
        let bumps = ROUGH_HEIGHT * noise(seed ^ 0x17, x / ROUGH_LENGTH, z / ROUGH_LENGTH);
        let quality = self.quality(x, z);
        let (ruts, asphalt) = (self.ruts(seed, quality, x, z), self.asphalt(seed, quality, x, z));
        let bumps = bumps * by_quality(ROUGHNESS, quality);
        sides * share * (swell + bumps - ruts + ASPHALT_HEIGHT * asphalt)
    }

    fn quality(&self, x: f32, z: f32) -> f32 {
        if self.streets.is_empty() { WORN } else { quality(&self.streets, x, z) }
    }

    /// How uneven the ground is: 1 on the streets, and 0 on the level yards behind the houses.
    fn sides(&self, x: f32, z: f32) -> f32 {
        if self.streets.is_empty() {
            return if self.has_streets { 0.0 } else { 1.0 };
        }
        let sides = self.streets.iter().map(|street| {
            let place = street.locate(x, z);
            let (from, to) = if street.main { MAIN_SIDES } else { SIDES };
            1.0 - smooth(from, to, place.across.abs().max(place.beyond))
        });
        sides.fold(0.0, f32::max)
    }

    /// The largest value of `rule` over the roads at `x`, `z`. The rule reads the place across a
    /// road and the place along it.
    fn on_the_roads(&self, x: f32, z: f32, rule: impl Fn(f32, f32) -> f32) -> f32 {
        let main = self.streets.iter().filter(|street| street.main);
        let nearest = main.map(|street| street.locate(x, z));
        let nearest = nearest.filter(|place| place.beyond == 0.0).map(|place| place.across.abs());
        let nearest = nearest.fold(f32::MAX, f32::min);
        let has_main = nearest < f32::MAX || (self.streets.is_empty() && !self.has_streets);
        let main = if has_main { rule(x, z) } else { 0.0 };
        let (from, to) = LEAVES_THE_MAIN_ROAD;
        let away = smooth(from, to, nearest.min(to));
        let others =
            self.streets.iter().filter(|street| !street.main && away > 0.0).map(|street| {
                let place = street.locate(x, z);
                if place.beyond >= HALF_WIDTH {
                    return 0.0;
                }
                let ends = 1.0 - smooth(0.0, HALF_WIDTH, place.beyond);
                // Another place in the noise, or two streets would have the same patches.
                away * ends
                    * rule(place.across, place.along + 977.0 + street.from.1 + street.from.0)
            });
        others.fold(main, f32::max)
    }

    /// Depth of the two ruts that cars left, side by side.
    fn ruts(&self, seed: u32, quality: f32, x: f32, z: f32) -> f32 {
        let depth = by_quality(RUTS, quality);
        depth * self.on_the_roads(x, z, |across, along| ruts(seed, across, along))
    }

    /// How much of the asphalt remains: 0 for none, 1 for its full height.
    fn asphalt(&self, seed: u32, quality: f32, x: f32, z: f32) -> f32 {
        let from = by_quality(ASPHALT, quality);
        self.on_the_roads(x, z, |across, along| asphalt(seed, from, across, along))
    }
}

/// The value for a road of this quality, from those of bare earth, of a worn street and of the
/// best road.
fn by_quality([bare, worn, best]: [f32; 3], quality: f32) -> f32 {
    if quality < WORN {
        mix(worn, bare, (WORN - quality) / WORN)
    } else {
        mix(worn, best, (quality - WORN) / (1.0 - WORN))
    }
}

/// Depth of the two ruts that cars left, side by side.
fn ruts(seed: u32, x: f32, z: f32) -> f32 {
    if x.abs() > RUT_OFFSET + RUT_WANDER + RUT_HALF_WIDTH {
        return 0.0;
    }
    let middle = RUT_WANDER * noise(seed ^ 0x2b, 0.5, z / RUT_WANDER_LENGTH);
    let from_rut = ((x - middle).abs() - RUT_OFFSET).abs();
    RUT_DEPTH * (1.0 - smooth(0.0, RUT_HALF_WIDTH, from_rut))
}

/// How much of the old asphalt remains: 0 for none, 1 for its full height.
fn asphalt(seed: u32, from: f32, x: f32, z: f32) -> f32 {
    if x.abs() > ASPHALT_HALF_WIDTH {
        return 0.0;
    }
    let patch = noise(seed ^ 0x3d, x / PATCH_LENGTH, z / PATCH_LENGTH);
    let side = 1.0 - smooth(ASPHALT_HALF_WIDTH - 1.0, ASPHALT_HALF_WIDTH, x.abs());
    side * smooth(from, from + ASPHALT_EDGE, patch)
}

/// Smooth noise between -1 and 1, with one random value on each whole number.
fn noise(seed: u32, x: f32, z: f32) -> f32 {
    let (left, back) = (x.floor(), z.floor());
    let (across, along) = (smooth(0.0, 1.0, x - left), smooth(0.0, 1.0, z - back));
    let corner = |dx: f32, dz: f32| random(seed, (left + dx) as i32, (back + dz) as i32);
    mix(
        mix(corner(0.0, 0.0), corner(1.0, 0.0), across),
        mix(corner(0.0, 1.0), corner(1.0, 1.0), across),
        along,
    )
}

/// A value between -1 and 1 that depends only on the seed and the place.
fn random(seed: u32, x: i32, z: i32) -> f32 {
    let mut bits = seed ^ x.cast_unsigned().wrapping_mul(0x9e37_79b1);
    bits = (bits ^ (bits >> 15)).wrapping_mul(0x85eb_ca77) ^ z.cast_unsigned();
    bits = (bits ^ (bits >> 13)).wrapping_mul(0xc2b2_ae3d);
    bits ^= bits >> 16;
    (bits >> 8) as f32 / (1 << 23) as f32 - 1.0
}

fn mix(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIP: Hole = Hole {
        x: 1.0,
        z: -40.0,
        half_width: 2.0,
        half_length: 3.0,
        depth: 0.12,
        holds_water: true,
    };
    const POTHOLE: Hole = Hole {
        x: -1.5,
        z: -70.0,
        half_width: 0.9,
        half_length: 0.8,
        depth: 0.06,
        holds_water: false,
    };
    const BUMP: f32 = -20.0;

    fn street(seed: u32) -> Relief {
        Relief::uneven(seed, vec![BUMP]).with_holes(vec![DIP, POTHOLE])
    }

    /// Places on and beside the road, 30 cm apart.
    fn places() -> impl Iterator<Item = (f32, f32)> {
        (-600..0i16)
            .flat_map(|z| (-30..=30i16).map(move |x| (f32::from(x) * 0.3, f32::from(z) * 0.3)))
    }

    fn ground(relief: &Relief) -> Vec<(f32, Surface)> {
        places().map(|(x, z)| (relief.height(x, z), relief.surface(x, z))).collect()
    }

    #[test]
    fn water_reaches_the_place_where_the_ground_has_its_level() {
        assert_eq!(DIP.reach(0.0), 1.0);
        assert_eq!(DIP.reach(DIP.depth), 0.0);
        assert_eq!(DIP.reach(2.0 * DIP.depth), 0.0);
        for below in [0.01, 0.04, 0.1] {
            let shore = DIP.x + DIP.half_width * DIP.reach(below);
            assert!((DIP.drop(shore, DIP.z) - below).abs() < 1e-5, "{below}");
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_ground() {
        assert_eq!(ground(&street(7)), ground(&street(7)));
    }

    #[test]
    fn another_seed_gives_another_ground() {
        let (one, other) = (ground(&street(7)), ground(&street(8)));
        let same = one.iter().zip(&other).filter(|(one, other)| one == other).count();
        assert!(same < one.len() / 10, "{same} places of {} are the same", one.len());
    }

    #[test]
    fn flat_ground_is_level_everywhere() {
        assert!(places().all(|(x, z)| Relief::flat().height(x, z) == 0.0));
    }

    #[test]
    fn the_ground_goes_up_and_down_by_centimetres() {
        let relief = Relief::uneven(7, Vec::new());
        let heights = places().map(|(x, z)| relief.height(x, z));
        let (low, high) = heights
            .fold((0.0f32, 0.0f32), |(low, high), height| (low.min(height), high.max(height)));
        assert!(low < -0.05 && high > 0.05, "from {low} to {high}");
        assert!(low > -0.4 && high < 0.4, "from {low} to {high}");
    }

    #[test]
    fn cars_left_a_rut_on_each_side_of_the_middle() {
        let relief = Relief::uneven(7, Vec::new());
        let mean = |x: f32| {
            let heights = (0..2_000i16).map(|z| relief.height(x, -f32::from(z)));
            heights.sum::<f32>() / 2_000.0
        };
        assert!(mean(-RUT_OFFSET) < mean(0.0) - 0.01);
        assert!(mean(RUT_OFFSET) < mean(0.0) - 0.01);
    }

    #[test]
    fn the_ground_has_no_step() {
        let relief = street(7);
        let step = |(x, z): (f32, f32)| (relief.height(x, z - 0.01) - relief.height(x, z)).abs();
        let highest = places().map(step).fold(0.0, f32::max);
        assert!(highest < 0.01 * 0.4, "{highest} m over 1 cm");
    }

    #[test]
    fn a_hole_is_as_deep_as_it_says() {
        for hole in [DIP, POTHOLE] {
            let relief = street(7);
            let depth = relief.rim(hole.x, hole.z) - relief.height(hole.x, hole.z);
            assert!((depth - hole.depth).abs() < 1e-5, "depth is {depth}");
        }
    }

    #[test]
    fn the_rim_of_a_dip_is_level() {
        let relief = street(7);
        let centre = relief.rim(DIP.x, DIP.z);
        for (x, z) in places().filter(|&(x, z)| DIP.distance_squared(x, z) < 1.0) {
            assert!((relief.rim(x, z) - centre).abs() < 1e-5, "the rim slopes at {x}, {z}");
        }
    }

    #[test]
    fn the_ground_is_level_around_a_speed_bump() {
        let relief = street(7);
        let near = places().filter(|(_, z)| (z - BUMP).abs() < LEVEL_AROUND_A_BUMP.0);
        assert!(near.into_iter().all(|(x, z)| relief.height(x, z) == 0.0));
    }

    #[test]
    fn wet_earth_is_in_the_holes_and_nowhere_else() {
        let relief = street(7);
        for (x, z) in places() {
            let in_a_hole = [DIP, POTHOLE].iter().any(|hole| hole.distance_squared(x, z) < 1.0);
            assert_eq!(relief.surface(x, z) == Surface::WetEarth, in_a_hole, "at {x}, {z}");
        }
    }

    #[test]
    fn dust_red_earth_and_asphalt_each_cover_part_of_the_road() {
        let relief = street(7);
        let road: Vec<_> = places().filter(|(x, _)| x.abs() < 4.0).collect();
        for (surface, least) in
            [(Surface::Dust, 0.2), (Surface::RedEarth, 0.2), (Surface::Asphalt, 0.03)]
        {
            let covered = road.iter().filter(|&&(x, z)| relief.surface(x, z) == surface).count();
            let share = covered as f32 / road.len() as f32;
            assert!((least..0.7).contains(&share), "{surface:?} covers {share}");
        }
    }

    #[test]
    fn leaving_a_hole_climbs_and_entering_it_descends() {
        let relief = Relief::flat().with_holes(vec![DIP]);
        let beside = DIP.z - 1.5;
        assert!(relief.climb(DIP.x, beside, (0.0, -1.0), 1.3) > 0.02);
        assert!(relief.climb(DIP.x, beside, (0.0, 1.0), 1.3) < -0.02);
    }

    fn map() -> Map {
        Map::first(21)
    }

    /// The street of the older rides did not change when the map came.
    #[test]
    fn the_worn_main_street_is_the_endless_worn_street() {
        let (map, street) = (Relief::of(&map(), vec![BUMP]), Relief::uneven(21, vec![BUMP]));
        for step in 0..5_000i16 {
            let (x, z) = (f32::from(step % 21) * 0.5 - 5.0, 280.0 - f32::from(step) * 0.11);
            assert_eq!(map.height(x, z), street.height(x, z), "at {x}, {z}");
            assert_eq!(map.surface(x, z), street.surface(x, z), "at {x}, {z}");
        }
    }

    #[test]
    fn a_part_of_the_ground_is_like_the_whole() {
        let whole = Relief::of(&map(), vec![BUMP]).with_holes(vec![DIP, POTHOLE]);
        for middle in [(0.0, -50.0), (0.0, -150.0), (120.0, 90.0), (60.0, 10.0), (0.0, -620.0)] {
            let area = Area::around(middle, (30.0, 10.0));
            let part = whole.within(&area);
            for step in 0..600i16 {
                let x = area.low.0 + f32::from(step % 25) * 2.5;
                let z = area.low.1 + f32::from(step / 25) * 0.8;
                assert_eq!(part.height(x, z), whole.height(x, z), "at {x}, {z}");
                assert_eq!(part.surface(x, z), whole.surface(x, z), "at {x}, {z}");
            }
        }
    }

    /// How far a wheel goes up and down along a road at `z`, for each metre.
    fn shakes(relief: &Relief, z: f32) -> f32 {
        let height = |step: i16| relief.height(20.0 + f32::from(step) * 0.5, z + 1.0);
        (0..160i16).map(|step| (height(step + 1) - height(step)).abs()).sum::<f32>() / 80.0
    }

    #[test]
    fn a_bad_street_shakes_more_than_a_good_one_and_has_no_asphalt() {
        let relief = Relief::of(&map(), Vec::new());
        let (good, bad) = (shakes(&relief, -150.0), shakes(&relief, 90.0));
        assert!(bad > 1.8 * good, "{bad} and {good} m for each metre");
        let asphalt = |z: f32| {
            let places = (40..160i16).filter(|x| (x - 120).abs() > 8);
            places.filter(|&x| relief.surface(f32::from(x), z) == Surface::Asphalt).count()
        };
        assert!(asphalt(-150.0) > 100, "{} m of asphalt on the good street", asphalt(-150.0));
        assert_eq!(asphalt(90.0), 0);
    }

    #[test]
    fn the_ground_of_the_map_has_no_step() {
        let relief = Relief::of(&map(), Vec::new());
        for step in 0..60_000u32 {
            let (x, z) = ((step % 379) as f32 - 189.3, (step / 379) as f32 * 2.51 - 199.0);
            for (dx, dz) in [(0.01, 0.0), (0.0, 0.01)] {
                let rise = (relief.height(x + dx, z + dz) - relief.height(x, z)).abs();
                assert!(rise < 0.01 * 0.5, "{rise} m over 1 cm at {x}, {z}");
            }
        }
    }

    #[test]
    fn yards_are_level() {
        let relief = Relief::of(&map(), Vec::new());
        for (x, z) in [(60.0, 10.0), (-60.0, -90.0), (160.0, -30.0), (31.0, 0.0), (60.0, 79.0)] {
            assert_eq!(relief.height(x, z), 0.0, "at {x}, {z}");
        }
    }
}
