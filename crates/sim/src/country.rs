//! The country around the maps: where each map lies, and the mountains that a rider sees from there.
//!
//! Nobody rides on these mountains. They stand far outside of every map, so they are only a shape for
//! the horizon. Lengths are in kilometres, `x` goes to the east and `z` to the south as on a map,
//! and heights are in metres above the towns.

use crate::region::Region;

mod laid;
mod rivers;
mod seam;

pub use laid::Laid;
pub use rivers::{Reach, great_river};
pub use seam::Seam;

/// A mountain of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mountain {
    /// Its middle.
    pub middle: (f32, f32),
    /// From the middle to its foot.
    pub radius: f32,
    /// Its summit, in metres.
    pub height: f32,
    /// The share of the radius that is about level at the top: the rim of an old crater. A peak has 0.
    pub crater: f32,
}

/// The mountains around Nkongsamba, then those of Mbouda, then the one of Buea. No town sees those of another.
/// Each stands on the side of the road that suits the game, and is as
/// high above the town as the real one, or up to a third more.
pub const MOUNTAINS: [Mountain; 9] = [
    // Nlonako: the wooded back behind the town, straight ahead on the main street.
    Mountain { middle: (1.5, -7.0), radius: 5.2, height: 1_150.0, crater: 0.06 },
    // One of its shoulders.
    Mountain { middle: (-3.1, -8.6), radius: 3.6, height: 640.0, crater: 0.0 },
    // Manengouba: a wide old volcano, on the way to the high grassland.
    Mountain { middle: (13.5, 5.5), radius: 9.0, height: 1_600.0, crater: 0.24 },
    // Koupé, beside the road from the coast.
    Mountain { middle: (-13.0, -6.0), radius: 5.5, height: 1_250.0, crater: 0.0 },
    // The Bamboutos: the broad back of an old volcano, in front of who comes up from the valley.
    Mountain { middle: (48.0, -30.0), radius: 10.0, height: 1_340.0, crater: 0.2 },
    // Its long shoulder, behind the market.
    Mountain { middle: (52.0, -51.0), radius: 7.0, height: 760.0, crater: 0.05 },
    // Mount Cameroon, the highest of all: grass and lava over the forest. The game brings its summit
    // some kilometres nearer to the town.
    Mountain { middle: (-59.4, 20.5), radius: 8.0, height: 3_200.0, crater: 0.05 },
    // Its long back goes on to both sides.
    Mountain { middle: (-65.0, 22.8), radius: 5.8, height: 1_700.0, crater: 0.1 },
    Mountain { middle: (-53.6, 19.0), radius: 6.6, height: 1_500.0, crater: 0.1 },
];

impl Region {
    /// Where the middle of this map lies in the country, in kilometres from the middle of Nkongsamba.
    /// `None` when no mountain shows from there.
    #[must_use]
    pub fn lies_at(self) -> Option<(f32, f32)> {
        match self {
            Self::FirstRoad => Some((-4.0, 2.5)),
            Self::MountainTown => Some((0.0, 0.0)),
            Self::SecondRoad => Some((5.5, -1.5)),
            Self::MarketTown => Some((58.0, -40.0)),
            Self::SlopeTown => Some((-60.0, 30.0)),
            // The mountain stands behind the lake, straight ahead on the main street.
            Self::LakeTown => Some((44.0, -46.5)),
            // Low land near the coast, and high trees.
            Self::LargeTown | Self::ForestVillage => None,
        }
    }

    /// How high the country lies this far from the middle of the map, in metres above its foot, before any
    /// mountain or hill: `x` and `z` in kilometres. It is level around every town but the one on the slope.
    #[must_use]
    pub fn lies_on(self, _x: f32, z: f32) -> f32 {
        /// The middle of that town.
        const TOWN: f32 = 32.0;
        /// How much it rises towards the mountain, and falls towards the low land, for each kilometre.
        const RISES: (f32, f32) = (65.0, 45.0);
        /// The low land.
        const LOWEST: f32 = -420.0;
        match self {
            Self::SlopeTown if z < 0.0 => TOWN - RISES.0 * z,
            Self::SlopeTown => (TOWN - RISES.1 * z).max(LOWEST),
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_mountain_stands_on_a_map() {
        // The corner of the largest map is this far from its middle.
        const CORNER: f32 = 1.42;
        for region in Region::ALL {
            let Some((x, z)) = region.lies_at() else { continue };
            for Mountain { middle, radius, .. } in MOUNTAINS {
                let away = (middle.0 - x).hypot(middle.1 - z);
                assert!(away > radius + CORNER, "{region:?} lies on the mountain at {middle:?}");
            }
        }
    }

    #[test]
    fn the_country_goes_on_where_the_slope_of_the_town_ends() {
        let relief = crate::relief::Relief::of(&crate::map::Map::of(Region::SlopeTown, 21));
        for z in [-1.0f32, 0.0] {
            let (town, country) =
                (relief.lifted(0.0, z * 1_000.0), Region::SlopeTown.lies_on(0.0, z));
            assert!((town - country).abs() < 6.0, "{town} m and {country} m at {z} km");
        }
    }

    #[test]
    fn the_main_street_of_nkongsamba_leads_towards_its_mountain() {
        let (x, z) = MOUNTAINS[0].middle;
        assert!(z < 0.0 && x.abs() < -z / 4.0);
    }
}
