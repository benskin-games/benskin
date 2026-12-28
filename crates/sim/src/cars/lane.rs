//! Where the cars drive: along the large roads, which bend and go on from one street to the next.

use std::sync::Arc;

use fastrand::Rng;

use super::{
    APART, APART_FROM_OPPOSITE, APPEARS, APPEARS_IN_VIEW, BEFORE_THE_END, FILLS_FROM, LINE,
};
use crate::{
    country::Laid,
    map::{HALF_WIDTH, Life, Map, Street},
};

mod bridges;
mod turn;

pub use turn::turns;

type Point = (f32, f32);

/// Two roads are one when a driver turns less than about 50 degrees between them: this is the cosine.
const GOES_ON: f32 = 0.64;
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
    /// The bend where a car turns into another road, if this is the way through one.
    pub(super) bend: Option<(f32, f32)>,
}

impl Lane {
    /// One lane of the road through these points. `main` says which part is the main street.
    fn new(road: &[Point], towards: f32, main: Option<(f32, f32)>) -> Option<Self> {
        let middle = beside(road, towards * LINE);
        let mut along = 0.0;
        let mut points: Vec<(Point, f32)> = Vec::with_capacity(middle.len());
        for at in middle {
            along += points.last().map_or(0.0, |(before, _)| away(*before, at));
            points.push((at, along));
        }
        if let Some((low, _)) = main {
            // Its first end may be in a bend, where the lane is a little aside.
            let known = road.iter().position(|it| away(*it, (0.0, low)) < SAME)? + 1;
            let by = road.get(known)?.1 - points.get(known)?.1;
            points.iter_mut().for_each(|(_, along)| *along += by);
        }
        let ends = (points.first()?.1 + BEFORE_THE_END, points.last()?.1 - BEFORE_THE_END);
        let main = main.into_iter().collect();
        Some(Self { towards, points: points.into(), ends, main, bend: None })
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
            let long = end - start;
            let way = ((to.0 - from.0) / long, (to.1 - from.1) / long);
            let along = (at.0 - from.0) * way.0 + (at.1 - from.1) * way.1;
            let along = along.clamp(0.0, long);
            let far = away(at, (from.0 + way.0 * along, from.1 + way.1 * along));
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

/// Whether cars drive on a street. The others are too narrow, or too bad.
fn is_driven(street: &Street) -> bool {
    street.main || matches!(street.life, Life::Axis | Life::Avenue)
}

/// The streets that `takes` wants, as roads: one for each row of streets that follow each other.
fn rows(map: &Map, takes: impl Fn(&Street) -> bool) -> Vec<Vec<Point>> {
    let mut rows: Vec<Vec<Point>> = Vec::new();
    let mut last = None;
    // The main street comes first, so each road that goes on from it is the same one.
    for street in map.streets.iter().filter(|it| takes(it)) {
        match rows.last_mut() {
            Some(road) if last == Some(street.lane) && road.last() == Some(&street.from) => {
                road.push(street.to);
            }
            _ => rows.push(vec![street.from, street.to]),
        }
        last = Some(street.lane);
    }
    rows
}

/// The large roads. Where one goes on as another one, both are one road.
fn roads(map: &Map) -> Vec<Vec<Point>> {
    let mut left = rows(map, is_driven);
    if left.is_empty() {
        return left;
    }
    // Between two quarters, a large road is an open road. It never starts there.
    let mut open = rows(map, |it| !is_driven(it) && it.life == Life::OpenRoad);
    // Through a quarter, it can be a street like the others there, as wide as itself. The stalls of a market
    // stand on the road.
    let is_wide = |it: &Street| it.half_width >= HALF_WIDTH && it.life != Life::Trade;
    let mut wide = rows(map, |it| !is_driven(it) && it.life != Life::OpenRoad && is_wide(it));
    let mut roads = Vec::new();
    while !left.is_empty() {
        let mut road = left.remove(0);
        // First on from its end, then on from its start.
        for _ in 0..2 {
            loop {
                if let Some(next) = goes_on_as(&road, &left) {
                    join(&mut road, left.remove(next));
                } else if let Some(next) = goes_on_as(&road, &open) {
                    join(&mut road, open.remove(next));
                } else if let Some(next) = goes_on_as(&road, &wide) {
                    let mut through = road.clone();
                    join(&mut through, wide[next].clone());
                    let is_over =
                        [&left, &open].iter().all(|it| goes_on_as(&through, it).is_none());
                    if is_over {
                        break;
                    }
                    wide.remove(next);
                    road = through;
                } else {
                    break;
                }
            }
            road.reverse();
        }
        roads.push(road);
    }
    roads
}

/// Goes on from the end of a road as another one, which starts or ends there.
fn join(road: &mut Vec<Point>, mut next: Vec<Point>) {
    if road.last().is_some_and(|end| away(next[0], *end) > SAME) {
        next.reverse();
    }
    road.extend(next.into_iter().skip(1));
}

/// Which of the other roads starts or ends where this one ends, and is the straightest way on.
fn goes_on_as(road: &[Point], others: &[Vec<Point>]) -> Option<usize> {
    let [.., before, end] = road else { return None };
    let ahead = way(*before, *end);
    let straight = |other: &Vec<Point>| {
        let ends = [(other.first(), other.get(1)), (other.last(), other.iter().nth_back(1))];
        let ways = ends.into_iter().filter_map(|(first, second)| {
            let next = way(*first?, *second?);
            (away(*first?, *end) < SAME).then_some(next.0 * ahead.0 + next.1 * ahead.1)
        });
        ways.fold(-1.0, f32::max)
    };
    let next = others.iter().enumerate().map(|(at, other)| (at, straight(other)));
    next.max_by(|one, other| one.1.total_cmp(&other.1)).filter(|it| it.1 > GOES_ON).map(|it| it.0)
}

/// The lanes of the large roads, two for each. The first two are those of the main street, on a map
/// that has one.
#[must_use]
pub fn lanes(map: &Map) -> Vec<Lane> {
    let ends = map.main_street();
    let both_ways = |mut road: Vec<Point>| {
        let place = |z: f32| road.iter().position(|it| away(*it, (0.0, z)) < SAME);
        let main = ends.and_then(|(low, high)| Some((place(low)?, place(high)?)));
        if main.is_some_and(|(low, high)| high < low) {
            road.reverse();
        }
        let main = main.and(ends);
        let lane = move |towards| Lane::new(&road, towards, main);
        [1.0, -1.0].into_iter().filter_map(lane).map(|it| it.over(&map.waters.bridges))
    };
    roads(map).into_iter().flat_map(both_ways).collect()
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
