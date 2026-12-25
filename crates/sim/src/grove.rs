//! What grows on the ground that nobody uses: groves behind the houses, woods beside the open
//! roads, and a belt of trees along the edge of a map. There are too many plants to keep a list,
//! so each part of the map finds its own. The same seed always gives the same ones.
//!
//! What people plant beside their street is in [`Map::objects`]. Lengths are in metres.

use fastrand::Rng;

use crate::{
    arena::Arena,
    clutter::clutter,
    map::{
        Area, Building, BuildingKind, HALF_WIDTH, Life, Lot, Map, ObjectKind, PlaceKind, Street,
        smooth,
    },
    power::{Network, high::Pylon},
    region::RegionKind,
    relief::noise,
    verge::{BEACH, LAWN},
    water::Waters,
};

/// Side of a square that has one tree or none, and of one that has one low plant or none.
const TREE_EVERY: f32 = 5.0;
const LOW_PLANT_EVERY: f32 = 3.2;
/// How far a plant stands from the edge of its square, at least, so that two trunks never touch.
const FROM_ITS_EDGE: f32 = 0.7;
/// From the middle of a street to the nearest leaf of a tree, at least: behind the poles.
const BESIDE_A_STREET: f32 = HALF_WIDTH + 2.5;
/// From the edge of the ground to a trunk, at least. A bank of earth takes the first metre.
const FROM_THE_BORDER: f32 = 2.2;
/// Trees close the view at the border. This belt is thick up to the first distance, and ends at the
/// second one.
const BELT: (f32, f32) = (13.0, 24.0);
/// Free ground around a trunk that stands there already.
const BESIDE_A_TRUNK: f32 = 2.2;
/// Trees stand on a bank down to this height, and high grass down to these heights.
const ROOTS: f32 = -0.45;
const GRASS_ON_A_BANK: (f32, f32) = (-0.74, -0.5);
/// Trees follow a river: up to the first distance from its bank, they stand this thick.
const ALONG_A_RIVER: (f32, f32) = (5.0, 0.7);
/// Free ground around the way of a shortcut, and around the middle of a market.
const BESIDE_A_WAY: f32 = 1.2;
const AROUND_A_MARKET: f32 = 22.0;
/// The same around the kiosk and the workshop.
const AROUND_A_COUNTER: f32 = 12.0;
/// The same around the wall of the stadium: a way leads through its hole.
const AROUND_THE_STADIUM: f32 = 8.0;
/// People keep the ground in front of their door free, up to this distance from it, and this wide.
const BEFORE_A_DOOR: (f32, f32) = (14.0, 5.0);
/// How far around a part of the map something matters to its plants.
const MATTERS: f32 = 45.0;
/// From a street to where it stops to matter how many people come by.
const STREET_REACHES: (f32, f32) = (12.0, 38.0);
/// How wild the ground far behind the houses is, from 0 to 1.
const BEHIND_THE_HOUSES: f32 = 0.72;
/// Size of the groves with the clearings between them, and of the gaps in them.
const PATCHES: [(f32, f32); 2] = [(34.0, 0.7), (11.0, 0.3)];
/// People plant what they eat up to this distance from a house.
const GARDEN: f32 = 14.0;

/// High grass starts at the first distance from the middle of a street, and is full from the second
/// one on.
const GRASS_BESIDE_A_STREET: (f32, f32) = (HALF_WIDTH + 3.2, HALF_WIDTH + 6.5);
/// The same from a wall, from ground that stays free, and from the edge of the ground.
const GRASS_BESIDE_A_WALL: (f32, f32) = (0.35, 1.0);
const GRASS_BESIDE_FREE_GROUND: (f32, f32) = (0.1, 1.2);
const GRASS_BESIDE_THE_BORDER: (f32, f32) = (1.1, 2.0);

/// How wild the ground beside a street is, from 0 to 1.
fn wildness(life: Life) -> f32 {
    match life {
        // Gardeners cut whatever grows by itself on a lawn.
        Life::Ministries => 0.1,
        Life::Trade | Life::Station => 0.3,
        Life::Axis | Life::Avenue | Life::NewHomes => 0.4,
        Life::Estate | Life::OldHomes => 0.45,
        Life::Homes => 0.55,
        Life::Quiet => 0.8,
        Life::Lowland | Life::OpenRoad => 0.9,
    }
}

