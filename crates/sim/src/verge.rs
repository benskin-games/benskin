//! What grows beside the roads: grass on ground that nobody rides on, sweeps or builds on.
//!
//! Lengths are in metres. The same seed always gives the same grass.

use crate::{
    arena::Arena,
    map::{Area, Behind, BuildingKind, Life, Lot, Map, Street, smooth},
    region::RegionKind,
    relief::noise,
    scrapyards,
    water::Waters,
};

/// Wheels and feet keep the ground bare up to the first distance from the middle of a road. From
/// the second one on, grass grows as it likes.
const RIDDEN: (f32, f32) = (5.6, 8.5);
/// The same beside a path through the forest.
const RIDDEN_PATH: (f32, f32) = (0.3, 1.3);
/// People sweep the ground around a building, up to these distances from its walls.
const SWEPT: (f32, f32) = (0.6, 2.4);
/// Nobody sweeps along the wall of a yard: grass stands against it.
const ALONG_A_WALL: (f32, f32) = (0.0, 0.5);
/// The same around the kiosk and the workshop, from their middle.
const VISITED: (f32, f32) = (6.0, 9.0);
/// How far from its middle a street changes what grows.
const STREET_REACHES: (f32, f32) = (8.0, 15.0);
/// Grass is thick up to this far from the bank of a river, in metres, and grows on the bank almost
/// down to the water: to the second height, as thick as elsewhere from the third one on.
const BESIDE_A_RIVER: (f32, f32, f32) = (5.0, -0.74, -0.42);
/// How often grass grows there.
const RIVERSIDE: f32 = 0.95;
/// The beach is bare up to the first distance from the sea, in metres. From the second one on, grass
/// grows as it likes.
pub(crate) const BEACH: (f32, f32) = (13.0, 21.0);
/// Gardeners keep the lawns beside a street of ministries: from the edge of its road, and up to
/// these distances from its middle.
pub(crate) const LAWN: (f32, f32) = (23.0, 26.0);
const LAWN_STARTS: (f32, f32) = (4.9, 5.5);
/// A lawn comes this close to a wall.
const LAWN_ENDS: (f32, f32) = (0.3, 0.9);
/// Size of the patches of grass, and of the smaller ones in them.
const PATCHES: [(f32, f32); 2] = [(9.0, 0.7), (3.1, 0.3)];
/// How often grass grows behind the houses, from 0 to 1.
const YARDS: f32 = 0.9;
/// The same in a forest: plants cover all of its ground.
const FOREST: f32 = 1.0;
/// From bare ground to the thickest grass, on the scale of the patches.
const THICKENS_OVER: f32 = 0.45;

/// How often grass grows beside a street, from 0 to 1.
fn wildness(life: Life) -> f32 {
    match life {
        Life::Trade | Life::Station | Life::Crafts | Life::Port => 0.15,
        Life::Axis | Life::Avenue | Life::OldHomes | Life::Quarry | Life::Works => 0.3,
        // Many feet, and nets on the ground beside the sea.
        Life::Students | Life::Fishers => 0.4,
        Life::Hamlet => 0.5,
        Life::Estate | Life::Ministries => 0.55,
        Life::Homes | Life::NewHomes => 0.8,
        Life::Quiet | Life::Lowland | Life::Stilts | Life::OpenRoad => 0.85,
        Life::Forest => 1.0,
        Life::Campus => 0.7,
    }
}

/// Up to where the ground around a building is bare, and from where on grass grows as it likes.
fn swept(kind: BuildingKind) -> (f32, f32) {
    if kind == BuildingKind::YardWall { ALONG_A_WALL } else { SWEPT }
}

/// Where grass grows on a map.
#[derive(Debug, Clone, PartialEq)]
pub struct Verge {
    seed: u32,
    /// How often grass grows where no street is near.
    wild: f32,
    streets: Vec<Street>,
    /// The ground of each building, and up to where people sweep around it.
    built: Vec<(Lot, (f32, f32))>,
    visited: Vec<(f32, f32)>,
    waters: Waters,
    arena: Option<Arena>,
    /// The grass of the maps behind the gates.
    behind: Behind<Verge>,
}

impl Verge {
    /// The grass of a whole map.
    #[must_use]
    pub fn of(map: &Map) -> Self {
        let behind = Behind::of(map, Self::of);
        let map = map.alone();
        Self {
            seed: map.seed,
            wild: if map.region.kind() == RegionKind::Village { FOREST } else { YARDS },
            streets: map.streets.clone(),
            // Wheels and scrap keep the whole ground of a scrapyard bare.
            built: map
                .buildings()
                .into_iter()
                .map(|it| (it.area, swept(it.kind)))
                .chain(scrapyards::yards(&map.places).iter().map(|it| (it.ground(), SWEPT)))
                .collect(),
            visited: map.counters().collect(),
            waters: map.waters.clone(),
            arena: Arena::of(&map.places),
            behind,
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
                    let reach = STREET_REACHES.1.max(LAWN.1);
                    street.area(reach).grown(reach).overlaps(area)
                })
                .collect(),
            built: built.filter(|(it, _)| it.grown(SWEPT.1).overlaps(area)).collect(),
            visited: self.visited.clone(),
            waters: self.waters.within(&area.grown(BEACH.1)),
            arena: self.arena,
            behind: self.behind.within(area, Self::within),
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

