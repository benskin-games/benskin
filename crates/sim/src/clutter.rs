//! What people keep, sell or throw away beside their houses: the sand of a builder, the beds of a
//! carpenter, pots of flowers, a heap of rubbish. The [pitches](crate::market) of the traders are
//! among them.

use crate::{
    breakage::{WoodDamage, wood_damage},
    crossing::taken,
    map::{Building, BuildingKind, Lot, Map, ObjectKind, PASSAGE},
    market::{self, Pitch},
    spots::ROOM,
    wash,
};

/// Things that stand together beside a wall.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Clutter {
    /// Sand, with the wheelbarrow of a builder.
    Sand,
    /// Blocks, poles and iron bars for a wall.
    Blocks,
    /// A mixer with cement and gravel.
    Concrete,
    /// A scaffold against the wall.
    Scaffold,
    /// What is left of an old wall.
    Rubble,
    /// A bed, doors and the bench of a carpenter.
    Carpentry,
    /// A sofa and stools for sale.
    Sofas,
    /// A gate that a welder made.
    Gate,
    /// The machine of a tailor.
    Sewing,
    /// Metal pots and plastic basins for sale.
    Pots,
    /// A heap of rubbish.
    Rubbish,
    /// The full container of the town.
    Container,
    /// A fridge and a television that nobody repairs any more.
    Machines,
    /// Where someone burnt rubbish.
    Ashes,
    /// A bin that is too full to close.
    Bin,
    /// Flowers in old tyres.
    Flowers,
    /// Red flowers over a piece of an old wall.
    Bougainvillea,
    /// A fence of thorny plants.
    Fence,
    /// A drum of water, basins and jerrycans: someone washes bikes here.
    Wash,
    /// What a trader sells on the road of a market.
    Market(Pitch),
}

/// From the wall to the things, and how much ground stays free around them, in metres.
const FROM_THE_WALL: f32 = 0.3;
const FREE: f32 = 0.15;
/// Things, and the way past them, are nearer to their building than this, in metres.
const AROUND: f32 = 10.0;
/// How far behind the front of the building the things may start, in metres. The first free place is
/// taken.
const BACK: [f32; 3] = [0.0, 1.5, 3.0];

/// Nobody throws anything away beside a building this close to a clean street, in metres from its
/// middle to that of the building.
const TENDED: f32 = 24.0;

impl Clutter {
    /// All of them.
    pub const ALL: [Self; 34] = [
        Self::Sand,
        Self::Blocks,
        Self::Concrete,
        Self::Scaffold,
        Self::Rubble,
        Self::Carpentry,
        Self::Sofas,
        Self::Gate,
        Self::Sewing,
        Self::Pots,
        Self::Rubbish,
        Self::Container,
        Self::Machines,
        Self::Ashes,
        Self::Bin,
        Self::Flowers,
        Self::Bougainvillea,
        Self::Fence,
        Self::Wash,
        Self::Market(Pitch::Vegetables),
        Self::Market(Pitch::Fruit),
        Self::Market(Pitch::Roots),
        Self::Market(Pitch::Fish),
        Self::Market(Pitch::Pots),
        Self::Market(Pitch::Food),
        Self::Market(Pitch::Sacks),
        Self::Market(Pitch::Plantains),
        Self::Market(Pitch::Tomatoes),
        Self::Market(Pitch::Leaves),
        Self::Market(Pitch::Smoked),
        Self::Market(Pitch::Medicine),
        Self::Market(Pitch::Orchard),
        Self::Market(Pitch::Cane),
        Self::Market(Pitch::Harvest),
    ];

