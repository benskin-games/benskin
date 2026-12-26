//! The lanes of a map as a driver follows them, round their bends.

use std::collections::BTreeMap;

use crate::map::{Map, Street};

/// Two lanes are one road where they turn less than this from each other: a cosine.
const GOES_ON: f32 = 0.8;

/// A lane from its start to its end.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Lane {
    /// Its straight parts, one after the other.
    parts: Vec<Street>,
}

/// Somewhere on a lane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct OnLane {
    /// The number of the lane.
    pub(super) lane: usize,
    /// How far from its start, in metres.
    pub(super) along: f32,
}

impl Lane {
    /// Each lane of the map. A road that changes its number where a new quarter starts is one lane.
    pub(super) fn all(map: &Map) -> Vec<Self> {
        let mut numbered: BTreeMap<u16, Vec<Street>> = BTreeMap::new();
        for street in &map.streets {
            numbered.entry(street.lane).or_default().push(*street);
        }
        let mut lanes: Vec<Self> = Vec::new();
        for mut parts in numbered.into_values() {
            parts.sort_by(|one, other| one.before.total_cmp(&other.before));
            let mut lane = Self { parts };
            // Each end goes on in at most one other lane.
            while let Some(at) = lanes.iter().position(|it| lane.goes_on_in(it)) {
                lane = lane.joined(lanes.swap_remove(at));
            }
            lanes.push(lane);
        }
        lanes
    }

    /// The same lane from its end to its start.
    fn turned(&self) -> Self {
        let length = self.length();
        let turned = |part: &Street| {
            let before = length - part.before - part.length();
            part.turned().part_of(part.lane, before)
        };
        Self { parts: self.parts.iter().rev().map(turned).collect() }
    }

    /// Whether this lane ends where the other one starts, as one road of the same kind.
    fn leads_to(&self, other: &Self) -> bool {
        let (Some(last), Some(first)) = (self.parts.last(), other.parts.first()) else {
            return false;
        };
        let (one, two) = (last.ahead(), first.ahead());
        (last.to.0 - first.from.0).hypot(last.to.1 - first.from.1) < 0.05
            && one.0 * two.0 + one.1 * two.1 > GOES_ON
            && (last.quality - first.quality).abs() < 0.15
    }

    fn goes_on_in(&self, other: &Self) -> bool {
        let (turned, other_turned) = (self.turned(), other.turned());
        self.leads_to(other)
            || other.leads_to(self)
            || self.leads_to(&other_turned)
            || turned.leads_to(other)
    }

    /// The two lanes as one.
    fn joined(self, other: Self) -> Self {
        let [first, second] = if self.leads_to(&other) {
            [self, other]
        } else if other.leads_to(&self) {
            [other, self]
        } else if self.leads_to(&other.turned()) {
            [self, other.turned()]
        } else {
            [self.turned(), other]
        };
        let length = first.length();
        let mut parts = first.parts;
        parts.extend(second.parts.into_iter().map(|it| it.part_of(it.lane, length + it.before)));
        Self { parts }
    }

    /// Its straight parts.
    pub(super) fn parts(&self) -> &[Street] {
        &self.parts
    }

    /// Its length, in metres.
    pub(super) fn length(&self) -> f32 {
        self.parts.last().map_or(0.0, |part| part.before + part.length())
    }

    /// How far from its start this place in the middle of its road is.
    pub(super) fn along(&self, place: (f32, f32)) -> Option<f32> {
        let part = self.parts.iter().find(|part| part.passes(place))?;
        Some(part.before + part.locate(place.0, place.1).along)
    }

    /// The part that is this far from its start. Beyond an end, the first or the last one.
    fn part(&self, along: f32) -> &Street {
        let after = self.parts.partition_point(|part| part.before <= along);
        &self.parts[after.saturating_sub(1)]
    }

    /// The middle of its road this far from its start, and the direction in which it goes on. Beyond
    /// an end, it goes straight on.
    pub(super) fn at(&self, along: f32) -> ((f32, f32), (f32, f32)) {
        let part = self.part(along);
        (part.point(along - part.before, 0.0), part.ahead())
    }

    /// Which way along the lane this direction goes, from this far along it: 1 or -1.
    pub(super) fn towards(&self, along: f32, way: (f32, f32)) -> f32 {
        let ahead = self.part(along).ahead();
        (ahead.0 * way.0 + ahead.1 * way.1).signum()
    }

    /// Whether one straight part goes from one of these places to the other.
    pub(super) fn is_straight(&self, one: f32, other: f32) -> bool {
        let (start, end) = (one.min(other), one.max(other));
        self.parts.iter().any(|it| it.before <= start && end <= it.before + it.length())
    }

    /// Whether its road stays this close to the straight line between two of its places, so that
    /// who stands at one sees the other.
    pub(super) fn is_open(&self, one: f32, other: f32, aside: f32) -> bool {
        let (start, end) = (one.min(other), one.max(other));
        let line = Street::new(self.at(start).0, self.at(end).0, 0.0, self.parts[0].life);
        let bends = self.parts.iter().filter(|part| (start..end).contains(&part.before));
        bends.map(|part| line.locate(part.from.0, part.from.1)).all(|it| it.across.abs() <= aside)
    }
}
