//! How the streets of each neighbourhood lie. The old quarter winds, the new one is a grid, and the
//! centre is a mix of both.
//!
//! The winding lanes start as a loose net of points. Each point moves aside, some of the ways
//! between them go away, and each way that stays bends. The same seed gives the same lanes on every
//! machine: nothing here uses a function that machines round differently, such as a sine.

use fastrand::Rng;

use crate::{
    map::{Area, Layout, Life, Object, Place, PlaceKind, Street, WORN, Zone},
    region::{Gate, Region},
    soil::Soil,
};

mod outskirts;
mod quarters;
pub(crate) mod regions;

pub(crate) use quarters::Standing;

type Point = (f32, f32);

/// The old quarter, in the west.
const OLD: Area = Area { low: (-510.0, -200.0), high: (-190.0, 200.0) };
/// The centre, with the main street and the heavy axis.
const CENTRE: Area = Area { low: (-190.0, -200.0), high: (190.0, 200.0) };
/// The new quarter, in the east.
const NEW: Area = Area { low: (190.0, -200.0), high: (510.0, 200.0) };

/// Where the ways from the centre enter the old quarter.
const INTO_THE_OLD: [(Point, Life); 3] = [
    ((-190.0, -150.0), Life::Homes),
    ((-190.0, 20.0), Life::OldHomes),
    ((-190.0, 90.0), Life::Trade),
];

/// Points of the net along `x` and along `z`.
const NET: (usize, usize) = (4, 6);
/// From the edge of the quarter to the first point, in metres.
const FROM_THE_EDGE: f32 = 42.0;
/// How far a point of the net moves aside, along `x` and along `z`, at most, in metres.
const MOVES: f32 = 19.0;
/// How far the middle of a way moves aside, at least and at most, in metres.
const BENDS: (f32, f32) = (4.0, 12.0);
/// How many ways of the net go away.
const GONE: usize = 9;
/// How many lanes may end between the houses.
const DEAD_ENDS: usize = 3;
/// Two lanes that start at one point are at least 50 degrees apart: this is the cosine.
const WIDEST: f32 = 0.643;
/// Two lanes that do not meet are at least this far apart, in metres.
const APART: f32 = 24.0;
/// How many nets are tried before the last one is taken.
const TRIES: u8 = 200;

/// The neighbourhoods. The centre comes first, then the old and the new quarter.
///
/// The town stands on hills of red earth. The old quarter lies in the valley, where the clay is
/// grey, and the diggers of the new quarter have just cut into the red clay of a hill.
pub(crate) fn zones(seed: u32) -> Vec<Zone> {
    let mut zones = vec![
        Zone { area: CENTRE, layout: Layout::Mixed, soil: Soil::Laterite },
        Zone { area: OLD, layout: Layout::Winding, soil: Soil::ValleyClay },
        Zone { area: NEW, layout: Layout::Grid, soil: Soil::RedClay },
    ];
    zones.extend(outskirts::zones());
    zones.extend(quarters::all(seed).map(|quarter| quarter.zone));
    zones
}

/// The places with a name outside the centre.
pub(crate) fn places(seed: u32) -> Vec<Place> {
    let mut places = outskirts::places().to_vec();
    places.extend(quarters::all(seed).into_iter().flat_map(|quarter| quarter.places));
    places.push(Place { kind: PlaceKind::Toll, at: quarters::TOLL });
    places
}

/// Where the road to the other towns leaves the large town.
pub(crate) fn gate() -> Gate {
    let (x, z) = quarters::TOLL;
    Gate::new((x, z), (x - 1.0, z), Region::FirstRoad)
}

/// What the quarters put at one spot each. Only the large town has quarters.
pub(crate) fn standing(region: Region) -> impl Iterator<Item = Standing> {
    quarters::standing().filter(move |_| region == Region::LargeTown)
}

/// The plants of the fields of the quarters, whether there is room for them or not.
pub(crate) fn plants(region: Region) -> impl Iterator<Item = Object> {
    quarters::plants().filter(move |_| region == Region::LargeTown)
}

/// The large power lines, the first ones from the power station.
pub(crate) fn power_lines() -> &'static [&'static [Point]] {
    &quarters::POWER
}

