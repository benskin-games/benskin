//! Where the cars drive: along the large roads, which bend and go on from one street to the next.

use std::sync::Arc;

use fastrand::Rng;

use super::{
    APART, APART_FROM_OPPOSITE, APPEARS, APPEARS_IN_VIEW, BEFORE_THE_END, FILLS_FROM, LINE,
};
use crate::{country::Laid, map::Map};

mod bridges;
mod dead_ends;
mod roads;
mod turn;

pub use turn::turns;

type Point = (f32, f32);

/// Two roads are one when a driver turns less than about 50 degrees between them: this is the cosine.
const GOES_ON: f32 = 0.64;
/// A sharper bend is round over this many metres before and after its corner.
const ROUND: f32 = 4.0;
/// A round bend is so many straight pieces.
const PIECES: u8 = 6;
/// Two ends this close are the same place, in metres.
const SAME: f32 = 0.05;
/// The most that a car goes aside in a bend, as a share of [`LINE`].
const WIDEST: f32 = 1.5;
/// A car turns over this many metres before and after a bend.
const TURNS_OVER: f32 = 4.0;
/// The share of the cars that come towards the player.
const COMES: f32 = 0.75;

/// The way of the cars in one direction of a large road. A place along it is a number of metres. On
/// the main street, that number is `z`.
#[derive(Debug, Clone, PartialEq)]
pub struct Lane {
    /// The way the cars go along it: 1 or -1.
    pub towards: f32,
    /// The middle of the lane, and the place along it of each point.
    points: Arc<[(Point, f32)]>,
    /// The lowest and the highest place along it where cars drive.
    ends: (f32, f32),
    /// The parts of it that are the main street.
    main: Arc<[(f32, f32)]>,
    /// Its sharp bends: from where to where a car turns there.
    bends: Arc<[(f32, f32)]>,
}

impl Lane {
    /// One lane of the road through these points. `main` says which part is the main street.
    fn new(road: &[Point], towards: f32, main: Option<(f32, f32)>) -> Option<Self> {
        let middle = beside(road, towards * LINE);
        let mut points: Vec<(Point, f32)> = Vec::with_capacity(middle.len());
        let mut bends = Vec::new();
        let place = |points: &mut Vec<(Point, f32)>, at: Point| {
            let along = points.last().map_or(0.0, |(before, along)| along + away(*before, at));
            points.push((at, along));
            along
        };
        let mut nodes = Vec::with_capacity(middle.len());
        for (number, &at) in middle.iter().enumerate() {
            let along = if let Some(round) = round(road, &middle, number) {
                let all: Vec<f32> = round.into_iter().map(|it| place(&mut points, it)).collect();
                bends.push((*all.first()?, *all.last()?));
                None
            } else {
                Some(place(&mut points, at))
            };
            nodes.push(along);
        }
        if let Some((low, high)) = main {
            // An end may be in a bend, where the lane is a little aside. A place between them is not.
            let on_it = |it: &Point| it.0.abs() < SAME && it.1 > low - SAME && it.1 < high + SAME;
            let first = road.iter().position(on_it)?;
            let mut known =
                road.iter().zip(&nodes).skip(first + 1).chain(road.iter().zip(&nodes).skip(first));
            let by = known.find_map(|(it, along)| on_it(it).then_some(it.1 - (*along)?))?;
            points.iter_mut().for_each(|(_, along)| *along += by);
            bends.iter_mut().for_each(|(low, high)| (*low, *high) = (*low + by, *high + by));
        }
        let ends = (points.first()?.1 + BEFORE_THE_END, points.last()?.1 - BEFORE_THE_END);
        let main = main.into_iter().collect();
        Some(Self { towards, points: points.into(), ends, main, bends: bends.into() })
    }

    /// The same lane on the metres of another map, for a car that is still on it when the map changes.
    /// It is no part of the main street of that map.
    #[must_use]
    pub fn moved(&self, laid: Laid) -> Self {
        let points = self.points.iter().map(|&(at, along)| (laid.out(at), along)).collect();
        Self { points, main: [].into(), ..self.clone() }
    }

    /// The straight part of the lane at this place. The first and the last one go on for ever.
    fn part(&self, along: f32) -> [(Point, f32); 2] {
        let last = self.points.len().saturating_sub(1).max(1);
        let after = self.points.iter().position(|it| it.1 > along).unwrap_or(last).clamp(1, last);
        [self.points[after - 1], self.points[after]]
    }

