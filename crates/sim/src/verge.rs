//! What grows beside the roads: grass on ground that nobody rides on, sweeps or builds on.
//!
//! Lengths are in metres. The same seed always gives the same grass.

use crate::{
    map::{Area, Life, Lot, Map, Street, smooth},
    region::RegionKind,
    relief::noise,
    water::Waters,
};

/// Wheels and feet keep the ground bare up to the first distance from the middle of a road. From
/// the second one on, grass grows as it likes.
const RIDDEN: (f32, f32) = (5.6, 8.5);
/// The same beside a path through the forest.
const RIDDEN_PATH: (f32, f32) = (0.3, 1.3);
/// People sweep the ground around a building, up to these distances from its walls.
const SWEPT: (f32, f32) = (0.6, 2.4);
/// The same around the kiosk and the workshop, from their middle.
const VISITED: (f32, f32) = (6.0, 9.0);
/// How far from its middle a street changes what grows.
const STREET_REACHES: (f32, f32) = (9.0, 26.0);
/// Grass is thick up to this far from the bank of a river, in metres, and grows on the bank down to the
/// second height, as thick as elsewhere from the third one on.
const BESIDE_A_RIVER: (f32, f32, f32) = (5.0, -0.45, -0.15);
/// How often grass grows there.
const RIVERSIDE: f32 = 0.7;
/// The beach is bare up to the first distance from the sea, in metres. From the second one on, grass
/// grows as it likes.
const BEACH: (f32, f32) = (13.0, 21.0);
/// Size of the patches of grass, and of the smaller ones in them.
const PATCHES: [(f32, f32); 2] = [(9.0, 0.7), (3.1, 0.3)];
/// How often grass grows behind the houses, from 0 to 1.
const YARDS: f32 = 0.6;
/// The same in a forest: plants cover all of its ground.
const FOREST: f32 = 1.0;
/// From bare ground to the thickest grass, on the scale of the patches.
const THICKENS_OVER: f32 = 0.45;

/// How often grass grows beside a street, from 0 to 1.
fn wildness(life: Life) -> f32 {
    match life {
        Life::Trade | Life::Station => 0.15,
        Life::Axis | Life::Avenue | Life::OldHomes => 0.3,
        Life::Homes | Life::Estate => 0.55,
        Life::NewHomes => 0.65,
        Life::Quiet => 0.75,
        Life::Lowland => 0.8,
        Life::OpenRoad => 0.8,
        Life::Hamlet => 0.5,
        Life::Forest => 1.0,
    }
}

/// Where grass grows on a map.
#[derive(Debug, Clone, PartialEq)]
pub struct Verge {
    seed: u32,
    /// How often grass grows where no street is near.
    wild: f32,
    streets: Vec<Street>,
    built: Vec<Lot>,
    visited: Vec<(f32, f32)>,
    waters: Waters,
}

impl Verge {
    /// The grass of a whole map.
    #[must_use]
    pub fn of(map: &Map) -> Self {
        Self {
            seed: map.seed,
            wild: if map.region.kind() == RegionKind::Village { FOREST } else { YARDS },
            streets: map.streets.clone(),
            built: map.buildings().into_iter().map(|it| it.area).collect(),
            visited: map.counters().collect(),
            waters: map.waters.clone(),
        }
    }

    /// The same grass inside `area`, faster to ask: it forgets what is too far to matter there.
    #[must_use]
    pub fn within(&self, area: &Area) -> Self {
        let streets = self.streets.iter().copied();
        let built = self.built.iter().copied();
        Self {
            seed: self.seed,
            wild: self.wild,
            streets: streets
                .filter(|street| {
                    street.area(STREET_REACHES.1).grown(STREET_REACHES.1).overlaps(area)
                })
                .collect(),
            built: built.filter(|it| it.grown(SWEPT.1).overlaps(area)).collect(),
            visited: self.visited.clone(),
            waters: self.waters.within(&area.grown(BEACH.1)),
        }
    }

    /// The share of the grass that sand, water and a bridge leave, from 0 to 1.
    fn beside_water(&self, x: f32, z: f32) -> f32 {
        let (_, none, all) = BESIDE_A_RIVER;
        if self.waters.bridges.iter().any(|bridge| bridge.area().distance(x, z) < 0.5) {
            return 0.0;
        }
        let inland = -self.waters.out_at_sea(x, z);
        smooth(none, all, self.waters.bed(x, z)).min(smooth(BEACH.0, BEACH.1, inland))
    }

