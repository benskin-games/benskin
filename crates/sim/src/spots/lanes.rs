//! The lanes of a map as a driver follows them, round their bends.

use std::collections::BTreeMap;

use crate::map::{Map, Street};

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
    /// Each lane of the map.
    pub(super) fn all(map: &Map) -> Vec<Self> {
        let mut lanes: BTreeMap<u16, Self> = BTreeMap::new();
        for street in &map.streets {
            lanes
                .entry(street.lane)
                .or_insert_with(|| Self { parts: Vec::new() })
                .parts
                .push(*street);
        }
        let mut lanes: Vec<_> = lanes.into_values().collect();
        for lane in &mut lanes {
            lane.parts.sort_by(|one, other| one.before.total_cmp(&other.before));
        }
        lanes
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

    /// Whether its road stays this close to the straight line between two of its places, so that
    /// who stands at one sees the other.
    pub(super) fn is_open(&self, one: f32, other: f32, aside: f32) -> bool {
        let (start, end) = (one.min(other), one.max(other));
        let line = Street::new(self.at(start).0, self.at(end).0, 0.0, self.parts[0].life);
        let bends = self.parts.iter().filter(|part| (start..end).contains(&part.before));
        bends.map(|part| line.locate(part.from.0, part.from.1)).all(|it| it.across.abs() <= aside)
    }
}