/// How far its leaves reach from its middle, at its usual size.
fn spread(kind: ObjectKind) -> f32 {
    match kind {
        ObjectKind::LargeTree | ObjectKind::Palm => 3.9,
        ObjectKind::BananaPlant => 2.8,
        ObjectKind::SmallTree => 2.3,
        _ => 1.2,
    }
}

/// A plant of a grove.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plant {
    /// What it is: one of the kinds that people plant too.
    pub kind: ObjectKind,
    /// Its foot.
    pub at: (f32, f32),
    /// Its size, as a share of the usual one.
    pub size: f32,
    /// Which way it looks, as a share of a whole turn.
    pub turn: f32,
}

impl Plant {
    /// How far its leaves reach from its foot.
    #[must_use]
    pub fn spread(&self) -> f32 {
        spread(self.kind) * self.size
    }

    /// Half the width of its trunk, if it stops a bike.
    #[must_use]
    pub fn trunk(&self) -> Option<f32> {
        self.kind.trunk().map(|(half, ..)| half * self.size)
    }
}

/// The groves of a map.
#[derive(Debug, Clone, PartialEq)]
pub struct Groves {
    seed: u32,
    ground: Vec<Area>,
    /// The border of the ground, as straight lines.
    border: Vec<Area>,
    streets: Vec<Street>,
    /// Buildings, vehicles, lamps and whatever else a leaf must not touch.
    solid: Vec<Lot>,
    /// The ground under the cables.
    cables: Vec<Lot>,
    houses: Vec<Lot>,
    /// The plants that stand there already.
    planted: Vec<(f32, f32)>,
    /// Ground that stays free.
    free: Vec<Lot>,
    /// Nothing grows in them or on a beach.
    waters: Waters,
}

impl Groves {
    /// The groves of this map. A village that stands in a forest has none.
    #[must_use]
    pub fn of(map: &Map) -> Self {
        let is_plant = |kind: ObjectKind| spread_of_a_plant(kind).is_some();
        let (planted, things): (Vec<_>, Vec<_>) =
            map.objects().into_iter().partition(|it| is_plant(it.kind));
        let square = |at, half| Lot::from(Area::around(at, (half, half)));
        let buildings = map.buildings();
        let houses: Vec<Lot> = buildings.iter().map(|it| it.area).collect();
        let network = Network::of(map);
        let cables = network.cables.iter().filter_map(|cable| {
            let [from, to] = network.ends(cable);
            along((from[0], from[2]), (to[0], to[2]))
        });
        let vehicles = map.vehicles().into_iter().map(|it| it.area);
        let kept = clutter(map).into_iter().map(|it| it.area);
        let lamps = map.lamps().into_iter().map(|it| square(it.at, 0.2));
        let things = things.into_iter().map(|it| square(it.at, it.kind.room()));
        let pylons = network.high.pylons.iter().map(Pylon::area);
        let solid = houses.iter().copied().chain(pylons).chain(vehicles).chain(kept).chain(lamps);
        let markets = map.markets().map(|it| (it.at, AROUND_A_MARKET));
        let station = map.places.iter().filter(|it| it.kind == PlaceKind::BusStation);
        let counters = map.counters().map(|at| (at, AROUND_A_COUNTER));
        let open = markets.chain(station.map(|it| (it.at, AROUND_A_MARKET))).chain(counters);
        let ways = map.shortcuts.iter().flat_map(|it| [it.free(), it.yard()]);
        let doors = buildings.iter().filter(|it| it.kind != BuildingKind::YardWall).map(before);
        let stadium = Arena::of(&map.places);
        let stadium = stadium.map(|it| Lot::from(it.ground().grown(AROUND_THE_STADIUM)));
        let has_groves = map.region.kind() != RegionKind::Village;
        Self {
            seed: map.seed,
            ground: if has_groves { map.ground.clone() } else { Vec::new() },
            border: map.outline().into_iter().map(|(from, to)| line(from, to)).collect(),
            streets: map.streets.clone(),
            solid: solid.chain(things).collect(),
            cables: cables.collect(),
            houses,
            planted: planted.into_iter().map(|it| it.at).collect(),
            free: open
                .map(|(at, half)| square(at, half))
                .chain(ways.map(|it| it.grown(BESIDE_A_WAY)))
                .chain(doors)
                .chain(stadium)
                .collect(),
            waters: map.waters.clone(),
        }
    }

