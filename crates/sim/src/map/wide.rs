//! The ground behind the gates of a map: the first few hundred metres of the next one, with the same
//! houses, trees and holes. So a rider sees where the road goes on, and can ride on there while the
//! game changes the map: both maps show the same things around the gate.

use std::sync::Arc;

use super::{Area, Building, Life, Lot, Map, Object, Pit, StreetLamp, Vehicle};
use crate::{
    clutter::{Kept, clutter},
    region::Gate,
    soil::Soils,
};

mod join;

pub use join::Join;

/// A map shows this much of the next one behind each gate, in metres.
pub const SEES: f32 = 450.0;
/// This far around a gate, no animal lives, in metres. They show up to 100 m away.
const QUIET: f32 = 130.0;
/// Someone this near to a gate, and to the end of its road, is on ground in any case, in metres.
const AT_THE_GATE: (f32, f32) = (45.0, 30.0);
/// Side of a square of the ground, in metres.
const SQUARE: f32 = 20.0;

/// A place, `x` before `z`.
type Place = (f32, f32);

/// What a map shows behind its gates.
#[derive(Debug, Clone, Default)]
pub(crate) enum Sees {
    /// Nothing: its ground ends there.
    #[default]
    Nothing,
    /// The same map with the ground behind its gates.
    More(Arc<Map>),
    /// This is that map: the one that it was made from, what is behind, and the earth of all of it.
    Behind(Arc<Map>, Vec<(Join, Arc<Map>)>, Soils),
}

impl PartialEq for Sees {
    /// What a map shows says nothing about the map itself.
    fn eq(&self, other: &Self) -> bool {
        let behind = |it: &Self| match it {
            Self::Nothing | Self::More(_) => None,
            Self::Behind(_, next, _) => {
                Some(next.iter().map(|(join, map)| (*join, map.days)).collect::<Vec<_>>())
            }
        };
        behind(self) == behind(other)
    }
}

impl Map {
    /// This map, which shows the ground of these others behind its gates.
    #[must_use]
    pub fn beside(self, others: &[Arc<Self>]) -> Self {
        let next: Vec<_> = self
            .gates
            .iter()
            .filter_map(|gate| {
                let there = others.iter().find(|it| it.region == gate.to)?;
                Some((Join::at(&self, *gate, there), Arc::clone(there)))
            })
            .collect();
        if next.is_empty() {
            return self;
        }
        let own = Arc::new(Self { sees: Sees::Nothing, ..self });
        let mut wide = Self::clone(&own);
        for (join, there) in &next {
            wide.ground.extend(ground_behind(&own, join, there));
            let streets = there.streets.iter().filter(|it| {
                let (from, to) = (it.from, it.to);
                join.shows(from) || join.shows(to)
            });
            wide.streets.extend(streets.map(|it| it.laid(join.laid)));
            // Where only small streets go on, nobody sees a road that leaves the ground.
            wide.gates.retain(|it| *it != join.gate);
            wide.gates.extend(end_of_the_road(join, there));
        }
        let squares = wide.ground.iter().flat_map(Area::squares);
        wide.waters = own.waters.and_behind(&next).on(squares);
        let soils = own.soils().and_behind(&next);
        wide.sees = Sees::Behind(Arc::clone(&own), next, soils);
        Self { sees: Sees::More(Arc::new(wide)), ..Self::clone(&own) }
    }

    /// The map to draw, and to ride on: this one, with the ground behind its gates if it shows any.
    #[must_use]
    pub fn shown(&self) -> &Self {
        if let Sees::More(wide) = &self.sees { wide } else { self }
    }

    /// The map without what is behind its gates.
    #[must_use]
    pub fn alone(&self) -> &Self {
        if let Sees::Behind(own, ..) = &self.sees { own } else { self }
    }

    /// The maps behind the gates that this one shows.
    pub fn joins(&self) -> impl Iterator<Item = &(Join, Arc<Self>)> {
        match &self.sees {
            Sees::Behind(_, next, _) => next.iter(),
            _ => [].iter(),
        }
    }

    /// The earth of a map that shows what is behind its gates.
    pub(crate) fn soils_with_those_behind(&self) -> Option<&Soils> {
        if let Sees::Behind(.., soils) = &self.sees { Some(soils) } else { None }
    }

