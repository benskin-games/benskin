//! Where a client goes: the front of a real building, a short ride away.
//!
//! Every client pays the same fare, so every ride has about the same length. Places are in
//! metres, as `(x, z)` on the ground.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use crate::{
    map::{BuildingKind, HALF_WIDTH, Map, Street},
    passenger::RIDE_LENGTH,
};

mod far;
pub(crate) use far::ACROSS_THE_TOWN;
mod strangers;

/// The shortest and the longest ride that a client asks for, along the streets, in metres.
const SHORTEST: f32 = 90.0;
const LONGEST: f32 = 150.0;
/// From the edge of the road to where the client gets off, in metres.
const FROM_THE_EDGE: f32 = 1.0;

/// The places on the map where a client can go, and the ways between the crossings.
#[derive(Debug, Clone, PartialEq)]
pub struct Destinations {
    streets: Vec<Street>,
    /// The crossings and the ends of the streets.
    stops: Vec<(f32, f32)>,
    /// How far each stop is from each other one along the streets, in metres.
    ways: Vec<Vec<f32>>,
    fronts: Vec<Beside>,
    /// The lit crossroads.
    lit: Vec<Beside>,
}

/// A place beside a street.
#[derive(Debug, Clone, PartialEq)]
struct Beside {
    at: (f32, f32),
    /// The numbers of the streets that pass here.
    streets: Vec<usize>,
    /// The numbers of the stops on these streets, and how far each one is, in metres.
    stops: Vec<(usize, f32)>,
}

impl Destinations {
    /// The front of every building of this map, on the road.
    #[must_use]
    pub fn of(map: &Map) -> Self {
        let stops = map.stops();
        let ways = ways(map, &stops);
        let (streets, fronts, lit) = (map.streets.clone(), Vec::new(), Vec::new());
        let mut places = Self { streets, stops, ways, fronts, lit };
        let buildings = map.buildings().into_iter().filter(|it| has_a_door(it.kind));
        let fronts = buildings.filter_map(|it| front(map, it.area.middle()));
        places.fronts = fronts.map(|at| places.beside(at)).collect();
        places.lit = map.lit.iter().map(|&at| places.beside(at)).collect();
        places
    }

    /// Where a client who gets on at `from` goes. `roll` is between 0 and 1.
    ///
    /// Far from the houses, where no place is close enough, it is the one that comes nearest to
    /// an ordinary ride.
    #[must_use]
    pub fn choose(&self, from: (f32, f32), roll: f32) -> Option<(f32, f32)> {
        let from = self.beside(from);
        let away: Vec<_> = self.fronts.iter().map(|to| (to.at, self.by_road(&from, to))).collect();
        let near: Vec<_> =
            away.iter().filter(|(_, metres)| (SHORTEST..=LONGEST).contains(metres)).collect();
        if near.is_empty() {
            let from_ordinary = |metres: f32| (metres - RIDE_LENGTH).abs();
            return away
                .into_iter()
                .min_by(|one, other| from_ordinary(one.1).total_cmp(&from_ordinary(other.1)))
                .map(|(to, _)| to);
        }
        let turn = (roll.clamp(0.0, 1.0) * near.len() as f32) as usize;
        near.get(turn.min(near.len() - 1)).map(|(to, _)| *to)
    }

    /// Where the first client of a game goes: straight on, towards -z, so that a new player only
    /// has to ride and stop.
    #[must_use]
    pub fn straight_on(&self, from: (f32, f32)) -> Option<(f32, f32)> {
        let ahead = |to: &(f32, f32)| from.1 - to.1;
        self.fronts
            .iter()
            .map(|front| front.at)
            .filter(|to| (to.0 - from.0).abs() <= HALF_WIDTH && ahead(to) >= SHORTEST)
            .min_by(|one, other| ahead(one).total_cmp(&ahead(other)))
    }

    /// How far it is from one place to another along the streets, in metres.
    #[must_use]
    pub fn metres(&self, from: (f32, f32), to: (f32, f32)) -> f32 {
        self.by_road(&self.beside(from), &self.beside(to))
    }

    fn by_road(&self, from: &Beside, to: &Beside) -> f32 {
        let same = from.streets.iter().filter(|street| to.streets.contains(street));
        let straight = same.map(|&street| apart(&self.streets[street], from.at, to.at));
        if let Some(metres) = straight.reduce(f32::min) {
            return metres;
        }
        let over = |&(first, start): &(usize, f32)| {
            to.stops.iter().map(move |&(last, end)| start + self.ways[first][last] + end)
        };
        from.stops.iter().flat_map(over).fold(f32::MAX, f32::min)
    }