    /// The same groves inside `area`, faster to ask: they forget what is too far to matter there.
    #[must_use]
    pub fn within(&self, area: &Area) -> Self {
        let near = area.grown(MATTERS);
        let some = |lots: &[Lot]| lots.iter().filter(|it| it.overlaps(near)).copied().collect();
        let areas = |all: &[Area]| all.iter().filter(|it| it.overlaps(&near)).copied().collect();
        Self {
            seed: self.seed,
            ground: areas(&self.ground),
            border: areas(&self.border),
            streets: self
                .streets
                .iter()
                .filter(|it| it.area(0.0).overlaps(near))
                .copied()
                .collect(),
            solid: some(&self.solid),
            cables: some(&self.cables),
            houses: some(&self.houses),
            planted: self.planted.iter().filter(|it| near.contains(it.0, it.1)).copied().collect(),
            free: some(&self.free),
            waters: self.waters.within(&near),
        }
    }

    /// Every tree whose foot is in this part of the map.
    #[must_use]
    pub fn trees(&self, area: &Area) -> Vec<Plant> {
        self.grown(area, TREE_EVERY, |part, place, rng| part.tree(place, rng))
    }

    /// Every bush and every banana plant below and between the trees of this part of the map.
    #[must_use]
    pub fn low_plants(&self, area: &Area) -> Vec<Plant> {
        self.grown(area, LOW_PLANT_EVERY, |part, place, rng| part.low_plant(place, rng))
    }