    /// The gate that a rider at this place has behind them, on the ground of the next map, and how far
    /// away it is, in metres.
    #[must_use]
    pub fn is_over(&self, x: f32, z: f32) -> Option<(Join, f32)> {
        self.shown().joins().find_map(|(join, there)| {
            let (there_x, there_z) = join.over_there((x, z))?;
            let is_there = there.has_ground(there_x, there_z);
            is_there.then(|| (*join, join.behind((x, z))))
        })
    }

    /// The ground around each gate where no animal lives and nobody waits to cross. They belong to
    /// one map only, so a rider would see them come and go when the next map takes over.
    pub(crate) fn quiet_ground(&self) -> impl Iterator<Item = Lot> {
        self.gates.iter().map(|gate| Area::around(gate.at, (QUIET, QUIET)).into())
    }

    /// Whether a thing of this map shows at this place. Around the end of a road, some ground lies behind
    /// the border: there, the next map says what stands.
    pub(crate) fn is_own(&self, place: Place) -> bool {
        self.joins().all(|(join, _)| join.over_there(place).is_none())
    }

    /// The things of this map and of those behind its gates, out of what `all` finds on each alone.
    /// `None` for a map that shows nothing behind them.
    pub fn and_behind<T: Shown>(&self, all: impl Fn(&Self) -> Vec<T>) -> Option<Vec<T>> {
        let Sees::Behind(own, next, _) = &self.sees else { return None };
        let mut things = all(own);
        things.retain(|it| self.is_own(it.place()));
        for (join, there) in next {
            let near = all(there).into_iter().filter(|it| join.shows(it.place()));
            things.extend(near.map(|it| it.moved(join)));
        }
        Some(things)
    }
}

/// Something that shows behind a gate too.
pub trait Shown: Sized {
    /// Where it is.
    fn place(&self) -> Place;
    /// The same thing as the map on the other side of this join sees it.
    #[must_use]
    fn moved(self, join: &Join) -> Self;
}

macro_rules! shown_by_its_ground {
    ($($kind:ty),*) => {$(
        impl Shown for $kind {
            fn place(&self) -> Place {
                self.area.middle()
            }

            fn moved(self, join: &Join) -> Self {
                let towards = join.laid.turned(self.towards);
                Self { area: join.lot(&self.area), towards, ..self }
            }
        }
    )*};
}

impl Shown for Object {
    fn place(&self) -> Place {
        self.at
    }

    fn moved(self, join: &Join) -> Self {
        Self { at: join.laid.out(self.at), towards: join.laid.turned(self.towards), ..self }
    }
}

impl Shown for StreetLamp {
    fn place(&self) -> Place {
        self.at
    }

    fn moved(self, join: &Join) -> Self {
        Self { at: join.laid.out(self.at), towards: join.laid.turned(self.towards) }
    }
}

shown_by_its_ground!(Building, Vehicle, Kept);

impl Shown for Pit {
    fn place(&self) -> Place {
        self.at
    }

    fn moved(self, join: &Join) -> Self {
        Self { at: join.laid.out(self.at), ..self }
    }
}

/// What people keep beside the buildings, also behind the gates.
pub(crate) fn kept_behind(map: &Map) -> Option<Vec<Kept>> {
    map.and_behind(clutter)
}

/// The squares of the ground behind a gate, in rows.
fn ground_behind(own: &Map, join: &Join, there: &Map) -> Vec<Area> {
    // They continue the squares of this map.
    let (from_x, from_z) = own.ground.first().map_or((0.0, 0.0), |area| area.low);
    let (at_x, at_z) = join.gate.at;
    let first = |at: f32, from: f32| ((at - SEES - from) / SQUARE).floor();
    let count = (2.0 * SEES / SQUARE).ceil() as u16 + 1;
    let line = |at: f32, from: f32, step: u16| from + (first(at, from) + f32::from(step)) * SQUARE;
    let is_ground = |x: f32, z: f32| {
        let middle = (x + SQUARE / 2.0, z + SQUARE / 2.0);
        if own.has_ground(middle.0, middle.1) {
            return false;
        }
        let behind = join.behind(middle);
        let away = (middle.0 - at_x).hypot(middle.1 - at_z);
        let aside = (away * away - behind * behind).max(0.0).sqrt();
        let is_at_the_gate =
            behind.abs() < AT_THE_GATE.0 && aside < AT_THE_GATE.1 && behind > -SQUARE;
        let (there_x, there_z) = join.laid.back(middle);
        is_at_the_gate || (behind > 0.0 && away < SEES && there.has_ground(there_x, there_z))
    };
    let mut rows = Vec::new();
    for row in 0..count {
        let z = line(at_z, from_z, row);
        let mut open: Option<f32> = None;
        for column in 0..=count {
            let x = line(at_x, from_x, column);
            let is_here = column < count && is_ground(x, z);
            match open {
                None if is_here => open = Some(x),
                Some(start) if !is_here => {
                    rows.push(Area { low: (start, z), high: (x, z + SQUARE) });
                    open = None;
                }
                _ => {}
            }
        }
    }
    rows
}