    fn beside(&self, at: (f32, f32)) -> Beside {
        let on = |street: &Street, (x, z): (f32, f32), beside: f32| {
            let place = street.locate(x, z);
            place.across.abs() <= beside && place.beyond == 0.0
        };
        let streets = (0..self.streets.len()).filter(|&it| on(&self.streets[it], at, BESIDE));
        let streets: Vec<_> = streets.collect();
        let away = |stop: (f32, f32)| {
            let passing = streets.iter().map(|&street| &self.streets[street]);
            let passing = passing.filter(|street| street.passes(stop));
            passing.map(|street| apart(street, at, stop)).reduce(f32::min)
        };
        let stops = self.stops.iter().enumerate();
        let stops = stops.filter_map(|(number, &stop)| Some((number, away(stop)?))).collect();
        Beside { at, streets, stops }
    }
}

/// The shortest way from each stop to each other one, in metres.
fn ways(map: &Map, stops: &[(f32, f32)]) -> Vec<Vec<f32>> {
    let numbers: HashMap<_, _> = (0..).zip(stops).map(|(number, at)| (bits(*at), number)).collect();
    let next: Vec<Vec<(usize, f32)>> = stops
        .iter()
        .map(|&(x, z)| {
            let next = map.next_of(stops, (x, z)).into_iter();
            next.map(|to| (numbers[&bits(to)], (x - to.0).hypot(z - to.1))).collect()
        })
        .collect();
    (0..stops.len()).map(|from| ways_from(from, &next)).collect()
}

/// A place that a map can find again.
fn bits((x, z): (f32, f32)) -> (u32, u32) {
    (x.to_bits(), z.to_bits())
}

/// The shortest way from this stop to each one, when `next` says which ones follow each stop and how far
/// they are.
fn ways_from(start: usize, next: &[Vec<(usize, f32)>]) -> Vec<f32> {
    let mut ways = vec![f32::INFINITY; next.len()];
    ways[start] = 0.0;
    // The nearest stop comes first. The order of the bits is that of the metres, as none is below 0.
    let mut waiting = BinaryHeap::from([Reverse((0.0_f32.to_bits(), start))]);
    while let Some(Reverse((metres, here))) = waiting.pop() {
        let metres = f32::from_bits(metres);
        if metres > ways[here] {
            continue;
        }
        for &(there, leg) in &next[here] {
            let metres = metres + leg;
            if metres < ways[there] {
                ways[there] = metres;
                waiting.push(Reverse((metres.to_bits(), there)));
            }
        }
    }
    ways
}

/// Someone this far from the middle of a street is still beside it, in metres.
const BESIDE: f32 = 12.0;

/// How far a rider goes from one place beside this street to another one.
fn apart(street: &Street, one: (f32, f32), other: (f32, f32)) -> f32 {
    let (one, other) = (street.locate(one.0, one.1), street.locate(other.0, other.1));
    (one.along - other.along).abs() + (one.across - other.across).abs()
}

/// Whether someone can live, work or shop there.
pub(crate) fn has_a_door(kind: BuildingKind) -> bool {
    use BuildingKind::{
        CarvedPoles, CattlePen, CattleRamp, CocoaDryer, ContainerLifter, Containers, Display,
        EngineRow, FlagMast, Floodlight, Forklift, Goal, Goods, HillMast, Logs, MechanicShed,
        OpenContainer, PanelRack, PartsShop, PoliceHut, PortGate, PortGoods, PortTruck, QuayCrane,
        SchoolBell, ScrapFence, ScrapGate, ScrapHeap, StadiumStand, StadiumTerrace, StadiumWall,
        Stretcher, Terrace, Unfinished, Walkway, WaterTower, WreckCar, WreckHatchback,
        WreckMinibus, WreckStack, YardCrane, ZebuStatue,
    };
    let is_a_part = matches!(
        kind,
        StadiumStand
            | StadiumTerrace
            | StadiumWall
            | Floodlight
            | Goal
            | CarvedPoles
            | Walkway
            | FlagMast
            | SchoolBell
            | Stretcher
            | HillMast
    );
    // No client walks through a fence to the shop behind it.
    let is_scrap = matches!(
        kind,
        ScrapFence
            | ScrapGate
            | ScrapHeap
            | PartsShop
            | MechanicShed
            | EngineRow
            | PanelRack
            | WreckCar
            | WreckHatchback
            | WreckMinibus
            | WreckStack
    );
    let is_a_load = matches!(kind, Containers | OpenContainer | Logs | PortGoods);
    let is_a_machine =
        matches!(kind, QuayCrane | YardCrane | PortTruck | ContainerLifter | Forklift);
    let is_for_cattle = matches!(kind, ZebuStatue | CattlePen | CattleRamp | CocoaDryer);
    !is_a_part
        && !is_for_cattle
        && !is_a_load
        && !is_a_machine
        && !is_scrap
        && !kind.is_of_a_quarry()
        // The door at the gate of the port is that of the customs beside it.
        && !matches!(kind, PortGate | Goods | Terrace | Display | PoliceHut | Unfinished | WaterTower)
}

