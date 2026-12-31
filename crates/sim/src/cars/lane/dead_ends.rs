//! What to do where a large road ends in the middle of nowhere for a car: it goes on through the wide
//! streets of the quarter up to another large road. Where no street leads there, the cars turn off before.

use std::{cmp::Ordering, collections::BinaryHeap};

use super::{Point, away, way};

/// A driver turns up to about 110 degrees from one street into the next: this is the cosine.
const SHARPEST: f32 = -0.35;
/// Where two streets meet, the ends of both are this close, in metres.
const MEET: f32 = 0.2;

/// The way from one node of the net to another one.
#[derive(Clone, Copy)]
struct Step {
    to: usize,
    ahead: Point,
    long: f32,
}

/// The streets that are wide enough for a car, and where they meet.
struct Net {
    at: Vec<Point>,
    steps: Vec<Vec<Step>>,
}

fn dot(one: Point, other: Point) -> f32 {
    one.0 * other.0 + one.1 * other.1
}

impl Net {
    fn new(streets: &[(Point, Point)], leaves: impl Fn(Point) -> bool) -> Self {
        let mut net = Self { at: Vec::new(), steps: Vec::new() };
        for &(from, to) in streets {
            let (one, other) = (net.add(from), net.add(to));
            if one != other {
                let (ahead, long) = (way(from, to), away(from, to));
                net.steps[one].push(Step { to: other, ahead, long });
                net.steps[other].push(Step { to: one, ahead: (-ahead.0, -ahead.1), long });
            }
        }
        net.without_dead_ends(leaves);
        net
    }

    fn node(&self, at: Point) -> Option<usize> {
        self.at.iter().position(|it| away(*it, at) < MEET)
    }

    fn add(&mut self, at: Point) -> usize {
        self.node(at).unwrap_or_else(|| {
            self.at.push(at);
            self.steps.push(Vec::new());
            self.at.len() - 1
        })
    }

    /// Takes away each street that leads nowhere, until none is left.
    fn without_dead_ends(&mut self, leaves: impl Fn(Point) -> bool) {
        let mut ends: Vec<usize> = (0..self.at.len()).collect();
        while let Some(end) = ends.pop() {
            if let [step] = self.steps[end][..]
                && !leaves(self.at[end])
            {
                self.steps[end].clear();
                self.steps[step.to].retain(|it| it.to != end);
                ends.push(step.to);
            }
        }
    }

    fn joins(&self, from: Point, to: Point) -> bool {
        let both = self.node(from).zip(self.node(to));
        both.is_some_and(|(from, to)| self.steps[from].iter().any(|it| it.to == to))
    }

    /// The shortest way for a car that comes to the end of its `road`, up to a place that `arrives` there. It
    /// never leads over the same road again.
    fn way_on(&self, road: &[Point], arrives: impl Fn(Point, Point) -> bool) -> Option<Vec<Point>> {
        let mut came: Vec<Vec<Option<(usize, usize)>>> =
            self.steps.iter().map(|it| vec![None; it.len()]).collect();
        let (from, ahead) = end(road)?;
        let start = self.node(from)?;
        let nodes: Vec<_> = road.iter().filter_map(|it| self.node(*it)).collect();
        let is_new = |from: usize, step: &Step| {
            !nodes.windows(2).any(|it| *it == [from, step.to] || *it == [step.to, from])
        };
        let mut next = BinaryHeap::new();
        let may_turn = |ahead: Point, step: &Step| dot(ahead, step.ahead) > SHARPEST;
        for (number, step) in self.steps[start].iter().enumerate() {
            if may_turn(ahead, step) && is_new(start, step) {
                next.push(Reached { far: step.long, step: (start, number), before: None });
            }
        }
        let mut done: Vec<Vec<bool>> = self.steps.iter().map(|it| vec![false; it.len()]).collect();
        while let Some(Reached { far, step: (node, number), before }) = next.pop() {
            if std::mem::replace(&mut done[node][number], true) {
                continue;
            }
            came[node][number] = before;
            let step = self.steps[node][number];
            if arrives(self.at[step.to], step.ahead) {
                let mut points = vec![self.at[step.to]];
                let mut last = Some((node, number));
                while let Some((node, number)) = last {
                    points.push(self.at[node]);
                    last = came[node][number];
                }
                points.reverse();
                return Some(points);
            }
            for (other, on) in self.steps[step.to].iter().enumerate() {
                if may_turn(step.ahead, on) && !done[step.to][other] && is_new(step.to, on) {
                    let far = far + on.long;
                    next.push(Reached {
                        far,
                        step: (step.to, other),
                        before: Some((node, number)),
                    });
                }
            }
        }
        None
    }
}