/// Where the road behind a gate leaves the ground that shows.
fn end_of_the_road(join: &Join, there: &Map) -> Option<Gate> {
    let roads = there.streets.iter().filter(|it| matches!(it.life, Life::OpenRoad | Life::Avenue));
    let mut ends = roads.filter_map(|street| {
        let (from, to) = match (join.shows(street.from), join.shows(street.to)) {
            (true, false) => (street.from, street.to),
            (false, true) => (street.to, street.from),
            _ => return None,
        };
        let (before, after) = (join.laid.out(from), join.laid.out(to));
        // A part of the road starts before the gate and not behind the ground that shows.
        (join.behind(after) > SEES / 2.0).then(|| {
            let away = |(x, z): Place| (x - join.gate.at.0).hypot(z - join.gate.at.1);
            let share = ((SEES - away(before)) / (away(after) - away(before))).clamp(0.0, 1.0);
            let at = |from: f32, to: f32| from + (to - from) * share;
            Gate::new((at(before.0, after.0), at(before.1, after.1)), before, join.gate.to)
        })
    });
    ends.next()
}

/// The next map in what a map answers for each place: its ground, its groves or its grass.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Behind<T>(Vec<(Join, Arc<T>)>);

impl<T> Default for Behind<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T> Behind<T> {
    /// What `of` answers for each map behind the gates of this one.
    pub(crate) fn of(map: &Map, of: impl Fn(&Map) -> T) -> Self {
        Self(map.joins().map(|(join, there)| (*join, Arc::new(of(there)))).collect())
    }

    /// The same for places inside `area`, out of a smaller part of each.
    pub(crate) fn within(&self, area: &Area, part: impl Fn(&T, &Area) -> T) -> Self {
        let near = self
            .0
            .iter()
            .filter_map(|(join, it)| Some((*join, Arc::new(part(it, &join.part_of(area)?)))));
        Self(near.collect())
    }

    /// Who answers for this place, if it is behind a gate, and the same place there.
    pub(crate) fn at(&self, x: f32, z: f32) -> Option<(&T, Place)> {
        self.0.iter().find_map(|(join, it)| Some((&**it, join.over_there((x, z))?)))
    }

    /// Whether there is no map behind a gate.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Another answer of each map.
    pub(crate) fn each(&self, of: impl Fn(&T) -> T) -> Self {
        Self(self.0.iter().map(|(join, it)| (*join, Arc::new(of(it)))).collect())
    }

    /// The answer for a place, which changes little by little from one map to the next.
    pub(crate) fn mixed(
        &self,
        (x, z): Place,
        own: impl Fn() -> f32,
        next: impl Fn(&T, f32, f32) -> f32,
    ) -> f32 {
        let there = self.0.iter().find_map(|(join, it)| Some((it, join.there((x, z))?)));
        let Some((it, ((there_x, there_z), share))) = there else { return own() };
        let there = next(it, there_x, there_z);
        if share >= 1.0 { there } else { own() + (there - own()) * share }
    }

    /// The same for a height, in metres: each map counts them from its own zero.
    pub(crate) fn mixed_heights(
        &self,
        (x, z): Place,
        own: impl Fn() -> f32,
        next: impl Fn(&T, f32, f32) -> f32,
    ) -> f32 {
        let there = self.0.iter().find_map(|(join, it)| Some((join, it, join.there((x, z))?)));
        let Some((join, it, ((there_x, there_z), share))) = there else { return own() };
        let there = next(it, there_x, there_z) + join.rise();
        if share >= 1.0 { there } else { own() + (there - own()) * share }
    }

    /// Each map behind a gate that has a part of this area, and that part.
    pub(crate) fn parts<'a>(
        &'a self,
        area: &'a Area,
    ) -> impl Iterator<Item = (Join, &'a T, Area)> + 'a {
        self.0.iter().filter_map(|(join, it)| Some((*join, &**it, join.part_of(area)?)))
    }
}

#[cfg(test)]
mod tests;