    /// How thick the grass is, from 0 for bare ground to 1.
    #[must_use]
    pub fn grass(&self, x: f32, z: f32) -> f32 {
        let (mut wild, mut free): (f32, f32) = (self.wild, 1.0);
        for street in &self.streets {
            let place = street.locate(x, z);
            let away = place.across.abs().max(place.beyond);
            let near = 1.0 - smooth(STREET_REACHES.0, STREET_REACHES.1, away);
            wild += (wildness(street.life) - wild) * near;
            let (bare, grown) = if street.life == Life::Forest { RIDDEN_PATH } else { RIDDEN };
            free = free.min(smooth(bare, grown, away));
        }
        for (from_x, from_z) in &self.visited {
            free = free.min(smooth(VISITED.0, VISITED.1, (x - from_x).hypot(z - from_z)));
        }
        for area in &self.built {
            free = free.min(smooth(SWEPT.0, SWEPT.1, area.distance(x, z)));
        }
        if free > 0.0 && self.waters.is_near(x, z, BEACH.1) {
            free = free.min(self.beside_water(x, z));
            if self.waters.is_near(x, z, BESIDE_A_RIVER.0) {
                wild = wild.max(RIVERSIDE);
            }
        }
        if free == 0.0 {
            return 0.0;
        }
        let patches = PATCHES.iter().zip([0x71, 0x9d]).map(|((length, share), layer)| {
            share * noise(self.seed ^ layer, x / length, z / length)
        });
        // The noise rarely comes close to 1, so this makes a third of the ground of a street of
        // houses green.
        let thick = patches.sum::<f32>() + wild * 1.2 - 0.6;
        free * smooth(0.0, THICKENS_OVER, thick)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::HALF_WIDTH;

    /// How much of the ground beside a street is green, from 6 to 20 metres from its middle.
    fn green(life: Life) -> f32 {
        let map = Map::first(21);
        let verge = Verge::of(&map);
        let (mut all, mut sum) = (0.0, 0.0);
        for street in map.streets.iter().filter(|street| street.life == life) {
            for step in 0..(street.length() / 3.0) as u16 {
                for aside in 0..14u8 {
                    let (x, z) = street.point(f32::from(step) * 3.0, 6.0 + f32::from(aside));
                    all += 1.0;
                    sum += verge.grass(x, z);
                }
            }
        }
        sum / all
    }

    #[test]
    fn grass_grows_where_few_people_come() {
        let [trade, homes, open] = [Life::Trade, Life::Homes, Life::OpenRoad].map(green);
        println!("trade {trade}, homes {homes}, open road {open}");
        assert!(trade < homes && homes < open, "{trade}, {homes}, {open}");
        assert!((0.3..0.9).contains(&open), "{open}");
    }

    #[test]
    fn no_grass_grows_on_a_road_or_under_a_building() {
        let map = Map::first(21);
        let (verge, buildings) = (Verge::of(&map), map.buildings());
        for (x, z) in (0..40_000u32)
            .map(|at| ((at % 200) as f32 * 1.9 - 189.0, (at / 200) as f32 * 2.0 - 199.0))
        {
            let on_a_road = map.streets.iter().any(|street| {
                let place = street.locate(x, z);
                place.across.abs().max(place.beyond) < HALF_WIDTH + 1.0
            });
            let is_built = buildings.iter().any(|it| it.area.contains(x, z));
            if on_a_road || is_built {
                assert_eq!(verge.grass(x, z), 0.0, "at {x}, {z}");
            }
        }
    }

    #[test]
    fn a_part_of_the_grass_is_like_the_whole() {
        let whole = Verge::of(&Map::first(21));
        for middle in [(0.0, -50.0), (60.0, 10.0), (0.0, -700.0), (-130.0, 60.0)] {
            let area = Area::around(middle, (12.0, 12.0));
            let part = whole.within(&area);
            for step in 0..400u16 {
                let x = area.low.0 + f32::from(step % 20) * 1.2;
                let z = area.low.1 + f32::from(step / 20) * 1.2;
                assert_eq!(part.grass(x, z), whole.grass(x, z), "at {x}, {z}");
            }
        }
    }
}