    /// Their width along the front of the building, their depth and their height, in metres.
    #[must_use]
    pub fn size(self) -> (f32, f32, f32) {
        match self {
            Self::Sand => (2.6, 4.2, 1.6),
            Self::Blocks => (2.4, 4.8, 0.8),
            Self::Concrete => (2.2, 4.1, 1.5),
            Self::Scaffold => (1.9, 3.0, 3.75),
            Self::Rubble => (1.4, 1.3, 0.9),
            Self::Carpentry => (2.2, 4.4, 2.0),
            Self::Sofas => (2.1, 1.9, 1.1),
            Self::Gate => (2.3, 1.2, 2.2),
            Self::Sewing => (0.95, 0.45, 1.1),
            Self::Pots => (1.9, 0.8, 0.9),
            Self::Rubbish => (2.2, 4.0, 0.9),
            Self::Container => (2.7, 3.3, 1.4),
            Self::Machines => (1.8, 2.1, 0.65),
            Self::Ashes => (1.7, 1.7, 0.3),
            Self::Bin => (0.6, 1.0, 1.65),
            Self::Flowers => (0.7, 1.6, 0.5),
            Self::Bougainvillea => (2.2, 1.1, 1.8),
            Self::Fence => (0.3, 4.9, 1.3),
            Self::Wash => (1.8, 2.2, 0.9),
            Self::Market(pitch) => pitch.size(),
        }
    }

    /// Whether they stop a bike. It rolls through ashes.
    #[must_use]
    pub fn is_solid(self) -> bool {
        self != Self::Ashes
    }

    /// Whether its parts are light enough to fly apart when a bike hits them.
    #[must_use]
    pub fn gives_way(self) -> bool {
        matches!(self, Self::Market(_))
    }

    /// Whether its parts fly apart in a hit. `closing` is as in [`wood_damage`].
    #[must_use]
    pub fn falls_apart(self, closing: f32) -> bool {
        self.gives_way() && wood_damage(closing) != WoodDamage::Holds
    }
}

/// Half the depth and half the length of a line with clothes, with a step around it, in metres.
pub(crate) const WASHING_LINE: (f32, f32) = (0.4, 2.4);

/// Half the ground under a bush, in metres.
const BUSH: (f32, f32) = (0.5, 0.5);

/// Clutter, and where it stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kept {
    /// What they are.
    pub kind: Clutter,
    /// The ground they take.
    pub area: Lot,
    /// Which way they look: to the street of their building.
    pub towards: (f32, f32),
}

/// What stands beside the buildings of this map. It leaves every road, police check and passage
/// free. The same map always gives the same places.
#[must_use]
pub fn clutter(map: &Map) -> Vec<Kept> {
    map.clutter(place)
}

/// Finds a place for each of [`clutter`].
fn place(map: &Map) -> Vec<Kept> {
    let (mut taken, buildings) = (taken(map), map.buildings());
    // A bike rides through clothes that dry and through a bush, but nothing stands in them.
    let objects = map.objects();
    let soft = objects.iter().filter_map(|it| {
        let half = match it.kind {
            ObjectKind::WashingLine => WASHING_LINE,
            ObjectKind::Bush => BUSH,
            _ => return None,
        };
        Some(Lot::around(it.at, half, it.towards))
    });
    let soft: Vec<Lot> = soft.collect();
    taken.extend(&soft);
    let mut kept = Vec::new();
    let streets: Vec<Lot> = map.streets.iter().map(|it| it.area(ROOM)).collect();
    let washes = wash::beside(map, &buildings).into_iter().map(|it| (it, Clutter::Wash));
    for (building, kind) in wanted(map, &buildings).into_iter().chain(washes) {
        let back = if kind == Clutter::Wash { wash::BACK } else { BACK };
        let places = [1.0, -1.0].into_iter().flat_map(|side| back.map(|back| (side, back)));
        let places = places.map(|(side, back)| beside(building, kind, side, back));
        let places = places.filter(|it| kind != Clutter::Wash || wash::is_apart(&kept, &it.area));
        let places: Vec<Kept> = places.collect();
        if places.is_empty() {
            continue;
        }
        // What is too far from this building to matter would only take time.
        let ground = building.area.grown(AROUND);
        let is_near = |it: &Lot| it.overlaps(ground);
        let near_streets: Vec<Lot> = streets.iter().copied().filter(is_near).collect();
        let near_taken: Vec<Lot> = taken.iter().copied().filter(is_near).collect();
        let near_buildings: Vec<Lot> = buildings.iter().map(|it| it.area).filter(is_near).collect();
        let is_free = |it: &Kept| {
            let ground = it.area.grown(FREE);
            ground.corners().iter().all(|&(x, z)| map.has_ground(x, z))
                && !near_streets.iter().any(|street| street.overlaps(ground))
                && map.waters.leaves(&ground)
                && !near_taken.iter().any(|other| other.overlaps(ground))
                && !near_buildings.iter().any(|other| other.overlaps(past(building, &it.area)))
        };
        let place = places.into_iter().find(is_free);
        if let Some(it) = place {
            taken.push(it.area);
            kept.push(it);
        }
    }
    kept.extend(market::pitches(map, &buildings, &objects, (&kept, &soft)));
    kept
}