    /// The point of the lane at this place along it.
    #[must_use]
    pub fn at(&self, along: f32) -> Point {
        let [(from, start), (to, end)] = self.part(along);
        let share = (along - start) / (end - start);
        (from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share)
    }

    /// Which way the cars look there. They turn slowly where the road bends.
    #[must_use]
    pub fn ahead(&self, along: f32) -> Point {
        let (from, to) = (self.at(along - TURNS_OVER), self.at(along + TURNS_OVER));
        let long = away(from, to).max(f32::EPSILON) * self.towards;
        ((to.0 - from.0) / long, (to.1 - from.1) / long)
    }

    /// The place along the lane that is nearest to a point, and how far the point is from there.
    #[must_use]
    pub fn locate(&self, at: Point) -> (f32, f32) {
        let mut nearest = (0.0, f32::MAX);
        for two in self.points.windows(2) {
            let [(from, start), (to, end)] = [two[0], two[1]];
            let part = (to.0 - from.0, to.1 - from.1);
            // Beside a bridge, a part is not exactly as long as its metres along the lane. A car that counted
            // on it would step back as far as it drives, and stand there for ever.
            let share = (at.0 - from.0) * part.0 + (at.1 - from.1) * part.1;
            let share = (share / (part.0 * part.0 + part.1 * part.1)).clamp(0.0, 1.0);
            let far = away(at, (from.0 + part.0 * share, from.1 + part.1 * share));
            let along = share * (end - start);
            if far < nearest.1 {
                nearest = (start + along, far);
            }
        }
        nearest
    }

    /// Whether cars drive there.
    #[must_use]
    pub fn goes_on(&self, along: f32) -> bool {
        (self.ends.0..=self.ends.1).contains(&along)
    }

    /// How far ahead the next sharp bend starts for a car at this place, in metres: 0 in the bend.
    pub(super) fn next_bend(&self, along: f32) -> Option<f32> {
        let ahead = |&(low, high): &(f32, f32)| {
            let (one, other) = ((low - along) * self.towards, (high - along) * self.towards);
            (one.max(other) > 0.0).then_some(one.min(other).max(0.0))
        };
        self.bends.iter().filter_map(ahead).reduce(f32::min)
    }

    /// Whether this place is on the main street.
    #[must_use]
    pub fn is_on_the_main_street(&self, along: f32) -> bool {
        self.main.iter().any(|&(low, high)| (low..=high).contains(&along))
    }

    /// The places along the lane that are this far from a point.
    fn places_at(&self, from: Point, far: f32) -> impl Iterator<Item = f32> {
        self.points.windows(2).flat_map(move |two| {
            let [(one, start), (other, end)] = [two[0], two[1]];
            let long = end - start;
            let way = ((other.0 - one.0) / long, (other.1 - one.1) / long);
            let to = (from.0 - one.0, from.1 - one.1);
            let (along, across) = (to.0 * way.0 + to.1 * way.1, to.1 * way.0 - to.0 * way.1);
            let reach = (far * far - across * across).sqrt();
            // Without a place that is so far, `reach` is not a number, and no range has it.
            [along - reach, along + reach]
                .into_iter()
                .filter(move |it| (0.0..long).contains(it))
                .map(move |it| start + it)
        })
    }
}

fn away(one: Point, other: Point) -> f32 {
    (one.0 - other.0).hypot(one.1 - other.1)
}

/// The direction from one point to another one, with the length 1.
fn way(from: Point, to: Point) -> Point {
    let long = away(from, to).max(f32::EPSILON);
    ((to.0 - from.0) / long, (to.1 - from.1) / long)
}

/// The line this far on the right of who follows these points.
fn beside(road: &[Point], far: f32) -> Vec<Point> {
    let place = |(at, here): (usize, &Point)| {
        let before = at.checked_sub(1).map(|it| way(road[it], *here));
        let after = road.get(at + 1).map(|it| way(*here, *it));
        let (one, other) = (before.or(after), after.or(before));
        let (one, other) = (one.unwrap_or((1.0, 0.0)), other.unwrap_or((1.0, 0.0)));
        let both = way((0.0, 0.0), (one.0 + other.0, one.1 + other.1));
        // In a bend, the line is a little further from the corner of the road.
        let share = (both.0 * one.0 + both.1 * one.1).max(1.0 / WIDEST);
        (here.0 - both.1 * far / share, here.1 + both.0 * far / share)
    };
    road.iter().enumerate().map(place).collect()
}