/// The ground between the neighbourhoods.
pub(crate) fn open_land() -> Vec<Area> {
    [&outskirts::OPEN[..], &quarters::OPEN[..], &quarters::SHORTCUTS[..]].concat()
}

/// Every street, how many of them belong to the first three neighbourhoods, and how many to the first
/// seven. The main ones come first.
pub(crate) fn streets(seed: u32) -> (Vec<Street>, [usize; 2]) {
    let mut lanes = centre();
    lanes.extend(grid());
    let mut rng = Rng::with_seed(u64::from(seed) ^ 0x01d);
    let old = winding(&OLD, &INTO_THE_OLD, &mut rng, |rng| match rng.u8(0..10) {
        0 => Life::Trade,
        1 | 2 => Life::Quiet,
        _ => Life::OldHomes,
    });
    let mut around = outskirts::lanes(seed, &old);
    let count = |lanes: &[Vec<Street>]| lanes.iter().map(Vec::len).sum::<usize>();
    let outskirts = count(&around);
    around.extend(quarters::trunk_lanes());
    around.extend(quarters::all(seed).into_iter().flat_map(|quarter| quarter.lanes));
    let all = [&old[..], &around[..]].concat();
    around.extend(quarters::shortcuts(&all));
    lanes.extend(old);
    let first = count(&lanes);
    lanes.extend(around);
    let streets = numbered(lanes);
    (streets, [first, first + outskirts])
}

/// The streets of these lanes. Each one knows its lane, and how far along it is.
fn numbered(lanes: Vec<Vec<Street>>) -> Vec<Street> {
    let numbered = (0..).zip(lanes);
    numbered
        .flat_map(|(lane, parts)| {
            let mut before = 0.0;
            parts.into_iter().map(move |part| {
                let part = part.part_of(lane, before);
                before += part.length();
                part
            })
        })
        .collect()
}

/// A lane through these points, one after the other.
fn lane(points: &[Point], quality: f32, life: Life) -> Vec<Street> {
    points.windows(2).map(|ends| Street::new(ends[0], ends[1], quality, life)).collect()
}

/// The same lane, with a road of paving stones.
fn paved(lane: Vec<Street>) -> Vec<Street> {
    lane.into_iter().map(Street::paved).collect()
}

/// The main street and the roads that somebody planned, with crooked lanes between them.
fn centre() -> Vec<Vec<Street>> {
    let main = |from, to, quality, life| Street::new((0.0, from), (0.0, to), quality, life).main();
    vec![
        vec![
            main(300.0, -320.0, WORN, Life::Homes),
            // The good road is the trap: the police wait there.
            main(-320.0, -620.0, 0.95, Life::OpenRoad),
            main(-620.0, -860.0, 0.1, Life::OpenRoad),
        ],
        // The heavy axis, well paved. It goes on through the new quarter.
        lane(&[(-190.0, -150.0), (480.0, -150.0)], 0.95, Life::Axis),
        lane(&[(-190.0, 90.0), (190.0, 90.0)], 0.05, Life::Trade),
        paved(lane(&[(120.0, 90.0), (120.0, -150.0)], 0.85, Life::Homes)),
        lane(
            &[(-120.0, 90.0), (-136.0, 38.0), (-112.0, -30.0), (-130.0, -92.0), (-120.0, -150.0)],
            0.3,
            Life::Quiet,
        ),
        lane(&[(-112.0, -30.0), (-60.0, -15.0), (0.0, -30.0)], 0.1, Life::Homes),
        lane(&[(120.0, -70.0), (64.0, -53.0), (0.0, -70.0)], 0.25, Life::Trade),
        lane(&[(-136.0, 38.0), (-190.0, 20.0)], 0.2, Life::OldHomes),
    ]
}

/// The straight streets of the new quarter. Their crossings lie in the middle of the squares of
/// the ground.
fn grid() -> Vec<Vec<Street>> {
    let across = |from, z, quality, life| lane(&[(from, z), (480.0, z)], quality, life);
    let along = |x, quality, life| lane(&[(x, 150.0), (x, -150.0)], quality, life);
    vec![
        across(120.0, -30.0, 0.7, Life::NewHomes),
        across(190.0, 90.0, 0.6, Life::Homes),
        across(240.0, -90.0, 0.25, Life::NewHomes),
        across(240.0, 30.0, 0.3, Life::NewHomes),
        across(240.0, 150.0, 0.15, Life::NewHomes),
        along(240.0, 0.35, Life::NewHomes),
        paved(along(320.0, 0.85, Life::Homes)),
        along(400.0, 0.3, Life::NewHomes),
        along(480.0, 0.1, Life::Quiet),
    ]
}

