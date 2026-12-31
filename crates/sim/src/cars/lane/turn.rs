//! Where a large road ends, a car turns into another one, or it turns around. So no car has to go away
//! while the player looks at it.

use fastrand::Rng;

use super::{BEFORE_THE_END, Lane, Point, away};

/// A driver decides this far before the end of the road, in metres.
const DECIDES: f32 = 32.0;
/// A road that passes this close to the end of another one meets it there.
const MEETS: f32 = 8.0;
/// A bend starts and ends this far from where the two lanes cross.
const CORNER: f32 = 5.0;
/// Where a car joins another lane, so much of it is left at least.
const LEFT: f32 = 15.0;
/// Two ways are across each other when the sine of the angle between them is more than this.
const ACROSS: f32 = 0.35;
/// How far a car swings out while it turns around, as the length of the handles of its curve.
const SWING: f32 = 7.0;
/// A bend is so many straight pieces.
const PIECES: u8 = 10;
/// So much of the road behind a car stays in its lane.
const BEHIND: f32 = 8.0;

/// A bend from one lane into another one.
struct Bend {
    /// Where it leaves the first lane, and where it joins the other one, as places along them.
    from: f32,
    to: f32,
    curve: [Point; 4],
}

fn dot(one: Point, other: Point) -> f32 {
    one.0 * other.0 + one.1 * other.1
}

fn on(from: Point, way: Point, far: f32) -> Point {
    (from.0 + way.0 * far, from.1 + way.1 * far)
}

/// A part of a lane, from one place along it to another one.
type Part = (f32, f32);

/// The pieces of these parts between two places along a lane, as metres from the first one.
fn between(parts: &[Part], from: f32, to: f32) -> impl Iterator<Item = Part> {
    let (low, high) = (from.min(to), from.max(to));
    parts.iter().filter_map(move |&(start, end)| {
        let (start, end) = (start.max(low), end.min(high));
        let (one, other) = ((start - from).abs(), (end - from).abs());
        (start < end).then_some((one.min(other), one.max(other)))
    })
}

impl Lane {
    /// The place along it where its cars come to its end, and how far that is from here.
    fn end(&self, along: f32) -> (f32, f32) {
        let end = if self.towards > 0.0 { self.ends.1 } else { self.ends.0 };
        (end, (end - along) * self.towards)
    }

    /// The points between two places along it, both included, in the order in which a car passes them.
    fn between(&self, from: f32, to: f32) -> Vec<Point> {
        let (low, high) = (from.min(to), from.max(to));
        let inside = self.points.iter().filter(|it| it.1 > low + 0.1 && it.1 < high - 0.1);
        let mut points = vec![self.at(low)];
        points.extend(inside.map(|it| it.0));
        points.push(self.at(high));
        if from > to {
            points.reverse();
        }
        points
    }

    /// The bend from the end of this lane into another one, if they meet there.
    fn bend_into(&self, along: f32, other: &Self) -> Option<Bend> {
        let end = self.end(along).0 + self.towards * BEFORE_THE_END;
        let (at, ahead) = (self.at(end), self.ahead(end));
        let (there, far) = other.locate(at);
        if far > MEETS {
            return None;
        }
        let (on_it, its_way) = (other.at(there), other.ahead(there));
        let across = ahead.0 * its_way.1 - ahead.1 * its_way.0;
        let bend = if across.abs() > ACROSS {
            let to_it = (on_it.0 - at.0, on_it.1 - at.1);
            let corner = on(at, ahead, (to_it.0 * its_way.1 - to_it.1 * its_way.0) / across);
            let (from, to) = (on(corner, ahead, -CORNER), on(corner, its_way, CORNER));
            // Cars drive on a road only from a few metres after its start.
            let (from, to) = (self.locate(from).0, other.locate(to).0);
            let to = to.clamp(other.ends.0, other.ends.1);
            Bend { from, to, curve: [self.at(from), corner, corner, other.at(to)] }
        } else {
            // It goes on nearly straight, or it turns around before the end.
            let turns_around = dot(ahead, its_way) < 0.0;
            let from = end - self.towards * BEFORE_THE_END;
            let to = there + other.towards * BEFORE_THE_END;
            let (start, goal) = (self.at(from), other.at(to));
            let long = if turns_around { SWING } else { away(start, goal) / 3.0 };
            let (first, last) = (self.ahead(from), other.ahead(to));
            Bend { from, to, curve: [start, on(start, first, long), on(goal, last, -long), goal] }
        };
        let is_ahead = (bend.from - along) * self.towards > 0.0;
        (is_ahead && other.goes_on(bend.to) && other.end(bend.to).1 > LEFT).then_some(bend)
    }