    /// Whether gardeners look after the ground here, from 0 to 1. The road between two lawns counts
    /// too: nobody leaves dust on it. So does the ground of a building, up to its walls.
    #[must_use]
    pub fn tended(&self, x: f32, z: f32) -> f32 {
        self.behind.mixed((x, z), || self.own_tended(x, z), |it, x, z| it.tended(x, z))
    }

    fn own_tended(&self, x: f32, z: f32) -> f32 {
        let (mut tended, mut free): (f32, f32) = (0.0, 1.0);
        for street in &self.streets {
            let place = street.locate(x, z);
            let away = place.across.abs().max(place.beyond);
            if street.life.is_tended() {
                tended = tended.max(1.0 - smooth(LAWN.0, LAWN.1, away));
            } else {
                free = free.min(smooth(RIDDEN.0, RIDDEN.1, away));
            }
        }
        tended * free
    }

    /// Whether someone keeps the grass short here, so that no high blades stand in it.
    #[must_use]
    pub fn is_mown(&self, x: f32, z: f32) -> bool {
        match self.behind.at(x, z) {
            Some((it, (x, z))) => it.is_mown(x, z),
            None => self.own_is_mown(x, z),
        }
    }

    fn own_is_mown(&self, x: f32, z: f32) -> bool {
        self.arena.is_some_and(|it| it.grass(x, z).is_some())
    }

    /// How thick the grass is, from 0 for bare ground to 1.
    #[must_use]
    pub fn grass(&self, x: f32, z: f32) -> f32 {
        self.behind.mixed((x, z), || self.own_grass(x, z), |it, x, z| it.grass(x, z))
    }

    fn own_grass(&self, x: f32, z: f32) -> f32 {
        if let Some(mown) = self.arena.and_then(|it| it.grass(x, z)) {
            return mown;
        }
        let roads = self.streets.iter().map(|street| {
            let place = street.locate(x, z);
            smooth(LAWN_STARTS.0, LAWN_STARTS.1, place.across.abs().max(place.beyond))
        });
        let tended = self.own_tended(x, z);
        let walls = self.built.iter().filter(|_| tended > 0.0);
        let walls = walls.map(|it| smooth(LAWN_ENDS.0, LAWN_ENDS.1, it.0.distance(x, z)));
        let mut lawn = roads.chain(walls).fold(tended, f32::min);
        if lawn > 0.0 && self.waters.is_near(x, z, BEACH.1) {
            lawn = lawn.min(self.beside_water(x, z));
        }
        lawn.max(self.wild(x, z))
    }

    /// The grass that nobody planted.
    fn wild(&self, x: f32, z: f32) -> f32 {
        if self.waters.is_worked_on(x, z) {
            return 0.0;
        }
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
        // A road or a counter keeps it bare, whatever stands beside it.
        if free == 0.0 {
            return 0.0;
        }
        for (area, swept) in &self.built {
            free = free.min(smooth(swept.0, swept.1, area.distance(x, z)));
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

    /// How much of the free ground beside a street is green, from 6 to 20 metres from its middle.
    fn green(life: Life) -> f32 {
        let map = Map::first(21);
        let verge = Verge::of(&map);
        let (mut all, mut sum) = (0.0, 0.0);
        for street in map.streets.iter().filter(|street| street.life == life) {
            for step in 0..(street.length() / 3.0) as u16 {
                for aside in 0..14u8 {
                    let (x, z) = street.point(f32::from(step) * 3.0, 6.0 + f32::from(aside));
                    if verge.built.iter().any(|(it, _)| it.contains(x, z)) {
                        continue;
                    }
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
    fn both_sides_of_a_street_of_ministries_have_a_lawn() {
        let map = Map::first(21);
        let (verge, buildings) = (Verge::of(&map), map.buildings());
        let (mut all, mut green) = (0, 0);
        for street in map.streets.iter().filter(|street| street.life == Life::Ministries) {
            for step in 0..(street.length() / 2.0) as u16 {
                for aside in [-12.0, -9.0, -6.0, 6.0, 9.0, 12.0] {
                    let (x, z) = street.point(f32::from(step) * 2.0, aside);
                    let is_on_a_road = map.streets.iter().any(|other| {
                        let place = other.locate(x, z);
                        place.across.abs().max(place.beyond) < RIDDEN.1 && !other.life.is_tended()
                            || place.across.abs().max(place.beyond) < LAWN_STARTS.1
                    });
                    if is_on_a_road || buildings.iter().any(|it| it.area.distance(x, z) < 1.0) {
                        continue;
                    }
                    all += 1;
                    green += u32::from(verge.grass(x, z) > 0.9);
                }
            }
        }
        assert!(all > 500 && green == all, "{green} of {all}");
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