/// A street on the way, by its first node and its number there. The nearest one is the greatest.
#[derive(PartialEq)]
struct Reached {
    far: f32,
    step: (usize, usize),
    before: Option<(usize, usize)>,
}

impl Eq for Reached {}

impl Ord for Reached {
    fn cmp(&self, other: &Self) -> Ordering {
        other.far.total_cmp(&self.far).then_with(|| other.step.cmp(&self.step))
    }
}

impl PartialOrd for Reached {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Whether a car that comes to a place in the direction `ahead` can go on along this road.
fn takes(road: &[Point], at: Point, ahead: Point) -> bool {
    let here = road.iter().enumerate().filter(|(_, it)| away(**it, at) < MEET);
    here.into_iter().any(|(number, here)| {
        let before = number.checked_sub(1).map(|it| road[it]);
        let ways = before.into_iter().chain(road.get(number + 1).copied());
        ways.into_iter().any(|it| dot(way(*here, it), ahead) > SHARPEST)
    })
}

/// The place where a road ends, and the direction in which a car comes there.
fn end(road: &[Point]) -> Option<(Point, Point)> {
    let [.., before, end] = road else { return None };
    Some((*end, way(*before, *end)))
}

/// A way that comes to one of its places a second time, up to that place, and the circle that starts there. A
/// car leaves the circle where it came.
fn without_circle(mut way: Vec<Point>) -> (Vec<Point>, Option<Vec<Point>>) {
    let twice = way.iter().enumerate().find_map(|(again, at)| {
        let first = way[..again].iter().position(|it| it == at)?;
        Some((first, again))
    });
    let circle = twice.map(|(first, again)| {
        let circle = way[first..=again].to_vec();
        way.truncate(first + 1);
        circle
    });
    (way, circle)
}

/// Every road goes on up to another one, or it ends sooner. `streets` are those that a car may take, and
/// `leaves` tells where a road leaves the map.
pub(super) fn lead_on(
    mut roads: Vec<Vec<Point>>,
    streets: &[(Point, Point)],
    leaves: impl Fn(Point) -> bool,
) -> Vec<Vec<Point>> {
    let net = Net::new(streets, &leaves);
    for road in &mut roads {
        let leads_on: Vec<bool> = road.windows(2).map(|it| net.joins(it[0], it[1])).collect();
        let first = leads_on.iter().position(|it| *it);
        let last = leads_on.iter().rposition(|it| *it);
        *road = first.zip(last).map_or_else(Vec::new, |(from, to)| road[from..=to + 1].to_vec());
    }
    let takes_one = |roads: &[Vec<Point>], own: usize, at: Point, ahead: Point| {
        let mut others = roads.iter().enumerate().filter(|(number, _)| *number != own);
        leaves(at) || others.any(|(_, it)| takes(it, at, ahead))
    };
    for number in 0..roads.len() {
        for _ in 0..2 {
            roads[number].reverse();
            let Some((at, ahead)) = end(&roads[number]) else { continue };
            if takes_one(&roads, number, at, ahead) {
                continue;
            }
            let on = net.way_on(&roads[number], |at, ahead| takes_one(&roads, number, at, ahead));
            if let Some(on) = on {
                let (on, circle) = without_circle(on);
                roads[number].extend(on.into_iter().skip(1));
                roads.extend(circle);
            } else if let Some(around) =
                net.way_on(&roads[number], |at, ahead| takes(&roads[number], at, ahead))
            {
                // Around some houses, and back to the same road.
                let (around, circle) = without_circle(around);
                roads.push(around);
                roads.extend(circle);
            }
        }
    }
    // A road that ends sooner may be the one that another road led to.
    loop {
        let before: usize = roads.iter().map(Vec::len).sum();
        for number in 0..roads.len() {
            for _ in 0..2 {
                roads[number].reverse();
                while let Some((at, ahead)) = end(&roads[number])
                    && !takes_one(&roads, number, at, ahead)
                {
                    roads[number].pop();
                }
                if roads[number].len() < 2 {
                    roads[number].clear();
                }
            }
        }
        if roads.iter().map(Vec::len).sum::<usize>() == before {
            break;
        }
    }
    roads.retain(|it| it.len() > 1);
    roads
}
