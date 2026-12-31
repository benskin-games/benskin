//! What fills a street of traders between the goods that the map already puts on the road: one pitch
//! beside the other, on both sides, with a way through every few metres. More pitches stand between
//! the houses, where nobody built.
//!
//! Those on the road are in line with the goods of the map, so its middle stays as wide as it was.
//! People walk behind them, along the fronts of the shops. Lengths are in metres. The same map always gives the same pitches.

use fastrand::Rng;

#[cfg(test)]
use crate::map::beside::GOODS;
use crate::{
    clutter::{Clutter, Kept},
    map::{
        Building, BuildingKind, Life, Lot, Map, Object, PASSAGE, Street,
        beside::{BEHIND_GOODS, goods_beside},
    },
    scrapyards::{self, Yard},
    spots::ROOM,
};

/// What a trader sells from the ground, from a table or from a pan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pitch {
    /// Tomatoes, peppers, onions and leaves.
    Vegetables,
    /// Pineapples, mangoes, oranges and watermelons.
    Fruit,
    /// Plantains, yams, cassava and potatoes.
    Roots,
    /// Fish on two tables.
    Fish,
    /// Metal pots and plastic basins.
    Pots,
    /// Beignets, soup and what people drink with them.
    Food,
    /// Two sacks and a heap of peanuts, between two larger pitches.
    Sacks,
    /// Bunches of plantains and a basket, between two larger pitches.
    Plantains,
    /// A crate and a basket of tomatoes, between two larger pitches.
    Tomatoes,
    /// Ndolé, okra, garden eggs and sticks of cassava.
    Leaves,
    /// Smoked fish and meat, with a sack of crayfish.
    Smoked,
    /// Bark, roots and bottles that heal, with kola and ginger.
    Medicine,
    /// Papayas, soursops, safous and palm nuts.
    Orchard,
    /// Sugar cane and leeks, between two larger pitches.
    Cane,
    /// Cocoa, coffee and tea from the hills, between two larger pitches.
    Harvest,
}

/// How wide a large pitch and a small one are along the street.
const WIDTHS: [f32; 2] = [4.4, 1.9];
/// How deep every pitch is, and how high its goods are.
const DEPTH: f32 = 1.6;
const HEIGHT: f32 = 1.0;
/// Between two neighbours. Nobody walks through there.
const APART: f32 = 0.45;
/// After this many metres of goods without a break, a way through stays free.
const ROW: f32 = 13.0;
/// How wide that way is: a bike that slipped behind the goods comes out there.
const WAY_THROUGH: f32 = BEHIND_GOODS;
/// Where nothing fits, the next place is tried this much further.
const NEXT_TRY: f32 = 0.5;
/// How close a pitch may be to a pole or a parked vehicle.
const BESIDE_A_POLE: f32 = 1.2;
/// How many kinds of large and of small pitches one street has. Each kind in view costs a draw call,
/// so a new kind of goods changes from street to street instead of adding to the picture.
const KINDS: [usize; 2] = [6, 3];
/// The share of the traders who are ill today.
const STAYS_AT_HOME: f32 = 0.06;

impl Pitch {
    /// All of them.
    pub const ALL: [Self; 15] = [
        Self::Vegetables,
        Self::Fruit,
        Self::Roots,
        Self::Fish,
        Self::Pots,
        Self::Food,
        Self::Sacks,
        Self::Plantains,
        Self::Tomatoes,
        Self::Leaves,
        Self::Smoked,
        Self::Medicine,
        Self::Orchard,
        Self::Cane,
        Self::Harvest,
    ];
    /// Those that need a large place, and those that fit between two others.
    const LARGE: [Self; 10] = [
        Self::Vegetables,
        Self::Fruit,
        Self::Roots,
        Self::Fish,
        Self::Pots,
        Self::Food,
        Self::Leaves,
        Self::Smoked,
        Self::Medicine,
        Self::Orchard,
    ];
    const SMALL: [Self; 5] =
        [Self::Sacks, Self::Plantains, Self::Tomatoes, Self::Cane, Self::Harvest];

    /// Its width along the street, its depth and its height, in metres.
    #[must_use]
    pub fn size(self) -> (f32, f32, f32) {
        let is_small = Self::SMALL.contains(&self);
        (WIDTHS[usize::from(is_small)], DEPTH, HEIGHT)
    }
}

