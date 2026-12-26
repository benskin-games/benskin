//! The normal way: the one that every careful driver takes, and the one that a client pays for.
//!
//! It stays on the streets and takes the least time for a careful driver, so it prefers good
//! roads. A driver who knows the bad ones or a yard often finds a shorter way.

use std::{cmp::Reverse, collections::BinaryHeap, ops::Add};

use super::{Beside, Destinations, apart};
use crate::{
    checkpoint,
    map::{Life, Map, Street},
    passenger::RIDE_LENGTH,
    spots::careful_speed,
};

/// Accidents to expect on a kilometre, beside those on another one: of a road without any holes,
/// what bare earth adds, and what the traffic of a main road or of a busy street adds.
const ACCIDENTS: Accidents = Accidents { smooth: 0.2, ruts: 1.0, traffic: 0.6 };

/// How much longer a careful driver rides to stay away from a kilometre of danger, and from a
/// kilometre without lamps, in seconds.
const AVOIDS: (f32, f32) = (120.0, 120.0);

/// How fast a careful driver is on the roads of the first map, on average, in metres per second.
const USUAL_SPEED: f32 = 9.2;

struct Accidents {
    smooth: f32,
    ruts: f32,
    traffic: f32,
}

/// What a client can know about a way before the ride.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Way {
    /// Its length.
    pub metres: f32,
    /// How long a careful driver takes, without a stop.
    pub seconds: f32,
    /// How dangerous its roads are: the length of a road with average danger that would bring as
    /// many accidents, in kilometres.
    pub danger: f32,
    /// How much of it has no street lamps, in kilometres. Thieves wait there.
    pub dark: f32,
    /// How many police checks to expect.
    pub checks: f32,
}

impl Add for Way {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            metres: self.metres + other.metres,
            seconds: self.seconds + other.seconds,
            danger: self.danger + other.danger,
            dark: self.dark + other.dark,
            checks: self.checks + other.checks,
        }
    }
}

impl Way {
    /// A way of this many metres along one street.
    fn along(street: &Street, metres: f32) -> Self {
        let kilometres = metres / 1_000.0;
        let is_busy =
            street.main || matches!(street.life, Life::Axis | Life::Trade | Life::Station);
        let traffic = if is_busy { ACCIDENTS.traffic } else { 0.0 };
        let ruts = ACCIDENTS.ruts * (1.0 - street.quality);
        Self {
            metres,
            seconds: metres / careful_speed(street.quality),
            danger: kilometres * (ACCIDENTS.smooth + ruts + traffic),
            dark: if street.has_lamps() { 0.0 } else { kilometres },
            checks: metres / RIDE_LENGTH * checkpoint::chance_on(street.quality),
        }
    }

    /// An ordinary way that takes a careful driver this long, for the simulated days. Its risks are
    /// the average ones of the first map.
    #[must_use]
    pub fn usual(seconds: f32) -> Self {
        Self::usual_metres(seconds * USUAL_SPEED)
    }

    /// The same for a way of this length.
    #[must_use]
    pub fn usual_metres(metres: f32) -> Self {
        let kilometres = metres / 1_000.0;
        Self {
            metres,
            seconds: metres / USUAL_SPEED,
            danger: 0.61 * kilometres,
            dark: 0.52 * kilometres,
            checks: 2.1 * kilometres,
        }
    }

    /// How little a careful driver likes this way, in seconds: they make a detour to stay away from
    /// bad roads and from dark ones.
    fn dislike(&self) -> f32 {
        self.seconds + AVOIDS.0 * self.danger + AVOIDS.1 * self.dark
    }

    /// The one of both that a careful driver takes.
    fn better(self, other: Self) -> Self {
        if other.dislike() < self.dislike() { other } else { self }
    }
}

/// The normal way from each stop to each other one.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct NormalWays {
    /// `None` when no street joins the two.
    ways: Vec<Vec<Option<Way>>>,
    /// The number of the stop that follows on the way.
    next: Vec<Vec<usize>>,
}

impl NormalWays {
    /// `next` says which stops follow each stop on a street.
    pub(super) fn of(map: &Map, stops: &[(f32, f32)], next: &[Vec<(usize, f32)>]) -> Self {
        let legs: Vec<Vec<(usize, Way)>> = stops
            .iter()
            .zip(next)
            .map(|(&at, next)| {
                let leg = |&(to, _): &(usize, f32)| {
                    let there = stops[to];
                    let joins = map.streets.iter().filter(|it| it.passes(at) && it.passes(there));
                    let ways = joins.map(|street| Way::along(street, apart(street, at, there)));
                    Some((to, ways.reduce(Way::better)?))
                };
                next.iter().filter_map(leg).collect()
            })
            .collect();
        let (ways, next) = (0..stops.len()).map(|from| ways_from(from, &legs)).unzip();
        Self { ways, next }
    }

