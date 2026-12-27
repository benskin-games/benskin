//! A street, and places along it and across it.

use fastrand::Rng;

use super::{
    Building, BuildingKind, HALF_WIDTH, Life, Lot, Object, ObjectKind, PARKED, Vehicle,
    VehicleKind, track::Stops,
};
use crate::country::Laid;

/// From the middle of a street to a power pole.
pub(crate) const POLE_ASIDE: f32 = 6.6;
/// From one power pole to the next.
const POLE_SPACING: f32 = 38.0;
/// From one plant of a planted row to the next.
const ROW_SPACING: f32 = 9.0;
/// How far from a street plants grow.
const PLANTS_UP_TO: f32 = 26.0;
/// Half the width of the lots on the two sides of the main street, from its middle.
pub(crate) const MAIN_SETBACK: f32 = 11.5;
/// The same for the smaller streets.
pub(super) const SETBACK: f32 = 8.0;
/// The same for the lanes of craftsmen, the narrowest ones: just behind the power poles.
const LANE_SETBACK: f32 = 7.2;

/// Half the width of a path, in metres.
pub const HALF_PATH: f32 = 0.5;
/// From the middle of a path through the forest to what grows beside it, without its own room.
const PATH_SETBACK: f32 = 1.4;
/// From the edge of a boardwalk to the houses beside it: people sit and trade there.
const PORCH: f32 = 1.7;
/// How far from such a path the plants of the map stand. Behind them, [`forest`](crate::forest)
/// says what grows.
const FOREST_PLANTS_UP_TO: f32 = 9.0;

/// A straight street, or one straight part of a lane that bends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Street {
    /// What people call it, once the team has chosen a made-up name. It is the same in every
    /// language.
    pub name: Option<&'static str>,
    /// Where it starts.
    pub from: (f32, f32),
    /// Where it ends.
    pub to: (f32, f32),
    /// The state of its road: 0 is bare earth with deep ruts, 1 is smooth asphalt.
    pub quality: f32,
    /// Whether paving stones cover its road, from side to side.
    pub paving: bool,
    /// Whether the other streets give way to it: its road goes on through each crossroads.
    pub main: bool,
    /// Whether it is a part of the road from one town to the next, which the state keeps smooth. Its
    /// `quality` still says what a way over it costs.
    pub highway: bool,
    /// From its middle to the edge of its road, in metres: [`HALF_WIDTH`], or less for a path.
    pub half_width: f32,
    /// Who lives and works there.
    pub life: Life,
    /// The parts of one lane have the same number, and no other street has it.
    pub lane: u16,
    /// How many metres of its lane come before it.
    pub before: f32,
    /// From its start to its end, with the length 1.
    pub(super) ahead: (f32, f32),
    /// Where its road wears out and stops, if it does.
    pub(super) stops: Option<Stops>,
    length: f32,
}

/// Where something is, as a rider on a street sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OnStreet {
    /// Distance from the middle of the street. It is positive on the right of a rider who goes from
    /// its start to its end.
    pub across: f32,
    /// How far it is from the start of the street, in metres.
    pub along: f32,
    /// How far before the start or after the end of the street: 0 between them.
    pub beyond: f32,
}

/// A place this close to the middle of a street is on it, in metres. No machine places a crossing of
/// two slanted streets exactly.
pub(super) const ON_IT: f32 = 0.05;

impl Street {
    /// The same street on another map, on which its own lies like this. It is no main street there.
    pub(super) fn laid(self, laid: Laid) -> Self {
        let (from, to) = (laid.out(self.from), laid.out(self.to));
        Self { from, to, ahead: laid.turned(self.ahead), main: false, ..self }
    }

    /// A street that is a lane of its own.
    #[must_use]
    pub fn new(from: (f32, f32), to: (f32, f32), quality: f32, life: Life) -> Self {
        let (x, z) = (to.0 - from.0, to.1 - from.1);
        let length = x.hypot(z);
        let ahead = if length > 0.0 { (x / length, z / length) } else { (1.0, 0.0) };
        Self {
            name: None,
            from,
            to,
            quality,
            paving: false,
            main: false,
            highway: false,
            half_width: HALF_WIDTH,
            life,
            lane: 0,
            before: 0.0,
            ahead,
            stops: None,
            length,
        }
    }

    /// The same street, to which the others give way.
    #[must_use]
    pub fn main(self) -> Self {
        Self { main: true, ..self }
    }

    /// The same street, with a road of paving stones.
    #[must_use]
    pub fn paved(self) -> Self {
        Self { paving: true, ..self }
    }

    /// The same street as a path that feet and single wheels made: one metre of bare earth.
    #[must_use]
    pub fn path(self) -> Self {
        Self { half_width: HALF_PATH, ..self }
    }

    /// Whether it is a path, too narrow for a car.
    #[must_use]
    pub fn is_path(&self) -> bool {
        self.half_width < HALF_WIDTH
    }

    /// The same street between two other places.
    pub(crate) fn between(self, from: (f32, f32), to: (f32, f32)) -> Self {
        let Self { ahead, length, .. } = Self::new(from, to, self.quality, self.life);
        Self { from, to, ahead, length, ..self }
    }