/// Who keeps what: those who do take turns.
fn wanted<'a>(map: &Map, buildings: &'a [Building]) -> Vec<(&'a Building, Clutter)> {
    use Clutter::{
        Ashes, Bin, Blocks, Bougainvillea, Carpentry, Concrete, Container, Fence, Flowers, Gate,
        Machines, Pots, Rubbish, Rubble, Sand, Scaffold, Sewing, Sofas,
    };
    // A kind of building, one in how many of them, and what they keep.
    let who: [(BuildingKind, usize, &[Clutter]); 15] = [
        (BuildingKind::Unfinished, 1, &[Sand, Blocks, Concrete, Scaffold, Rubble]),
        // In the order of the painted signs of `signs`: the tailor is the second one.
        (BuildingKind::Rooms, 1, &[Flowers, Sewing, Carpentry]),
        (BuildingKind::Shop, 2, &[Pots, Carpentry, Gate, Sofas]),
        (BuildingKind::TradingHouse, 1, &[Pots, Sofas]),
        (BuildingKind::House, 2, &[Flowers, Rubbish, Fence, Ashes, Machines]),
        (BuildingKind::Villa, 2, &[Bougainvillea]),
        (BuildingKind::StiltHouse, 3, &[Fence]),
        (BuildingKind::EarthHouse, 2, &[Ashes, Fence]),
        (BuildingKind::Kitchen, 3, &[Ashes]),
        (BuildingKind::TwoStorey, 3, &[Container, Flowers]),
        (BuildingKind::Scrapyard, 1, &[Machines]),
        (BuildingKind::Bar, 3, &[Bin]),
        (BuildingKind::Bank, 1, &[Bin]),
        (BuildingKind::GlassOffice, 1, &[Bin]),
        // One that stands alone. Those of the quarter are clean.
        (BuildingKind::MinistryOffice, 1, &[Rubbish, Ashes, Machines]),
    ];
    let is_clean = |it: &&Building| {
        let (x, z) = it.area.middle();
        map.streets.iter().any(|street| {
            let place = street.locate(x, z);
            street.life.is_tended() && place.across.abs().max(place.beyond) < TENDED
        })
    };
    let of = |(kind, one_in, things): (BuildingKind, usize, &'static [Clutter])| {
        let here = buildings
            .iter()
            .filter(move |it| it.kind == kind)
            .filter(|it| !is_clean(it))
            .step_by(one_in);
        here.zip(things.iter().copied().cycle())
    };
    who.into_iter().flat_map(of).collect()
}

/// These things beside a wall of this building, on one side and this far behind its front.
fn beside(building: &Building, kind: Clutter, side: f32, back: f32) -> Kept {
    let ((x, z), towards) = (building.area.middle(), building.towards);
    let ((width, depth, _), (wide, deep, _)) = (building.kind.size(), kind.size());
    let along = side * (width / 2.0 + FROM_THE_WALL + wide / 2.0);
    let ahead = depth / 2.0 - back - deep / 2.0;
    let middle =
        (x + towards.0 * ahead + towards.1 * along, z + towards.1 * ahead - towards.0 * along);
    Kept { kind, area: Lot::around(middle, (deep / 2.0, wide / 2.0), towards), towards }
}