/// The side of the road in front of a building.
fn front(map: &Map, (x, z): (f32, f32)) -> Option<(f32, f32)> {
    let places = map.streets.iter().map(|street| (street, street.locate(x, z)));
    let (street, place) = places
        .filter(|(_, place)| place.beyond == 0.0)
        .min_by(|(_, one), (_, other)| one.across.abs().total_cmp(&other.across.abs()))?;
    let across = (street.half_width - FROM_THE_EDGE).max(0.0) * place.across.signum();
    Some(street.point(place.along, across))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn destinations() -> Destinations {
        Destinations::of(&Map::first(1))
    }

    /// Where people wave: beside the main street.
    fn pickups() -> impl Iterator<Item = (f32, f32)> {
        (-320_i16..=220).step_by(10).map(|z| (6.0, f32::from(z)))
    }

    const ROLLS: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 0.999];

    #[test]
    fn every_place_is_on_a_road() {
        let places = destinations();
        assert!(places.fronts.len() > 50, "{}", places.fronts.len());
        for (x, z) in places.fronts.iter().map(|front| front.at) {
            let on_a_road = places.streets.iter().any(|street| {
                let place = street.locate(x, z);
                place.beyond == 0.0 && place.across.abs() < HALF_WIDTH
            });
            assert!(on_a_road, "{x}, {z}");
        }
    }

    #[test]
    fn a_ride_in_the_neighbourhood_is_about_as_long_as_before() {
        let (places, mut all) = (destinations(), Vec::new());
        for from in pickups().filter(|(_, z)| *z > -200.0) {
            for roll in ROLLS {
                let metres = places.metres(from, places.choose(from, roll).unwrap());
                assert!((SHORTEST..=LONGEST).contains(&metres), "{metres} m from {from:?}");
                all.push(metres);
            }
        }
        let average = all.iter().sum::<f32>() / all.len() as f32;
        assert!((average - RIDE_LENGTH).abs() < 15.0, "{average}");
    }

    #[test]
    fn nobody_on_the_road_out_asks_for_a_very_short_or_long_ride() {
        let places = destinations();
        for from in pickups() {
            let metres = places.metres(from, places.choose(from, 0.5).unwrap());
            assert!((70.0..=250.0).contains(&metres), "{metres} m from {from:?}");
        }
    }

    #[test]
    fn clients_from_one_place_go_to_many_streets() {
        let places = destinations();
        let to = |roll: u8| places.choose((6.0, -50.0), f32::from(roll) / 100.0).unwrap();
        let away = (0..100).map(to).filter(|to| to.0.abs() > HALF_WIDTH).count();
        assert!((20..=95).contains(&away), "{away} of 100 leave the main street");
    }

    #[test]
    fn the_first_client_goes_straight_on() {
        let (x, z) = destinations().straight_on((0.0, 0.0)).unwrap();
        assert!(x.abs() < HALF_WIDTH && (-LONGEST..=-SHORTEST).contains(&z), "{x}, {z}");
    }

    #[test]
    fn the_way_follows_the_streets() {
        let places = destinations();
        // Along the main street, then along the axis.
        let axis = places.metres((0.0, 0.0), (-128.3, -173.2));
        assert!((axis - 280.4).abs() < 0.5, "{axis}");
        assert!((places.metres((0.0, 0.0), (0.0, -100.0)) - 100.0).abs() < 0.01);
        // A road that bends is longer than the straight line between its ends.
        let around = places.metres((0.0, -150.0), (440.0, -92.0));
        assert!((442.0..460.0).contains(&around), "{around}");
    }
}
