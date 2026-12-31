//! The large roads that the cars take. Each one leads on at both ends: into another large road, or behind a
//! gate. So no car has to turn around.

use super::{GOES_ON, Point, SAME, away, bridges::has_two_lanes, dead_ends, way};
use crate::{
    cars::LOST,
    map::{HALF_WIDTH, Life, Map, Street},
    region::RegionKind,
};

/// The end of a road this close to a gate is at the gate, in metres.
const AT_A_GATE: f32 = 1.0;

/// The roads for the cars of a map, also behind the gates that it shows.
pub(super) fn roads(map: &Map) -> Vec<Vec<Point>> {
    let map = map.shown();
    // Between two towns, the cars drive on the road that joins them.
    let is_road = map.region.kind() == RegionKind::Road;
    let takes = |it: &Street| is_driven(it) || is_road && it.highway;
    let roads = large(map, takes);
    let narrow: Vec<_> = map.waters.bridges.iter().filter(|it| !has_two_lanes(it)).collect();
    let is_free = |it: &&Street| {
        narrow
            .iter()
            .map(|bridge| it.locate(bridge.at.0, bridge.at.1))
            .all(|bridge| bridge.across.abs() > it.half_width || bridge.beyond > 0.0)
    };
    let takes_or_may = |it: &&Street| takes(it) || is_wide(it) && is_free(it);
    let streets: Vec<_> =
        map.streets.iter().filter(takes_or_may).map(|it| (it.from, it.to)).collect();
    let gates = &map.alone().gates;
    let leaves = |at: Point| {
        let is_far = !map.is_own(at) && gates.iter().all(|gate| away(gate.at, at) > LOST);
        is_far || map.gates.iter().any(|gate| away(gate.at, at) < AT_A_GATE)
    };
    dead_ends::lead_on(roads, &streets, leaves)
}

/// Whether cars drive on a street. The others are too narrow, or too bad.
fn is_driven(street: &Street) -> bool {
    street.main || matches!(street.life, Life::Axis | Life::Avenue)
}

/// Whether a street is as wide as a large road, and free. The stalls of a market stand on the road.
fn is_wide(street: &Street) -> bool {
    street.half_width >= HALF_WIDTH && !matches!(street.life, Life::Trade | Life::Crafts)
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
fn large(map: &Map, is_driven: impl Fn(&Street) -> bool) -> Vec<Vec<Point>> {
    let mut left = rows(map, &is_driven);
    if left.is_empty() {
        return left;
    }
    // Between two quarters, a large road is an open road. It never starts there.
    let mut open = rows(map, |it| !is_driven(it) && it.life == Life::OpenRoad);
    // Through a quarter, it can be a street like the others there.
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