    /// The place a little behind a car, where its way through a bend starts.
    fn behind(&self, along: f32) -> f32 {
        let (first, last) = (self.points[0].1, self.points[self.points.len() - 1].1);
        (along - self.towards * BEHIND).clamp(first, last)
    }

    /// Whether the other lane leads over this place again after the bend.
    fn is_met_again(&self, along: f32, bend: &Bend, other: &Self) -> bool {
        [self.behind(along), along].into_iter().any(|here| {
            let (there, far) = other.locate(self.at(here));
            far < 1.0 && (there - bend.to) * other.towards > 0.0
        })
    }

    /// The way of a car from here through a bend, and on along the other lane.
    fn through(&self, along: f32, bend: &Bend, other: &Self) -> Option<Self> {
        let start = self.behind(along);
        let last = if other.towards > 0.0 { other.points.last()? } else { other.points.first()? };
        let [one, two, three, four] = bend.curve;
        let mut points = self.between(start, bend.from);
        points.extend((1..PIECES).map(|piece| {
            let share = f32::from(piece) / f32::from(PIECES);
            let left = 1.0 - share;
            let parts = [
                left * left * left,
                3.0 * left * left * share,
                3.0 * left * share * share,
                share * share * share,
            ];
            let mix = |of: fn(Point) -> f32| {
                [one, two, three, four].into_iter().zip(parts).map(|(it, part)| of(it) * part).sum()
            };
            (mix(|it| it.0), mix(|it| it.1))
        }));
        let joins = points.len();
        points.extend(other.between(bend.to, last.1));
        let mut far = 0.0;
        let mut before = points[0];
        let points: Vec<_> = points
            .into_iter()
            .map(|at| {
                far += away(before, at);
                before = at;
                (at, far)
            })
            .collect();
        let (enters, leaves) = ((bend.from - start).abs(), points.get(joins)?.1);
        let end = leaves + other.end(bend.to).1;
        let both = |own: &[Part], its: &[Part]| -> Vec<Part> {
            let its = between(its, bend.to, last.1).map(|(one, two)| (one + leaves, two + leaves));
            between(own, start, bend.from).chain(its).collect()
        };
        let mut bends = both(&self.bends, &other.bends);
        bends.push((enters, leaves));
        Some(Self {
            towards: 1.0,
            main: both(&self.main, &other.main).into(),
            points: points.into(),
            ends: (0.0, end),
            bends: bends.into(),
        })
    }
}

/// The way on for a car that comes to the end of its lane: into another large road that starts, ends or
/// passes there, or around to come back. `None` while the end is still far.
#[must_use]
pub fn turns(lanes: &[Lane], lane: &Lane, along: f32, rng: &mut Rng) -> Option<Lane> {
    if lane.end(along).1 > DECIDES {
        return None;
    }
    let ways = lanes.iter().filter_map(|it| Some((it, lane.bend_into(along, it)?)));
    let comes = lane.ahead(lane.end(along).0);
    let (back, on): (Vec<_>, Vec<_>) =
        ways.partition(|(it, bend)| dot(comes, it.ahead(bend.to)) < -0.7);
    // Around a few houses, the other lane may soon lead back to here. A way with the same place twice would
    // confuse the car, so it decides a little later.
    let mut ways = if on.is_empty() { back } else { on };
    ways.retain(|(it, bend)| !lane.is_met_again(along, bend, it));
    let (other, bend) = rng.choice(ways)?;
    lane.through(along, &bend, other)
}