    /// The stops on the way from one to another, both included.
    fn stops(&self, mut from: usize, to: usize) -> Vec<usize> {
        let mut stops = vec![from];
        while from != to {
            from = self.next[from][to];
            stops.push(from);
        }
        stops
    }
}

/// The normal way from this stop to each one, and the stop that comes first on it. `legs` holds the
/// ways to the stops that follow each stop.
fn ways_from(start: usize, legs: &[Vec<(usize, Way)>]) -> (Vec<Option<Way>>, Vec<usize>) {
    let mut ways = vec![None; legs.len()];
    let mut first: Vec<_> = (0..legs.len()).collect();
    ways[start] = Some(Way::default());
    // The best way comes first. The order of the bits is that of the seconds, as none is below 0.
    let mut waiting = BinaryHeap::from([Reverse((0.0_f32.to_bits(), start))]);
    while let Some(Reverse((dislike, here))) = waiting.pop() {
        let Some(way) = ways[here] else { continue };
        if f32::from_bits(dislike) > way.dislike() {
            continue;
        }
        for &(there, leg) in &legs[here] {
            let way = way + leg;
            if ways[there].is_none_or(|it: Way| way.dislike() < it.dislike()) {
                ways[there] = Some(way);
                first[there] = if here == start { there } else { first[here] };
                waiting.push(Reverse((way.dislike().to_bits(), there)));
            }
        }
    }
    (ways, first)
}

impl Destinations {
    /// The normal way from one place to another, or `None` when no street joins them.
    #[must_use]
    pub fn normal_way(&self, from: (f32, f32), to: (f32, f32)) -> Option<Way> {
        self.fastest(&self.beside(from), &self.beside(to)).map(|found| found.0)
    }

    /// The places where the normal way turns, with both ends: a line to draw on a map.
    #[must_use]
    pub fn normal_line(&self, from: (f32, f32), to: (f32, f32)) -> Vec<(f32, f32)> {
        let (starts, ends) = (self.beside(from), self.beside(to));
        let stops = match self.fastest(&starts, &ends) {
            Some((_, Some((first, last)))) => self.normal.stops(first, last),
            _ => Vec::new(),
        };
        let stops: Vec<_> = stops.into_iter().map(|stop| self.stops[stop]).collect();
        // The line lies on the road, and only its ends beside it.
        let on_the_road = |place: &Beside, other: &Beside, stop: Option<&(f32, f32)>| {
            let leads_there = |street: &usize| match stop {
                Some(&stop) => self.streets[*street].passes(stop),
                None => other.streets.contains(street),
            };
            let street = &self.streets[place.streets.iter().copied().find(leads_there)?];
            Some(street.point(street.locate(place.at.0, place.at.1).along, 0.0))
        };
        let mut line = vec![from];
        line.extend(on_the_road(&starts, &ends, stops.first()));
        line.extend(&stops);
        line.extend(on_the_road(&ends, &starts, stops.last()));
        line.push(to);
        line.dedup();
        line
    }

    /// The normal way, with its first and its last stop. A way along one street has none.
    pub(super) fn fastest(
        &self,
        from: &Beside,
        to: &Beside,
    ) -> Option<(Way, Option<(usize, usize)>)> {
        let same = from.streets.iter().filter(|street| to.streets.contains(street));
        let straight = same.map(|&street| {
            let street = &self.streets[street];
            Way::along(street, apart(street, from.at, to.at))
        });
        if let Some(way) = straight.reduce(Way::better) {
            return Some((way, None));
        }
        let (starts, ends) = (self.ways_to_stops(from), self.ways_to_stops(to));
        let over = |&(first, start): &(usize, Way)| {
            let all = ends.iter().filter_map(move |&(last, end)| {
                Some((start + self.normal.ways[first][last]? + end, Some((first, last))))
            });
            all.collect::<Vec<_>>()
        };
        starts
            .iter()
            .flat_map(over)
            .min_by(|one, other| one.0.dislike().total_cmp(&other.0.dislike()))
    }