    /// The same street as a part of a lane, after this many metres of it.
    pub(crate) fn part_of(self, lane: u16, before: f32) -> Self {
        Self { lane, before, ..self }
    }

    /// The same street from its end to its start.
    pub(crate) fn turned(self) -> Self {
        let (x, z) = self.ahead;
        let stops = self.stops.map(Stops::turned);
        Self { from: self.to, to: self.from, ahead: (-x, -z), stops, ..self }
    }

    /// The direction from its start to its end, with the length 1.
    #[must_use]
    pub fn ahead(&self) -> (f32, f32) {
        self.ahead
    }

    /// Where `x`, `z` is on this street.
    #[must_use]
    pub fn locate(&self, x: f32, z: f32) -> OnStreet {
        let (dx, dz) = (x - self.from.0, z - self.from.1);
        let along = dx * self.ahead.0 + dz * self.ahead.1;
        let across = dz * self.ahead.0 - dx * self.ahead.1;
        OnStreet { across, along, beyond: (-along).max(along - self.length).max(0.0) }
    }

    /// The place this far from its start, and this far from its middle: the other way around from
    /// [`Self::locate`].
    #[must_use]
    pub fn point(&self, along: f32, across: f32) -> (f32, f32) {
        let (x, z) = self.ahead;
        (self.from.0 + along * x - across * z, self.from.1 + along * z + across * x)
    }

    /// The place in the middle of its road that is nearest to `x`, `z`.
    #[must_use]
    pub fn nearest(&self, x: f32, z: f32) -> (f32, f32) {
        self.point(self.locate(x, z).along.clamp(0.0, self.length), 0.0)
    }

    /// Whether the middle of its road goes through this place.
    #[must_use]
    pub fn passes(&self, (x, z): (f32, f32)) -> bool {
        let place = self.locate(x, z);
        place.across.abs() < ON_IT && place.beyond < ON_IT
    }

    /// Whether street lamps stand along it. The others are dark at night.
    #[must_use]
    pub fn has_lamps(&self) -> bool {
        matches!(
            self.life,
            Life::Axis | Life::Avenue | Life::Estate | Life::Campus | Life::Ministries
        ) || (self.main && self.life == Life::Homes)
    }

    /// Its length.
    #[must_use]
    pub fn length(&self) -> f32 {
        self.length
    }

    /// The ground up to `half_width` from its middle.
    #[must_use]
    pub fn area(&self, half_width: f32) -> Lot {
        Lot::around(self.point(self.length / 2.0, 0.0), (self.length / 2.0, half_width), self.ahead)
    }

    /// From its middle to the lots beside it.
    pub(crate) fn setback(&self) -> f32 {
        match self.life {
            Life::Forest => PATH_SETBACK,
            Life::Stilts => self.half_width + PORCH,
            _ if self.main => MAIN_SETBACK,
            Life::Crafts => LANE_SETBACK,
            _ => SETBACK,
        }
    }

    /// The point `along` metres from its start and `across` metres from its middle, on this side.
    pub(crate) fn place(&self, side: f32, along: f32, across: f32) -> (f32, f32) {
        self.point(along, side * across)
    }

    /// The same object, this far along the street.
    pub(super) fn moved(&self, object: &Object, along: f32) -> Object {
        let ((x, z), (ahead_x, ahead_z)) = (object.at, self.ahead);
        Object { at: (x + along * ahead_x, z + along * ahead_z), ..*object }
    }

    /// From this side towards its middle.
    pub(crate) fn towards(&self, side: f32) -> (f32, f32) {
        (side * self.ahead.1, -side * self.ahead.0)
    }

    /// The ground of this width and depth that starts `from` metres from its middle.
    pub(super) fn lot(&self, side: f32, along: f32, from: f32, (width, depth): (f32, f32)) -> Lot {
        let half = (width / 2.0, depth / 2.0);
        Lot::around(self.place(side, along, from + half.1), half, self.ahead)
    }

    pub(crate) fn building(
        &self,
        kind: BuildingKind,
        side: f32,
        along: f32,
        from: f32,
        variant: u8,
    ) -> Building {
        let (width, depth, height) = kind.size();
        let area = self.lot(side, along, from, (width, depth));
        Building { kind, area, height, towards: self.towards(side), variant }
    }

    /// A vehicle beside the road. The traffic keeps to the right.
    pub(crate) fn vehicle(
        &self,
        kind: VehicleKind,
        side: f32,
        along: f32,
        keeps_right: bool,
    ) -> Vehicle {
        let (length, width, _) = kind.size();
        let middle = if self.main { PARKED.0 } else { PARKED.1 };
        // A wide one stands further from a small street, off its asphalt. A tyre of the wide trucks of the
        // quarry would hang over the uneven edge closer to it.
        let free = if self.life == Life::Quarry { 0.4 } else { 0.1 };
        let near = (middle - width / 2.0).max(HALF_WIDTH + free);
        let area = self.lot(side, along, near, (length, width));
        let way = if keeps_right { side } else { -side };
        let towards = (way * self.ahead.0, way * self.ahead.1);
        Vehicle { kind, area, towards, variant: 0 }
    }