/// The round bend of a lane at one of its corners, if the road turns sharply there.
fn round(road: &[Point], lane: &[Point], number: usize) -> Option<Vec<Point>> {
    let [before, here, after] = *road.get(number.checked_sub(1)?..number + 2)? else { return None };
    let (comes, goes) = (way(before, here), way(here, after));
    if comes.0 * goes.0 + comes.1 * goes.1 > GOES_ON {
        return None;
    }
    let corner = lane[number];
    let towards = |other: Point| {
        let share = (ROUND / away(corner, other)).min(0.5);
        (corner.0 + (other.0 - corner.0) * share, corner.1 + (other.1 - corner.1) * share)
    };
    let (from, to) = (towards(lane[number - 1]), towards(lane[number + 1]));
    let point = |piece: u8| {
        let share = f32::from(piece) / f32::from(PIECES);
        let left = 1.0 - share;
        let mix = |from: f32, corner: f32, to: f32| {
            left * left * from + 2.0 * left * share * corner + share * share * to
        };
        (mix(from.0, corner.0, to.0), mix(from.1, corner.1, to.1))
    };
    Some((0..=PIECES).map(point).collect())
}

/// The lanes of the large roads, two for each, also behind the gates that the map shows. The first two are
/// those of the main street, on a map that has one.
#[must_use]
pub fn lanes(map: &Map) -> Vec<Lane> {
    let ends = map.main_street();
    let both_ways = |mut points: Vec<Point>| {
        // The main street lies along `z`, at `x` 0. Its end may be missing, where cars have no way on.
        let on_it = |it: &Point| {
            it.0.abs() < SAME && ends.is_some_and(|(low, high)| (low..=high).contains(&it.1))
        };
        // Another road may start and end there.
        let parts = points.windows(2).filter(|it| it.iter().all(on_it));
        let main = parts.map(|it| (it[0].1.min(it[1].1), it[0].1.max(it[1].1)));
        let main = main.reduce(|one, other| (one.0.min(other.0), one.1.max(other.1)));
        let place = |z: f32| points.iter().position(|it| away(*it, (0.0, z)) < SAME);
        if main.is_some_and(|(low, high)| place(high) < place(low)) {
            points.reverse();
        }
        let lane = move |towards| Lane::new(&points, towards, main);
        [1.0, -1.0].into_iter().filter_map(lane).map(|it| it.over(&map.shown().waters.bridges))
    };
    roads::roads(map).into_iter().flat_map(both_ways).collect()
}

/// Where a car appears next: a lane, and the place along it. It is away from the other cars. It is
/// always [`APPEARS`] from the player, or nearer when the street `fills` because the player is
/// suddenly there. `None` when no place is good now.
#[must_use]
pub fn appears(
    lanes: &[Lane],
    player: Point,
    others: &[Point],
    fills: bool,
    rng: &mut Rng,
) -> Option<(usize, f32)> {
    let far = if fills { FILLS_FROM + (APPEARS - FILLS_FROM) * rng.f32() } else { APPEARS };
    place(lanes, player, others, far, rng)
}

/// The same for a car that the player could see: so far away that it does not show yet.
#[must_use]
pub fn appears_in_view(
    lanes: &[Lane],
    player: Point,
    others: &[Point],
    rng: &mut Rng,
) -> Option<(usize, f32)> {
    place(lanes, player, others, APPEARS_IN_VIEW, rng)
}

/// A good place this far from the player.
fn place(
    lanes: &[Lane],
    player: Point,
    others: &[Point],
    far: f32,
    rng: &mut Rng,
) -> Option<(usize, f32)> {
    let comes = rng.f32() < COMES;
    let mut places = Vec::new();
    for (number, lane) in lanes.iter().enumerate() {
        for along in lane.places_at(player, far).filter(|it| lane.goes_on(*it)) {
            let (at, ahead) = (lane.at(along), lane.ahead(along));
            let nearer = ahead.0 * (player.0 - at.0) + ahead.1 * (player.1 - at.1) > 0.0;
            let is_free = others.iter().all(|&other| {
                let is_opposite = lane.locate(other).1 > LINE;
                away(other, at) >= if is_opposite { APART_FROM_OPPOSITE } else { APART }
            });
            if nearer == comes && is_free {
                places.push((number, along));
            }
        }
    }
    rng.choice(places)
}
