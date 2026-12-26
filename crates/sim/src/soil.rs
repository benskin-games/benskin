//! The kinds of earth that a town can stand on, and where each one lies.
//!
//! Lengths are in metres. Each quarter of a map names its soil, so one town can have several.

use std::sync::Arc;

use crate::{
    layout,
    map::Join,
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
/// How far before and behind a gate the soils of two maps mix, in metres.
const MEET_OVER: f32 = 40.0;

/// Where each soil of a map lies.
#[derive(Debug, Clone, PartialEq)]
pub struct Soils {
    parts: Vec<(Area, Soil)>,
    /// The soils of the maps behind the gates.
    behind: Vec<(Join, Self)>,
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
        Self { parts: parts.into_iter().filter(is_known).collect(), behind: Vec::new() }
    }

    /// The same with what lies behind the gates, on the ground that shows there.
    pub(crate) fn and_behind(self, next: &[(Join, Arc<Map>)]) -> Self {
        let behind = next.iter().map(|(join, there)| {
            let mut soils = there.soils();
            let mut seen = [0.0_f32; MOST_SOILS];
            let places = there.ground.iter().flat_map(Area::squares).map(|it| it.middle());
            for (x, z) in places.filter(|it| join.shows(*it)) {
                for (seen, share) in seen.iter_mut().zip(soils.shares(x, z)) {
                    *seen = seen.max(share);
                }
            }
            let kinds = soils.kinds().into_iter().zip(seen).filter(|it| it.1 > 0.0);
            let kinds: Vec<Soil> = kinds.map(|it| it.0).collect();
            // A map has few kinds of earth, so it leaves out those that are too far away.
            soils.parts.retain(|it| kinds.contains(&it.1));
            (*join, soils)
        });
        Self { behind: behind.collect(), ..self }
    }

    /// The kinds of earth of this map, each once, and then those behind its gates.
    #[must_use]
    pub fn kinds(&self) -> Vec<Soil> {
        let mut kinds = Vec::new();
        let behind = self.behind.iter().flat_map(|(_, soils)| &soils.parts);
        for (_, soil) in self.parts.iter().chain(behind) {
            if !kinds.contains(soil) && kinds.len() < MOST_SOILS {
                kinds.push(*soil);
            }
        }
        kinds
    }

    /// How much of each kind lies at a place, in the order of [`Self::kinds`]. The sum is 1.
    #[must_use]
    pub fn shares(&self, x: f32, z: f32) -> [f32; MOST_SOILS] {
        let kinds = self.kinds();
        let mut shares = self.own_shares(&kinds, x, z);
        let there = self.behind.iter().find_map(|(join, soils)| {
            let (there, share) = join.mixes((x, z), MEET_OVER)?;
            Some((soils.own_shares(&kinds, there.0, there.1), share))
        });
        if let Some((there, share)) = there {
            for (own, there) in shares.iter_mut().zip(there) {
                *own += (there - *own) * share;
            }
        }
        shares
    }

    /// The same without what is behind the gates, in the order of these kinds.
    fn own_shares(&self, kinds: &[Soil], x: f32, z: f32) -> [f32; MOST_SOILS] {
        let mut shares = [0.0; MOST_SOILS];
        let far = |part: &(Area, Soil)| part.0.distance(x, z);
        // Outside every part, the nearest one goes on.
        let nearest = self.parts.iter().map(far).fold(f32::MAX, f32::min);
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
        if let Some(soils) = self.soils_with_those_behind() {
            return soils.clone();
        }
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