    /// Whether power poles stand along it, on its right side. The cables of the heavy axis and of the
    /// housing estate are under the ground, and no cable reaches a village with only paths.
    #[must_use]
    pub fn has_poles(&self) -> bool {
        !matches!(self.life, Life::Axis | Life::Estate) && !self.is_path()
    }

    /// Power poles on one side of most streets. In a street of traders, some lamps are left on the
    /// other side, broken.
    pub(super) fn poles(&self) -> Vec<Object> {
        let mut objects = Vec::new();
        let mut add = |kind, side: f32, along: f32, across: f32| {
            let at = self.place(side, along, across);
            objects.push(Object { kind, at, towards: self.towards(side) });
        };
        if self.has_poles() {
            for (number, along) in self.each(POLE_SPACING) {
                add(ObjectKind::PowerPole, 1.0, along, POLE_ASIDE);
                if self.life == Life::Trade && number % 2 == 1 {
                    add(ObjectKind::BrokenLamp, -1.0, along, POLE_ASIDE);
                }
            }
        }
        objects
    }

    /// The places along it that are this far from each other. They go on around the bends of its lane.
    pub(crate) fn each(&self, spacing: f32) -> impl Iterator<Item = (u16, f32)> {
        let first = (self.before / spacing - 0.5).ceil().max(0.0) as u16;
        let along = move |number| (number, (f32::from(number) + 0.5) * spacing - self.before);
        (first..).map(along).take_while(|(_, along)| *along <= self.length())
    }

    /// The row of palms and round bushes that gardeners planted along each side of it.
    fn row(&self) -> Vec<Object> {
        let kinds = [ObjectKind::Palm, ObjectKind::Bush];
        let row = (1..(self.length() / ROW_SPACING) as u16).zip(kinds.into_iter().cycle());
        let sides = [-1.0, 1.0].into_iter();
        let both = |(step, kind): (u16, ObjectKind)| {
            let along = f32::from(step) * ROW_SPACING;
            sides.clone().map(move |side| (side, along, kind))
        };
        let planted = row.flat_map(both).map(|(side, along, kind)| Object {
            kind,
            at: self.place(side, along, self.setback() + kind.room() + 0.1),
            towards: self.ahead,
        });
        planted.collect()
    }

    /// What grows on both sides of it. Some of it has no room and never gets there.
    pub(super) fn plants(&self, rng: &mut Rng) -> Vec<Object> {
        if self.life.is_tended() {
            return self.row();
        }
        let mut plants = Vec::new();
        let is_forest = self.life == Life::Forest;
        let up_to = if is_forest { FOREST_PLANTS_UP_TO } else { PLANTS_UP_TO };
        for side in [-1.0, 1.0] {
            let mut along = 0.0;
            while along < self.length() {
                let near = self.setback() + 1.0;
                let across = near + (up_to - near) * rng.f32();
                let turn = std::f32::consts::TAU * rng.f32();
                let kind = self.life.plant(rng);
                let at = self.place(side, along, across);
                if rng.f32() < self.life.greenery() {
                    plants.push(Object { kind, at, towards: (turn.cos(), turn.sin()) });
                }
                let next = 5.0 + 8.0 * rng.f32();
                along += if is_forest { next / 2.0 } else { next };
            }
        }
        plants
    }

    /// Where it meets another street, if it does. Two streets that only follow each other meet too.
    pub(crate) fn meets(&self, other: &Self) -> Option<(f32, f32)> {
        // An end is a more exact place than where two lines cross.
        let ends = [other.from, other.to].into_iter().filter(|end| self.passes(*end));
        let mut ends =
            ends.chain([self.from, self.to].into_iter().filter(|end| other.passes(*end)));
        if let Some(end) = ends.next() {
            return Some(end);
        }
        let ((x, z), (other_x, other_z)) = (self.ahead, other.ahead);
        let turn = x * other_z - z * other_x;
        if turn.abs() < 1e-3 {
            return None;
        }
        let (dx, dz) = (other.from.0 - self.from.0, other.from.1 - self.from.1);
        let (along, there) = ((dx * other_z - dz * other_x) / turn, (dx * z - dz * x) / turn);
        let meets = (0.0..=self.length).contains(&along) && (0.0..=other.length).contains(&there);
        meets.then(|| self.point(along, 0.0))
    }

    /// In how many directions a rider at this place can go along it.
    pub(super) fn arms(&self, at: (f32, f32)) -> u8 {
        if !self.passes(at) {
            return 0;
        }
        let is_end = [self.from, self.to].iter().any(|end| apart(*end, at) < ON_IT);
        if is_end { 1 } else { 2 }
    }
}

/// How far two places are from each other.
pub(super) fn apart(one: (f32, f32), other: (f32, f32)) -> f32 {
    (one.0 - other.0).hypot(one.1 - other.1)
}
