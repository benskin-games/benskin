//! The high grass on the ground that nobody uses.

use super::Groves;
use crate::{
    map::{Area, HALF_WIDTH, Lot, smooth},
    relief::noise,
    verge::{BEACH, LAWN},
};

/// High grass starts at the first distance from the middle of a street, and is full from the second
/// one on.
const GRASS_BESIDE_A_STREET: (f32, f32) = (HALF_WIDTH + 3.2, HALF_WIDTH + 6.5);
/// The same from a wall, from ground that stays free, and from the edge of the ground.
const GRASS_BESIDE_A_WALL: (f32, f32) = (0.35, 1.0);
const GRASS_BESIDE_FREE_GROUND: (f32, f32) = (0.1, 1.2);
const GRASS_BESIDE_THE_BORDER: (f32, f32) = (1.1, 2.0);
/// On a bank, there is none at the first height, and all of it from the second one up.
const GRASS_ON_A_BANK: (f32, f32) = (-0.74, -0.5);

impl Groves {
    /// The same groves inside `area`, but good only to ask for the high grass: faster than
    /// [`Groves::within`], because less matters to grass.
    #[must_use]
    pub fn grass_within(&self, area: &Area) -> Self {
        let beside = area.grown(GRASS_BESIDE_THE_BORDER.1);
        let some = |lots: &[Lot]| lots.iter().filter(|it| it.overlaps(beside)).copied().collect();
        let areas = |all: &[Area]| all.iter().filter(|it| it.overlaps(&beside)).copied().collect();
        let streets = self.streets.iter().filter(|it| it.area(LAWN.1).grown(LAWN.1).overlaps(area));
        Self {
            seed: self.seed,
            ground: areas(&self.ground),
            border: areas(&self.border),
            streets: streets.copied().collect(),
            solid: some(&self.solid),
            cables: Vec::new(),
            houses: Vec::new(),
            planted: Vec::new(),
            free: some(&self.free),
            waters: self.waters.within(&area.grown(BEACH.1)),
            behind: self.behind.within(area, Self::grass_within),
        }
    }

    /// How high the grass is here, as a share of the highest one: nothing on ground that people use,
    /// and more the further away it is. Nobody cuts it, so it fills every gap between two houses.
    #[must_use]
    pub fn high_grass(&self, x: f32, z: f32) -> f32 {
        self.behind.mixed((x, z), || self.own_high_grass(x, z), |it, x, z| it.high_grass(x, z))
    }

    fn own_high_grass(&self, x: f32, z: f32) -> f32 {
        if !self.ground.iter().any(|it| it.contains(x, z)) {
            return 0.0;
        }
        let beside = |(from, to): (f32, f32), away: f32| smooth(from, to, away);
        let mut high: f32 = 1.0;
        for street in &self.streets {
            let place = street.locate(x, z);
            let edge = if street.life.is_tended() { LAWN } else { GRASS_BESIDE_A_STREET };
            high = high.min(beside(edge, place.across.abs().max(place.beyond)));
        }
        if high == 0.0 || self.waters.is_worked_on(x, z) {
            return 0.0;
        }
        for (lots, edge) in
            [(&self.solid, GRASS_BESIDE_A_WALL), (&self.free, GRASS_BESIDE_FREE_GROUND)]
        {
            for lot in lots {
                high = high.min(beside(edge, lot.distance(x, z)));
            }
        }
        for border in &self.border {
            high = high.min(beside(GRASS_BESIDE_THE_BORDER, border.distance(x, z)));
        }
        // The question about the water is slow.
        if high > 0.0 && self.waters.is_near(x, z, BEACH.1) {
            high = high.min(beside(BEACH, -self.waters.out_at_sea(x, z)));
            high = high.min(beside(GRASS_ON_A_BANK, self.waters.bed(x, z)));
        }
        if high == 0.0 {
            return 0.0;
        }
        // Lower and higher places, and few bare ones.
        let patches = noise(self.seed ^ 0x2f, x / 7.0, z / 7.0);
        high * (0.8 + 0.6 * patches).clamp(0.0, 1.0)
    }
}