/// The way that must stay free on the far side of the things, so that nobody closes a passage.
fn past(building: &Building, area: &Lot) -> Lot {
    let ((x, z), (at_x, at_z)) = (building.area.middle(), area.middle());
    let (ahead_x, ahead_z) = building.towards;
    let along = (at_x - x) * ahead_z - (at_z - z) * ahead_x;
    let (deep, wide) = area.size();
    let far = along.signum() * (wide + PASSAGE) / 2.0;
    let middle = (at_x + ahead_z * far, at_z - ahead_x * far);
    Lot::around(middle, (deep / 2.0, PASSAGE / 2.0), building.towards)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::HALF_WIDTH;

    #[test]
    fn every_kind_stands_somewhere_and_the_roads_stay_free() {
        let map = Map::first(21);
        let kept = clutter(&map);
        for kind in Clutter::ALL {
            assert!(kept.iter().any(|it| it.kind == kind), "no {kind:?}");
        }
        // `market.rs` tests the pitches, which stand on the road like the goods of the map.
        for it in kept.iter().filter(|it| !it.kind.gives_way()) {
            let is_off = |street: &crate::map::Street| !street.area(HALF_WIDTH).overlaps(it.area);
            assert!(map.streets.iter().all(is_off), "{it:?}");
        }
    }

    #[test]
    fn nothing_stands_in_a_bush() {
        let map = Map::first(21);
        let kept = clutter(&map);
        for bush in map.objects().iter().filter(|it| it.kind == ObjectKind::Bush) {
            let is_free = |it: &Kept| it.area.distance(bush.at.0, bush.at.1) > 0.4;
            assert!(kept.iter().all(is_free), "{bush:?}");
        }
    }

    #[test]
    fn the_quarter_of_the_ministries_is_clean_and_a_ministry_alone_is_not() {
        use crate::map::{Life, Street};
        let map = Map::first(21);
        let kept = clutter(&map);
        for street in map.streets.iter().filter(|street| street.life == Life::Ministries) {
            let near =
                |it: &&Kept| street.area(15.0).contains(it.area.middle().0, it.area.middle().1);
            assert_eq!(kept.iter().find(near), None, "beside {street:?}");
        }
        // The same offices, but no gardener works in their street.
        let mut map = map;
        let offices = map.streets.iter().filter(|it| it.life == Life::Ministries);
        let offices: Vec<_> = offices.copied().collect();
        for street in map.streets.iter_mut().filter(|it| it.life == Life::Ministries) {
            street.life = Life::Homes;
        }
        let kept = clutter(&map);
        let has_things = |street: &&Street| {
            kept.iter().any(|it| street.area(15.0).contains(it.area.middle().0, it.area.middle().1))
        };
        assert!(offices.iter().any(|it| has_things(&it)), "nothing beside a ministry alone");
    }

    #[test]
    fn a_bike_still_gets_past_them() {
        let map = Map::first(21);
        let buildings = map.buildings();
        for it in clutter(&map).into_iter().filter(|it| !it.kind.gives_way()) {
            // One side touches the wall of its building. The other one has the width of a passage.
            let (deep, wide) = it.area.size();
            let half = (deep / 2.0, wide / 2.0 + PASSAGE - 0.1);
            let near = Lot::around(it.area.middle(), half, it.towards);
            let near = buildings.iter().filter(|other| other.area.overlaps(near));
            let sides = near.map(|other| {
                let ((x, z), (at_x, at_z)) = (other.area.middle(), it.area.middle());
                ((at_x - x) * it.towards.1 - (at_z - z) * it.towards.0) > 0.0
            });
            let sides: Vec<_> = sides.collect();
            assert!(sides.windows(2).all(|two| two[0] == two[1]), "{it:?}");
        }
    }
}
