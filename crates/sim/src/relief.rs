//! The shape of the ground, free of any engine: its height and what covers it.
//!
//! Everything comes from a seed, with additions and products only, so the same seed gives the
//! same street on every machine. Lengths are in metres.

/// Distance from the middle of the street to each of the two ruts.
#[cfg(test)]
const RUT_OFFSET: f32 = 1.0;
/// Around a speed bump, the ground is level up to the first distance, and rough again after the
/// second.
#[cfg(test)]
const LEVEL_AROUND_A_BUMP: (f32, f32) = (1.5, 8.0);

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
    #[cfg(test)]
    /// Squared distance to the centre: 0 there, 1 on the rim.
    fn distance_squared(&self, x: f32, z: f32) -> f32 {
        let across = (x - self.x) / self.half_width;
        let along = (z - self.z) / self.half_length;
        across * across + along * along
    }
}

/// The ground of one street.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Relief {
    seed: Option<u32>,
    holes: Vec<Hole>,
    bumps: Vec<f32>,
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
        Self { seed: Some(seed), bumps, holes: Vec::new() }
    }

    /// The same ground with these holes in it.
    #[must_use]
    pub fn with_holes(self, holes: Vec<Hole>) -> Self {
        Self { holes, ..self }
    }

    /// Height of the ground.
    #[must_use]
    pub fn height(&self, _x: f32, _z: f32) -> f32 {
        0.0
    }

    /// Height the ground would have without its holes: at the centre of a hole, that of its rim.
    #[must_use]
    pub fn rim(&self, _x: f32, _z: f32) -> f32 {
        0.0
    }

    /// What covers the ground.
    #[must_use]
    pub fn surface(&self, _x: f32, _z: f32) -> Surface {
        Surface::Dust
    }

    /// Angle at which something `length` long rests on the ground, in radians: positive when it
    /// climbs. It is centred at `x`, `z` and points along the unit vector `towards`.
    #[must_use]
    pub fn climb(&self, _x: f32, _z: f32, _towards: (f32, f32), _length: f32) -> f32 {
        0.0
    }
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
}