    /// How high the grass is here, as a share of the highest one: nothing on ground that people use,
    /// and more the further away it is. Nobody cuts it, so it fills every gap between two houses.
    #[must_use]
    pub fn high_grass(&self, x: f32, z: f32) -> f32 {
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

    /// Asks each square of a net over this part of the map for its plant.
    fn grown(
        &self,
        area: &Area,
        every: f32,
        plant: impl Fn(&Self, (f32, f32), &mut Rng) -> Option<Plant>,
    ) -> Vec<Plant> {
        let part = self.within(area);
        if part.ground.is_empty() {
            return Vec::new();
        }
        let squares =
            |low: f32, high: f32| (low / every).floor() as i32..(high / every).ceil() as i32;
        let mut plants = Vec::new();
        for row in squares(area.low.1, area.high.1) {
            for column in squares(area.low.0, area.high.0) {
                let number =
                    u64::from(column.cast_unsigned()) << 32 | u64::from(row.cast_unsigned());
                let seed = number ^ u64::from(self.seed) << 13 ^ u64::from(every.to_bits());
                let mut rng = Rng::with_seed(seed);
                // The first numbers of two seeds that are close to each other are alike.
                rng.u64(..);
                let mut inside = |step: i32| {
                    step as f32 * every + FROM_ITS_EDGE + (every - 2.0 * FROM_ITS_EDGE) * rng.f32()
                };
                let (x, z) = (inside(column), inside(row));
                let is_here = (area.low.0..area.high.0).contains(&x)
                    && (area.low.1..area.high.1).contains(&z);
                if is_here {
                    plants.extend(plant(&part, (x, z), &mut rng));
                }
            }
        }
        plants
    }

    fn tree(&self, at: (f32, f32), rng: &mut Rng) -> Option<Plant> {
        let (chance, kind, size, turn) = (rng.f32(), rng.f32(), rng.f32(), rng.f32());
        if chance > self.thickness(at.0, at.1) {
            return None;
        }
        let garden = self.houses.iter().any(|it| it.distance(at.0, at.1) < GARDEN);
        let shares = if garden { [0.4, 0.62, 0.85] } else { [0.6, 0.8, 0.94] };
        let kind = match kind {
            _ if kind < shares[0] => ObjectKind::LargeTree,
            _ if kind < shares[1] => ObjectKind::SmallTree,
            _ if kind < shares[2] => ObjectKind::Palm,
            _ => ObjectKind::BananaPlant,
        };
        // Between two houses, only a small one has room.
        [(kind, 0.95 + 0.45 * size), (ObjectKind::SmallTree, 0.8 + 0.4 * size)]
            .map(|(kind, size)| Plant { kind, at, size, turn })
            .into_iter()
            .find(|it| self.has_room(it))
    }

    fn low_plant(&self, at: (f32, f32), rng: &mut Rng) -> Option<Plant> {
        let (chance, kind, size, turn) = (rng.f32(), rng.f32(), rng.f32(), rng.f32());
        if chance > 0.75 * self.thickness(at.0, at.1) {
            return None;
        }
        let kind = if kind < 0.12 { ObjectKind::BananaPlant } else { ObjectKind::Bush };
        let plant = Plant { kind, at, size: 0.7 + 0.8 * size * size, turn };
        self.has_room(&plant).then_some(plant)
    }

    /// How thick the trees stand here, from 0 to 1, where they have room.
    fn thickness(&self, x: f32, z: f32) -> f32 {
        let mut wild = BEHIND_THE_HOUSES;
        for street in &self.streets {
            let place = street.locate(x, z);
            let away = place.across.abs().max(place.beyond);
            let near = 1.0 - smooth(STREET_REACHES.0, STREET_REACHES.1, away);
            wild += (wildness(street.life) - wild) * near;
        }
        let patches = PATCHES.iter().zip([0x35, 0x5b]).map(|((length, share), layer)| {
            share * noise(self.seed ^ layer, x / length, z / length)
        });
        let grove = (wild * 1.35 - 0.3 + 1.1 * patches.sum::<f32>()).clamp(0.0, 0.92);
        let border = self.border.iter().map(|it| it.distance(x, z)).fold(f32::MAX, f32::min);
        let belt = 0.95 * (1.0 - smooth(BELT.0, BELT.1, border));
        let (near, along) = ALONG_A_RIVER;
        let river = if self.waters.is_beside_a_river(x, z, near) { along } else { 0.0 };
        grove.max(belt).max(river)
    }

    fn has_room(&self, plant: &Plant) -> bool {
        let ((x, z), spread) = (plant.at, plant.spread());
        self.ground.iter().any(|it| it.contains(x, z))
            && self.border.iter().all(|it| it.distance(x, z) > FROM_THE_BORDER)
            && self.streets.iter().all(|street| {
                let place = street.locate(x, z);
                let away = place.across.abs().max(place.beyond);
                away > (BESIDE_A_STREET + spread).max(street.setback() + 1.0)
            })
            && self.solid.iter().chain(&self.cables).all(|it| it.distance(x, z) > spread)
            && self.free.iter().all(|it| it.distance(x, z) > 0.4)
            && self.planted.iter().all(|at| (at.0 - x).hypot(at.1 - z) > BESIDE_A_TRUNK)
            && self.waters.bed(x, z) > ROOTS
            && self.waters.out_at_sea(x, z) < -BEACH.0
    }
}

/// How far a plant reaches, or `None` for what does not grow.
fn spread_of_a_plant(kind: ObjectKind) -> Option<f32> {
    use ObjectKind::{BananaPlant, Bush, LargeTree, Palm, SmallTree};
    matches!(kind, LargeTree | SmallTree | Palm | BananaPlant | Bush).then(|| spread(kind))
}

/// The ground in front of a building.
fn before(building: &Building) -> Lot {
    let ((x, z), (ahead_x, ahead_z)) = (building.area.middle(), building.towards);
    let (width, depth) = building.area.size();
    // Its front can look along the lot or across it.
    let along = building.area.ahead();
    let is_along = (along.0 * ahead_x + along.1 * ahead_z).abs() > 0.5;
    let (length, wide) = BEFORE_A_DOOR;
    let from = if is_along { width } else { depth } / 2.0 + length / 2.0;
    let middle = (x + ahead_x * from, z + ahead_z * from);
    Lot::around(middle, (length / 2.0, wide / 2.0), building.towards)
}

/// A straight line along `x` or `z`, as an area without a width.
fn line(from: (f32, f32), to: (f32, f32)) -> Area {
    Area { low: (from.0.min(to.0), from.1.min(to.1)), high: (from.0.max(to.0), from.1.max(to.1)) }
}

/// The ground under a cable between these two places.
fn along(from: (f32, f32), to: (f32, f32)) -> Option<Lot> {
    let (dx, dz) = (to.0 - from.0, to.1 - from.1);
    let length = dx.hypot(dz);
    let middle = (f32::midpoint(from.0, to.0), f32::midpoint(from.1, to.1));
    (length > 0.1).then(|| Lot::around(middle, (length / 2.0, 0.05), (dx / length, dz / length)))
}

#[cfg(test)]
mod tests;