/// A way between two points of a net, and the place where it bends.
#[derive(Debug, Clone, Copy)]
struct Way {
    ends: (usize, usize),
    bend: Point,
}

impl Way {
    /// The other end, for a way that starts or ends at this point.
    fn from(&self, point: usize) -> Option<usize> {
        match self.ends {
            (one, other) if one == point => Some(other),
            (one, other) if other == point => Some(one),
            _ => None,
        }
    }
}

struct Net {
    points: Vec<Point>,
    ways: Vec<Way>,
}

fn minus(one: Point, other: Point) -> Point {
    (one.0 - other.0, one.1 - other.1)
}

fn dot(one: Point, other: Point) -> f32 {
    one.0 * other.0 + one.1 * other.1
}

fn length(of: Point) -> f32 {
    dot(of, of).sqrt()
}

/// The nearest crossing, bend or end of these lanes.
fn nearest_stop(lanes: &[Vec<Street>], to: Point) -> Option<Point> {
    let away = |at: &Point| length(minus(*at, to));
    let ends = lanes.iter().flatten().flat_map(|street| [street.from, street.to]);
    ends.min_by(|one, other| away(one).total_cmp(&away(other)))
}

/// A number between `-most` and `most`.
fn aside(rng: &mut Rng, most: f32) -> f32 {
    most * (2.0 * rng.f32() - 1.0)
}

/// Lanes that nobody planned. They reach each of the `entrances` on the edge of the `area`. `life`
/// says who lives along the others.
fn winding(
    area: &Area,
    entrances: &[(Point, Life)],
    rng: &mut Rng,
    life: impl Fn(&mut Rng) -> Life,
) -> Vec<Vec<Street>> {
    let mut net = Net::loose(area, entrances, rng);
    for _ in 1..TRIES {
        if net.is_rideable() {
            break;
        }
        net = Net::loose(area, entrances, rng);
    }
    let mut lanes = Vec::new();
    for points in net.lanes() {
        let entrance = entrances.iter().find(|(at, _)| points.contains(at));
        let life = entrance.map_or_else(|| life(rng), |(_, life)| *life);
        let quality = if life == Life::Homes { 0.5 } else { 0.05 + 0.3 * rng.f32() };
        lanes.push(lane(&points, quality, life));
    }
    lanes
}

impl Net {
    /// A net over the area without some of its ways.
    fn loose(area: &Area, entrances: &[(Point, Life)], rng: &mut Rng) -> Self {
        let (columns, rows) = NET;
        let inner = area.grown(-FROM_THE_EDGE);
        let (width, depth) = inner.size();
        let step = (width / (columns - 1) as f32, depth / (rows - 1) as f32);
        let mut points: Vec<Point> = Vec::new();
        for row in 0..rows {
            for column in 0..columns {
                let x = inner.low.0 + step.0 * column as f32 + aside(rng, MOVES);
                let z = inner.low.1 + step.1 * row as f32 + aside(rng, MOVES);
                // Houses stand between a lane and the edge.
                let (x, z) = (x.max(inner.low.0 - 10.0), z.max(inner.low.1 - 10.0));
                points.push((x.min(inner.high.0), z.min(inner.high.1 + 10.0)));
            }
        }
        let mut ends = Vec::new();
        for (at, _) in points.iter().enumerate() {
            if at % columns + 1 < columns {
                ends.push((at, at + 1));
            }
            if at / columns + 1 < rows {
                ends.push((at, at + columns));
            }
        }
        drop_some(&mut ends, points.len(), rng);
        for (entrance, _) in entrances {
            let away = |at: &usize| length(minus(points[*at], *entrance));
            let nearest =
                (0..columns * rows).min_by(|one, other| away(one).total_cmp(&away(other)));
            ends.extend(nearest.map(|nearest| (points.len(), nearest)));
            points.push(*entrance);
        }
        let ways = ends.into_iter().map(|ends| {
            let (from, to) = (points[ends.0], points[ends.1]);
            let (x, z) = minus(to, from);
            let (least, most) = BENDS;
            let by = (least + (most - least) * rng.f32()) / length((x, z));
            let by = if rng.bool() { by } else { -by };
            let bend = (f32::midpoint(from.0, to.0) - z * by, f32::midpoint(from.1, to.1) + x * by);
            Way { ends, bend }
        });
        let ways = ways.collect();
        Self { points, ways }
    }