    /// The stops on the streets beside this place, and the way to each.
    fn ways_to_stops(&self, place: &Beside) -> Vec<(usize, Way)> {
        let to = |&(number, _): &(usize, f32)| {
            let stop = self.stops[number];
            let streets = place.streets.iter().map(|&street| &self.streets[street]);
            let streets = streets.filter(|street| street.passes(stop));
            let ways = streets.map(|street| Way::along(street, apart(street, place.at, stop)));
            Some((number, ways.reduce(Way::better)?))
        };
        place.stops.iter().filter_map(to).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bad lane straight on, and a good road with lamps around it.
    fn town(around: f32) -> Destinations {
        let mut map = Map::first(1);
        let road = |from, to| Street::new(from, to, 0.95, Life::Axis);
        map.shortcuts.clear();
        map.streets = vec![
            Street::new((0.0, 0.0), (200.0, 0.0), 0.05, Life::Quiet),
            road((0.0, 0.0), (0.0, around)),
            road((0.0, around), (200.0, around)),
            road((200.0, around), (200.0, 0.0)),
            road((200.0, 0.0), (300.0, 0.0)),
            road((-100.0, 0.0), (0.0, 0.0)),
        ];
        Destinations::of(&map)
    }

    const ENDS: [(f32, f32); 2] = [(-50.0, 0.0), (250.0, 0.0)];

    #[test]
    fn the_normal_way_goes_around_a_bad_dark_lane_and_a_shorter_way_is_left_to_the_player() {
        let [from, to] = ENDS;
        let places = town(60.0);
        let way = places.normal_way(from, to).unwrap();
        assert_eq!((way.metres.round(), places.metres(from, to)), (420.0, 300.0));
        let line = [from, (0.0, 0.0), (0.0, 60.0), (200.0, 60.0), (200.0, 0.0), to];
        assert_eq!(places.normal_line(from, to), line);
        assert_eq!(way.dark, 0.0);
    }

    #[test]
    fn nobody_makes_a_very_long_detour_for_a_good_road() {
        let [from, to] = ENDS;
        let way = town(400.0).normal_way(from, to).unwrap();
        assert_eq!(way.metres.round(), 300.0);
        assert!((way.dark - 0.2).abs() < 1e-3, "{}", way.dark);
    }

    #[test]
    fn every_place_of_the_town_has_a_normal_way_that_its_line_follows() {
        let places = Destinations::of(&Map::first(1));
        for to in places.fronts.iter().step_by(40).map(|front| front.at) {
            let from = (6.0, -50.0);
            let way = places.normal_way(from, to).unwrap();
            let line = places.normal_line(from, to);
            let drawn: f32 =
                line.windows(2).map(|it| (it[0].0 - it[1].0).hypot(it[0].1 - it[1].1)).sum();
            // Both ends lie beside the middle of the road.
            assert!(
                (drawn - way.metres).abs() < 15.0 + 0.05 * way.metres,
                "{drawn} m of {way:?} to {to:?}"
            );
            assert!(way.metres > places.metres(from, to) - 0.1, "{way:?} to {to:?}");
        }
    }

    /// The simulated days ride over these ways.
    #[test]
    fn the_usual_way_has_the_average_length_and_risks_of_the_map() {
        let places = Destinations::of(&Map::first(1));
        let streets = places.streets.iter().step_by(3);
        let ways =
            streets.map(|street| street.point(street.length() / 2.0, 3.0)).flat_map(|from| {
                [0.1, 0.3, 0.5, 0.7, 0.9]
                    .map(|roll| places.normal_way(from, places.choose(from, [roll, 1.0 - roll])?))
            });
        let all = ways.flatten().reduce(Way::add).unwrap();
        println!(
            "{all:?} per s: {} per km {} {} {}",
            all.metres / all.seconds,
            all.danger / all.metres * 1e3,
            all.dark / all.metres * 1e3,
            all.checks / all.metres * 1e3
        );
        let usual = Way::usual(all.seconds);
        // The numbers of `usual` are those of the straight streets before. The new ones are safer and
        // have more lamps, but also more checks on good roads. Who sets the prices measures them again.
        for (found, expected) in [
            (all.metres, usual.metres),
            (all.danger, usual.danger),
            (all.dark, usual.dark),
            (all.checks, usual.checks),
        ] {
            assert!((0.7..1.9).contains(&(found / expected)), "{found}, {expected} in {usual:?}");
        }
    }
}
