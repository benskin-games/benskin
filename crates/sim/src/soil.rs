//! The kinds of earth that a town can stand on, and where each one lies.
//!
//! Lengths are in metres. Each quarter of a map names its soil, so one town can have several.

use crate::{
    layout,
    map::{Area, Map},
};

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
    /// Black to dark brown, crumbly, with blocks of lava: Nkongsamba, and the old slopes of Buea.
    Volcanic,
    /// Black, fine and full of small cinders: the young slopes of Buea.
    BlackEarth,
    /// Pale, loose sand: the banks of the rivers of Maroua.
    PaleSand,
    /// Grey clay that splits when it dries: the plains around Maroua.
    CrackedClay,
}

impl Soil {
    /// All of them.
    pub const ALL: [Self; 8] = [
        Self::Laterite,
        Self::RedClay,
        Self::ValleyClay,
        Self::CoastSand,
        Self::Volcanic,
        Self::BlackEarth,
        Self::PaleSand,
        Self::CrackedClay,
    ];

    /// The share of the rain that it drinks, from 0 to 1. The rest stands on it or runs off.
    ///
    /// Someone measured the clay and the gravelly earth near Maroua under artificial rain. The
    /// others are guesses from how sandy or dense they are: `docs/reference/soils.md`.
    #[must_use]
    pub fn drinks(self) -> f32 {
        match self {
            Self::Laterite => 0.52,
            Self::RedClay => 0.3,
            // The ground water of the valley leaves no room.
            Self::ValleyClay => 0.1,
            Self::CoastSand => 0.85,
            Self::Volcanic | Self::BlackEarth => 0.8,
            Self::PaleSand => 0.95,
            Self::CrackedClay => 0.36,
        }
    }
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

    /// The share of the rain that the ground drinks at a place: see [`Soil::drinks`].
    #[must_use]
    pub fn drinks(&self, x: f32, z: f32) -> f32 {
        self.mix(x, z, Soil::drinks)
    }

    /// Something that each soil has, mixed like the soils at a place.
    #[must_use]
    pub fn mix(&self, x: f32, z: f32, of: impl Fn(Soil) -> f32) -> f32 {
        let each = self.kinds().into_iter().zip(self.shares(x, z));
        each.map(|(soil, share)| of(soil) * share).sum()
    }
}

impl Map {
    /// Where each kind of earth lies. Outside the neighbourhoods, the nearest one goes on.
    #[must_use]
    pub fn soils(&self) -> Soils {
        let has_a_beach = !self.waters.shore().is_empty();
        let beach = layout::BEACH;
        // The sand of the beach covers the soil of a neighbourhood beside the sea.
        let dry = |area: Area| {
            let ends = if has_a_beach && area.overlaps(&beach) { beach.low.1 } else { area.high.1 };
            Area { high: (area.high.0, ends.max(area.low.1)), ..area }
        };
        let zones = self.zones.iter().map(|zone| (dry(zone.area), zone.soil));
        Soils::new(zones.chain(has_a_beach.then_some((beach, Soil::PaleSand))))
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
        let half = (Soil::CoastSand.drinks() + Soil::Volcanic.drinks()) / 2.0;
        assert!((town.drinks(0.0, 0.0) - half).abs() < 1e-6);
        for step in -40..40i8 {
            let x = f32::from(step);
            let change = sand(x) - sand(x + 1.0);
            assert!((0.0..0.06).contains(&change), "{change} at {x}");
        }
    }

    #[test]
    fn sand_drinks_the_rain_and_clay_keeps_it_on_top() {
        let drinks = |soils: &[Soil]| soils.iter().map(|soil| soil.drinks()).collect::<Vec<_>>();
        let clays = drinks(&[Soil::RedClay, Soil::ValleyClay, Soil::CrackedClay]);
        let open = drinks(&[Soil::CoastSand, Soil::PaleSand, Soil::Volcanic]);
        let gravel = Soil::Laterite.drinks();
        assert!(clays.iter().all(|&clay| (0.0..gravel).contains(&clay)), "{clays:?}");
        assert!(open.iter().all(|&sand| sand > gravel && sand <= 1.0), "{open:?}");
    }

    #[test]
    fn a_map_keeps_four_kinds() {
        let soils = Soils::new(Soil::ALL.map(|soil| (WEST, soil)));
        assert_eq!(soils.kinds(), Soil::ALL[..MOST_SOILS]);
    }
}