/// The pitches of every street of traders on this map.
///
/// `beside` is what people keep beside their houses there.
pub(crate) fn pitches(
    map: &Map,
    buildings: &[Building],
    objects: &[Object],
    (beside, plants_and_washing): (&[Kept], &[Lot]),
) -> Vec<Kept> {
    let crossings = map.crossings();
    let vehicles = map.vehicles();
    let yards = scrapyards::yards(&map.places);
    let mut pitches = Vec::new();
    for street in map.streets.iter().filter(|it| it.life == Life::Trade) {
        let across = goods_beside(street);
        let ground = street.area(ROOM.max(across) + DEPTH).grown(PASSAGE);
        let near = map.around(street);
        let shortcuts = map.shortcuts.iter().map(|it| it.free().grown(APART));
        // What stands there, with the room that it needs.
        let poles = objects.iter().filter_map(Object::solid);
        let poles = poles.chain(vehicles.iter().map(|it| it.area));
        let taken = buildings.iter().map(|it| it.area.grown(APART));
        let taken = taken
            .chain(poles.map(|it| it.grown(BESIDE_A_POLE)))
            .chain(beside.iter().map(|it| it.area.grown(APART)))
            .chain(yards.iter().flat_map(Yard::free))
            .chain(plants_and_washing.iter().map(|it| it.grown(APART)))
            .chain(shortcuts);
        let taken: Vec<Lot> = taken.filter(|it| it.overlaps(ground)).collect();
        // Where a lane bends, the pitches of its last part are in the way.
        let is_near = |it: &&Kept| it.area.overlaps(ground);
        let before: Vec<Lot> =
            pitches.iter().filter(is_near).map(|it| it.area.grown(APART)).collect();
        let is_free = |lot: &Lot| {
            near.is_open(lot, &crossings)
                && near.sells_beside_the_roads(lot)
                && taken.iter().chain(&before).all(|it| !it.overlaps(*lot))
                // The slowest question comes last.
                && near.waters.leaves(lot)
        };
        // The passages to the yards stay free, and so does the ground of a police check.
        let houses = buildings.iter().map(|it| it.area.grown(PASSAGE));
        let houses: Vec<Lot> = houses.filter(|it| it.overlaps(ground)).collect();
        let is_unbuilt = |lot: &Lot| {
            is_free(lot)
                && houses.iter().all(|it| !it.overlaps(*lot))
                && near.streets.iter().all(|it| !it.area(ROOM).overlaps(*lot))
        };
        let goods: Vec<Lot> = (buildings.iter())
            .filter(|it| it.kind == BuildingKind::Goods && it.area.overlaps(ground))
            .map(|it| it.area.grown(APART))
            .collect();
        let continues = |lot: &Lot| goods.iter().any(|it| it.overlaps(*lot));
        let seed = u64::from(street.from.0.to_bits()) << 32 | u64::from(street.from.1.to_bits());
        let mut rng = Rng::with_seed(seed ^ u64::from(map.seed) ^ 0x3a7);
        let (mut large, mut small) = (Pitch::LARGE, Pitch::SMALL);
        rng.shuffle(&mut large);
        rng.shuffle(&mut small);
        let kinds = [&large[..KINDS[0]], &small[..KINDS[1]]];
        for side in [-1.0, 1.0] {
            pitches.extend(row(street, (side, across), (kinds, &mut rng), &is_free, &continues));
            let behind = (side, street.setback() + DEPTH / 2.0);
            pitches.extend(row(street, behind, (kinds, &mut rng), &is_unbuilt, &|_| false));
        }
    }
    pitches
}

