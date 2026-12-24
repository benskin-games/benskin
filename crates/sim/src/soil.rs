//! The kinds of earth that a town can stand on, and where each one lies.
//!
//! Lengths are in metres. Each quarter of a map names its soil, so one town can have several.

use crate::map::Area;

/// A kind of earth. `docs/reference/soils.md` says where each one is found, and who described it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Soil {
    /// Red earth with many small rusty stones: the hills of Yaoundé, and most roads without asphalt.
    Laterite,
    /// Deep red clay with few stones: fresh cuts of the hills, and the plateau around Mbouda.
    RedClay,
    /// Grey-brown clay with rusty spots: the wet bottoms of the valleys between the hills.
    ValleyClay,
    /// Yellow-brown sand with some clay: Douala and the coast.
    CoastSand,
    /// Black to dark brown, crumbly, with blocks of lava: Nkongsamba, and the young slopes of Buea.
    Volcanic,
    /// Pale, loose sand: the banks of the rivers of Maroua.
    PaleSand,
    /// Grey clay that splits when it dries: the plains around Maroua.
    CrackedClay,
}

impl Soil {
    /// All of them.
    pub const ALL: [Self; 7] = [
        Self::Laterite,
        Self::RedClay,
        Self::ValleyClay,
        Self::CoastSand,
        Self::Volcanic,
        Self::PaleSand,
        Self::CrackedClay,
    ];
}

/// How many kinds of earth one map can have.
pub const MOST_SOILS: usize = 4;
/// How far from the edge of its ground a soil still mixes with the next one.
const MIXES_OVER: f32 = 18.0;

/// Where each soil of a map lies.
#[derive(Debug, Clone, PartialEq)]
pub struct Soils {
    parts: Vec<(Area, Soil)>,
}

impl Soils {
    /// These grounds, each with its soil. Together they have at most [`MOST_SOILS`] kinds: a part
    /// with one kind more is left out.
    #[must_use]
    pub fn new(parts: impl IntoIterator<Item = (Area, Soil)>) -> Self {
        let mut kinds = Vec::new();
        let is_known = |part: &(Area, Soil)| {
            if !kinds.contains(&part.1) && kinds.len() < MOST_SOILS {
                kinds.push(part.1);
            }
            kinds.contains(&part.1)
        };
        Self { parts: parts.into_iter().filter(is_known).collect() }
    }

    /// The kinds of earth of this map, each once.
    #[must_use]
    pub fn kinds(&self) -> Vec<Soil> {
        let mut kinds = Vec::new();
        for (_, soil) in &self.parts {
            if !kinds.contains(soil) {
                kinds.push(*soil);
            }
        }
        kinds
    }

    /// How much of each kind lies at a place, in the order of [`Self::kinds`]. The sum is 1.
    #[must_use]
    pub fn shares(&self, x: f32, z: f32) -> [f32; MOST_SOILS] {
        let mut shares = [0.0; MOST_SOILS];
        let far = |part: &(Area, Soil)| part.0.distance(x, z);
        // Outside every part, the nearest one goes on.
        let nearest = self.parts.iter().map(far).fold(f32::MAX, f32::min);
        let kinds = self.kinds();
        for part in &self.parts {
            let share = 1.0 - (far(part) - nearest) / MIXES_OVER;
            if let Some(at) = kinds.iter().position(|soil| *soil == part.1) {
                shares[at] = share.max(shares[at]);
            }
        }
        let sum: f32 = shares.iter().sum();
        if sum > 0.0 { shares.map(|share| share / sum) } else { shares }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WEST: Area = Area { low: (-100.0, -50.0), high: (0.0, 50.0) };
    const EAST: Area = Area { low: (0.0, -50.0), high: (100.0, 50.0) };

    fn town() -> Soils {
        Soils::new([(WEST, Soil::CoastSand), (EAST, Soil::Volcanic)])
    }

    #[test]
    fn each_part_of_a_town_has_its_soil() {
        let town = town();
        assert_eq!(town.kinds(), [Soil::CoastSand, Soil::Volcanic]);
        assert_eq!(town.shares(-50.0, 0.0), [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(town.shares(50.0, 0.0), [0.0, 1.0, 0.0, 0.0]);
        // It goes on outside the town.
        assert_eq!(town.shares(400.0, 0.0), [0.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn two_soils_mix_little_by_little() {
        let town = town();
        let sand = |x: f32| town.shares(x, 0.0)[0];
        assert_eq!(sand(0.0), 0.5);
        for step in -40..40i8 {
            let x = f32::from(step);
            let change = sand(x) - sand(x + 1.0);
            assert!((0.0..0.06).contains(&change), "{change} at {x}");
        }
    }

    #[test]
    fn a_map_keeps_four_kinds() {
        let soils = Soils::new(Soil::ALL.map(|soil| (WEST, soil)));
        assert_eq!(soils.kinds(), Soil::ALL[..MOST_SOILS]);
    }
}