    /// Where the ways that start at this point go first.
    fn arms(&self, point: usize) -> Vec<Point> {
        let mine = self.ways.iter().filter(|way| way.from(point).is_some());
        mine.map(|way| minus(way.bend, self.points[point])).collect()
    }

    /// Whether houses fit between the lanes, and no turn is too sharp.
    fn is_rideable(&self) -> bool {
        let wide =
            |one: Point, other: Point| dot(one, other) <= WIDEST * length(one) * length(other);
        let turns = (0..self.points.len()).all(|point| {
            let arms = self.arms(point);
            arms.iter().enumerate().all(|(at, arm)| arms[..at].iter().all(|it| wide(*it, *arm)))
        });
        let places = |way: &Way| {
            let (from, bend, to) = (self.points[way.ends.0], way.bend, self.points[way.ends.1]);
            (0..=10u8).map(f32::from).flat_map(move |step| {
                [(from, bend), (bend, to)].map(|(one, other)| {
                    let share = step / 10.0;
                    (one.0 + (other.0 - one.0) * share, one.1 + (other.1 - one.1) * share)
                })
            })
        };
        let apart = |one: &Way, other: &Way| {
            one.from(other.ends.0).is_some()
                || one.from(other.ends.1).is_some()
                || places(one).all(|at| places(other).all(|it| length(minus(at, it)) > APART))
        };
        let ways = self.ways.iter().enumerate();
        turns && ways.into_iter().all(|(at, way)| self.ways[..at].iter().all(|it| apart(it, way)))
    }

    /// The points of each lane, from one crossing or end to the next. Two ways that only follow each
    /// other are one lane.
    fn lanes(&self) -> Vec<Vec<Point>> {
        let count = |point: usize| self.ways.iter().filter(|it| it.from(point).is_some()).count();
        let mut left = self.ways.clone();
        let mut lanes = Vec::new();
        for start in (0..self.points.len()).filter(|&point| count(point) != 2) {
            while let Some(at) = left.iter().position(|way| way.from(start).is_some()) {
                let (mut here, mut next) = (start, Some(at));
                let mut points = vec![self.points[start]];
                while let Some(at) = next {
                    let way = left.swap_remove(at);
                    here = way.from(here).unwrap_or(here);
                    points.extend([way.bend, self.points[here]]);
                    let goes_on = count(here) == 2;
                    next = left.iter().position(|way| goes_on && way.from(here).is_some());
                }
                lanes.push(points);
            }
        }
        lanes
    }
}

/// Takes ways out of a net, but never one that something behind it needs.
fn drop_some(ends: &mut Vec<(usize, usize)>, points: usize, rng: &mut Rng) {
    let (mut gone, mut dead_ends) = (0, 0);
    let mut order = ends.clone();
    rng.shuffle(&mut order);
    for way in order {
        if gone == GONE {
            break;
        }
        let without: Vec<_> = ends.iter().copied().filter(|it| *it != way).collect();
        let arms = |point| without.iter().filter(|it| it.0 == point || it.1 == point).count();
        let new_ends = [way.0, way.1].into_iter().filter(|&point| arms(point) == 1).count();
        if dead_ends + new_ends <= DEAD_ENDS && is_whole(&without, points) {
            (gone, dead_ends) = (gone + 1, dead_ends + new_ends);
            *ends = without;
        }
    }
}

/// Whether every point is in reach of every other one.
fn is_whole(ends: &[(usize, usize)], points: usize) -> bool {
    let mut seen = vec![0];
    let mut at = 0;
    while let Some(&here) = seen.get(at) {
        for &(one, other) in ends {
            let next = if one == here { other } else { one };
            if (one == here || other == here) && !seen.contains(&next) {
                seen.push(next);
            }
        }
        at += 1;
    }
    seen.len() == points
}