/// The pitches on one side of a street, with their middles this far from its own. The goods that already stand there are a part of its rows.
fn row(
    street: &Street,
    (side, across): (f32, f32),
    (kinds, rng): ([&[Pitch]; 2], &mut Rng),
    is_free: &impl Fn(&Lot) -> bool,
    is_in_a_row: &impl Fn(&Lot) -> bool,
) -> Vec<Kept> {
    let mut found = Vec::new();
    // Every trader sells something else than the last few before them.
    let [mut large, mut small] = kinds.map(<[Pitch]>::to_vec);
    rng.shuffle(&mut large);
    rng.shuffle(&mut small);
    let mut large = large.into_iter().cycle();
    let mut small = small.into_iter().cycle();
    // Where the next pitch may start, and where the row starts that it goes on.
    let (mut from, mut row_starts) = (0.0, None);
    while from < street.length() {
        let place = |width: f32| {
            let middle = street.place(side, from + width / 2.0, across);
            Lot::around(middle, (width / 2.0, DEPTH / 2.0), street.ahead())
        };
        let fits = WIDTHS.map(place).into_iter().zip(WIDTHS).find(|(lot, _)| is_free(lot));
        let Some((area, width)) = fits else {
            if !is_in_a_row(&place(NEXT_TRY)) {
                row_starts = None;
            }
            from += NEXT_TRY;
            continue;
        };
        if from + width - *row_starts.get_or_insert(from) > ROW {
            row_starts = None;
            from += WAY_THROUGH;
            continue;
        }
        let kinds =
            if width == WIDTHS[0] { &mut large as &mut dyn Iterator<Item = _> } else { &mut small };
        if rng.f32() >= STAYS_AT_HOME
            && let Some(kind) = kinds.next()
        {
            found.push(Kept { kind: Clutter::Market(kind), area, towards: street.towards(side) });
        }
        from += width + APART;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        clutter::clutter,
        power::{CableKind, Network},
        spots::{LENGTH, Places},
    };

    fn market_of(map: &Map) -> Vec<Kept> {
        clutter(map).into_iter().filter(|it| matches!(it.kind, Clutter::Market(_))).collect()
    }

    /// How much of the two sides of a street has goods on it, from 0 to 1, away from its ends.
    fn share(street: &Street, goods: &[Lot]) -> f32 {
        let steps = (street.length() - 24.0) as u16;
        let places = (0..steps).flat_map(|step| {
            [-GOODS, GOODS].map(|across| street.point(12.0 + f32::from(step), across))
        });
        let full = places.filter(|at| goods.iter().any(|it| it.contains(at.0, at.1)));
        full.count() as f32 / f32::from(2 * steps)
    }

    #[test]
    fn the_streets_of_the_traders_are_full() {
        let map = Map::first(21);
        let goods = map.buildings().into_iter().filter(|it| it.kind == BuildingKind::Goods);
        let old: Vec<Lot> = goods.map(|it| it.area).collect();
        let all: Vec<Lot> =
            old.iter().copied().chain(market_of(&map).iter().map(|it| it.area)).collect();
        let is_long = |it: &&Street| it.life == Life::Trade && it.length() > 60.0;
        for street in map.streets.iter().filter(is_long) {
            let (before, now) = (share(street, &old), share(street, &all));
            assert!(now >= 0.5 && now > before + 0.1, "{:?}: {before} to {now}", street.from);
        }
    }

    #[test]
    fn a_street_sells_a_few_kinds_and_the_town_sells_them_all() {
        let map = Map::first(21);
        let pitches = market_of(&map);
        let kind = |it: &Kept| if let Clutter::Market(kind) = it.kind { Some(kind) } else { None };
        for street in map.streets.iter().filter(|it| it.life == Life::Trade) {
            let on_it = pitches.iter().filter(|it| {
                let (x, z) = it.area.middle();
                street.area(ROOM).contains(x, z)
            });
            let mut kinds: Vec<Pitch> = Vec::new();
            for new in on_it.filter_map(kind) {
                if !kinds.contains(&new) {
                    kinds.push(new);
                }
            }
            // Pitches of a street that crosses may count too.
            let most = 2 * (KINDS[0] + KINDS[1]);
            assert!(kinds.len() <= most, "{:?}: {kinds:?}", street.from);
        }
        for wanted in Pitch::ALL {
            assert!(pitches.iter().any(|it| kind(it) == Some(wanted)), "nobody sells {wanted:?}");
        }
    }

    #[test]
    fn a_bike_passes_between_the_two_rows_and_behind_them() {
        let map = Map::first(21);
        let (buildings, pitches) = (map.buildings(), market_of(&map));
        for (at, pitch) in pitches.iter().enumerate() {
            for street in &map.streets {
                let middle = street.area(GOODS - DEPTH / 2.0 - 0.1);
                assert!(!middle.overlaps(pitch.area), "{pitch:?} is on the road");
            }
            // Its own row may touch it. Everything else leaves the width of a bike and more.
            let others = buildings.iter().filter(|it| it.kind != BuildingKind::Goods);
            assert!(others.clone().all(|it| !it.area.overlaps(pitch.area.grown(1.0))), "{pitch:?}");
            assert!(pitches[at + 1..].iter().all(|it| !it.area.overlaps(pitch.area)), "{pitch:?}");
        }
    }

    #[test]
    fn no_row_is_longer_than_a_rider_wants_to_go_around() {
        let map = Map::first(21);
        let pitches = market_of(&map);
        // Neighbours are the pitches that nobody can walk between.
        for first in &pitches {
            let (x, z) = first.area.ahead();
            let (mut end, mut metres) = (*first, first.area.size().0);
            while let Some(next) = pitches.iter().find(|it| {
                let (one, other) = (end.area.middle(), it.area.middle());
                let ahead = (other.0 - one.0) * x + (other.1 - one.1) * z;
                ahead > 0.1 && it.area.overlaps(end.area.grown(APART + 0.1))
            }) {
                metres += APART + next.area.size().0;
                end = *next;
            }
            // Where a lane bends, the row of its next part can touch it with one pitch.
            assert!(metres <= ROW + WIDTHS[0] + 0.1, "{metres} m from {:?}", first.area.middle());
        }
    }

    #[test]
    fn no_pitch_stands_in_the_way_of_a_low_wire_or_a_police_check() {
        let map = Map::first(21);
        let pitches = market_of(&map);
        let network = Network::of(&map);
        for low in network.cables.iter().filter(|it| it.kind == CableKind::Low) {
            let [one, other] = network.ends(low);
            let middle = (f32::midpoint(one[0], other[0]), f32::midpoint(one[2], other[2]));
            assert!(pitches.iter().all(|it| it.area.distance(middle.0, middle.1) > 3.0));
        }
        for spot in Places::of(&map).spots {
            let away = pitches.iter().map(|it| it.area.distance(spot.at.0, spot.at.1));
            assert!(away.fold(f32::MAX, f32::min) > LENGTH.0, "{:?}", spot.at);
        }
    }
}
