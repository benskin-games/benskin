//! People who are out together, or someone alone: where they go, what they do there, and how they
//! keep out of the way of others.

use fastrand::Rng;

use super::{
    Haunt, HauntKind, Haunts, Place, Walker, haunts::stand_at, length, minus, people::together,
};
use crate::way_home::{End, Stroll, Ways};

/// How far they go from one place to the next, at least and at most, in metres.
const STROLLS: (f32, f32) = (9.0, 42.0);
/// How far away the door may be that they come from or go to, in metres.
const DOOR: f32 = 32.0;
/// How often they go home rather than to another place.
const GOES_HOME: f32 = 0.3;
/// Out of this many places that chance offers, they take the one that suits them best.
const OFFERS: usize = 5;
/// Where no way leads on, they stay this much longer, in seconds.
const STAYS_ON: f32 = 3.0;
/// How long they stand, at least and at most, in seconds: who buys, who talks, who is alone.
const BUYS: (f32, f32) = (8.0, 24.0);
const TALKS: (f32, f32) = (15.0, 60.0);
const RESTS: (f32, f32) = (4.0, 18.0);
/// Two who walk side by side are each this far from the middle of their way, in metres.
const SIDE: f32 = 0.38;
/// Whoever walks behind someone is this far behind, in metres.
const BEHIND: f32 = 0.95;
/// Nearer than this to a door, they walk one after the other, in metres.
const ONE_BY_ONE: f32 = 2.0;
/// The least room between two people, from middle to middle, in metres.
const ROOM: f32 = 0.62;
/// How far ahead they look for whoever is in the way, and where they pass, in metres.
const LOOKS: [f32; 2] = [0.7, 1.4];
const PASSES: [f32; 7] = [0.0, 0.7, -0.7, 1.3, -1.3, 1.9, -1.9];
/// How fast they move aside, in metres per second.
const ASIDE: f32 = 0.9;
/// Those who fell behind hurry by this much.
const HURRIES: f32 = 1.4;
/// The others wait for whoever is this far behind, in metres.
const WAITS_FOR: f32 = 1.3;
/// This far before a road, they look whether it is free, in metres.
const KERB: f32 = 0.9;
/// A vehicle comes too near to someone who crosses, from this far beside its way, in metres.
const IN_THE_WAY: f32 = 3.0;
/// A crossing takes no longer than this in their mind, in seconds.
const CROSSES_IN: f32 = 8.0;
/// They jump aside when a vehicle would reach them in this time, in seconds.
const JUMPS: f32 = 1.4;
/// The room they want between a vehicle and them, in metres.
const CLEAR: f32 = 0.6;
/// How fast they jump, in metres per second, and how long they stay away, in seconds.
const RUNS: f32 = 4.4;
const STAYS_AWAY: f32 = 0.6;
/// Slower than this, a vehicle frightens nobody, in metres per second.
const CREEPS: f32 = 1.2;

/// A bike or a car that moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vehicle {
    /// Its middle.
    pub at: Place,
    /// In metres per second.
    pub velocity: Place,
    /// Half its width, in metres.
    pub half_width: f32,
}

/// What a company sees around it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Seen<'a> {
    /// Everything on wheels that is near.
    pub vehicles: &'a [Vehicle],
    /// Everyone on foot, with the number of their company.
    pub others: &'a [(u32, Place)],
}

/// What they do now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Does {
    /// They want to go on: see [`think`](Company::think).
    Thinks,
    /// On the way.
    Walks,
    /// They stand there, for this much longer.
    Stands(HauntKind, f32),
    /// Behind a door.
    IsHome,
}

/// One of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Member {
    /// Who it is.
    pub who: Walker,
    /// Another number is someone else.
    pub number: u8,
    /// Where they are.
    pub at: Place,
    /// Which way they look.
    pub towards: Place,
    /// A vehicle frightened them, and they stay at this place for so long still.
    refuge: Option<(Place, f32)>,
}

/// People who are out together.
#[derive(Debug, Clone)]
pub struct Company {
    number: u32,
    members: Vec<Member>,
    does: Does,
    /// The place where they stand, or that they go to, and which way one alone looks there.
    stand: (Place, Place),
    kind: HauntKind,
    way: Option<Stroll>,
    /// How far along the way they are, in metres.
    gone: f32,
    /// How far they walk to the right of the way, in metres.
    aside: f32,
    is_going_home: bool,
    dice: Rng,
}

impl Company {
    /// People who are already at this place. `None` when it is taken, or something stands there.
    #[must_use]
    pub fn at(
        (number, seed): (u32, u64),
        haunt: &Haunt,
        hour: f32,
        ways: &Ways,
        taken: &[Place],
    ) -> Option<Self> {
        let place = stand_at(haunt, ways, taken)?;
        let mut company = Self::new(number, seed, haunt, hour, place);
        // Half of them are about to leave.
        let stays = company.stays();
        let left = if company.dice.bool() { 0.0 } else { stays * company.dice.f32() };
        company.does = Does::Stands(haunt.kind, left);
        for at in 0..company.members.len() {
            let (there, towards) = company.in_the_circle(at);
            (company.members[at].at, company.members[at].towards) = (there, towards);
        }
        Some(company)
    }

    /// People who come out of the nearest door, to go to this place.
    #[must_use]
    pub fn from_a_door(
        (number, seed): (u32, u64),
        haunt: &Haunt,
        hour: f32,
        ways: &Ways,
        taken: &[Place],
    ) -> Option<Self> {
        let place = stand_at(haunt, ways, taken)?;
        let door = ways.doors_near(place, DOOR).into_iter().next()?;
        let way = ways.stroll(End::Door(door), End::At(place))?;
        let mut company = Self::new(number, seed, haunt, hour, way.at(0.0).0);
        company.stand.0 = place;
        company.sets_out(way);
        Some(company)
    }

    fn new(number: u32, seed: u64, haunt: &Haunt, hour: f32, at: Place) -> Self {
        let mut dice = Rng::with_seed(seed);
        let someone = |who| (who, dice.u8(..));
        let who: Vec<_> = {
            let people = together(&mut Rng::with_seed(seed ^ 0x4B0), hour);
            people.into_iter().map(someone).collect()
        };
        let member =
            |(who, number)| Member { who, number, at, towards: haunt.towards, refuge: None };
        Self {
            number,
            members: who.into_iter().map(member).collect(),
            does: Does::Thinks,
            stand: (at, haunt.towards),
            kind: haunt.kind,
            way: None,
            gone: 0.0,
            aside: 0.0,
            is_going_home: false,
            dice,
        }
    }

    /// Its number. No other company has it, and it is never 0.
    #[must_use]
    pub fn number(&self) -> u32 {
        self.number
    }

    /// Everyone of this company.
    #[must_use]
    pub fn members(&self) -> &[Member] {
        &self.members
    }

    /// What they do.
    #[must_use]
    pub fn does(&self) -> Does {
        self.does
    }

    /// Where they stand, or where they go.
    #[must_use]
    pub fn goal(&self) -> Place {
        self.stand.0
    }

    /// They go into the next door instead of anywhere else.
    pub fn go_home(&mut self) {
        self.is_going_home = true;
    }

    /// Whether they shall [`think`](Self::think).
    #[must_use]
    pub fn wants_to_go(&self) -> bool {
        self.does == Does::Thinks
    }

    /// They choose where they go next. This takes time, so let one company think in each step.
    /// `taken` are the places where others stand or go.
    pub fn think(&mut self, haunts: &Haunts, ways: &Ways, taken: &[Place]) {
        let from = self.stand.0;
        let way = if self.is_going_home || self.dice.f32() < GOES_HOME {
            let doors = ways.doors_near(from, DOOR);
            let door = doors.get(self.dice.usize(..doors.len().clamp(1, 3))).copied();
            door.and_then(|door| ways.stroll(End::At(from), End::Door(door)))
        } else {
            self.next_place(haunts, ways, taken).and_then(|(haunt, place)| {
                let way = ways.stroll(End::At(from), End::At(place))?;
                self.stand = (place, haunt.towards);
                self.kind = haunt.kind;
                Some(way)
            })
        };
        match way {
            Some(way) => self.sets_out(way),
            None => self.does = Does::Stands(HauntKind::Roadside, STAYS_ON),
        }
    }

    fn next_place(
        &mut self,
        haunts: &Haunts,
        ways: &Ways,
        taken: &[Place],
    ) -> Option<(Haunt, Place)> {
        let (least, most) = STROLLS;
        let near: Vec<usize> = haunts.around(self.stand.0, least, most).collect();
        let offers: Vec<Haunt> = (0..OFFERS)
            .filter_map(|_| self.dice.choice(&near).map(|&number| haunts.all()[number]))
            .collect();
        // People go where others are, and to the shops.
        let draws = |it: &Haunt| it.crowd + if it.kind == HauntKind::Counter { 0.5 } else { 0.0 };
        let best = offers.into_iter().max_by(|one, other| draws(one).total_cmp(&draws(other)))?;
        Some((best, stand_at(&best, ways, taken)?))
    }

    fn sets_out(&mut self, way: Stroll) {
        self.way = Some(way);
        (self.gone, self.aside, self.does) = (0.0, 0.0, Does::Walks);
    }

    fn stays(&mut self) -> f32 {
        let (least, most) = match self.kind {
            HauntKind::Counter => BUYS,
            HauntKind::Roadside if self.members.len() > 1 => TALKS,
            HauntKind::Roadside => RESTS,
        };
        least + (most - least) * self.dice.f32()
    }

    /// They go on for some seconds. `hurry` is their pace as a share of the usual one: 0 for people
    /// who stand still with fright, more than 1 for those who run.
    pub fn step(&mut self, seconds: f32, hurry: f32, seen: Seen) {
        for member in &mut self.members {
            member.watch_out(seconds, seen.vehicles, self.way.as_ref());
        }
        match self.does {
            Does::Walks => self.walk(seconds, hurry, seen),
            Does::Stands(kind, left) if left > seconds => {
                self.does = Does::Stands(kind, left - seconds);
            }
            Does::Stands(..) => self.does = Does::Thinks,
            Does::Thinks | Does::IsHome => {}
        }
        for at in 0..self.members.len() {
            let (place, towards) = self.wanted(at);
            self.members[at].follow(place, towards, seconds, hurry);
        }
    }

    /// The slowest of them sets the pace.
    fn pace(&self) -> f32 {
        self.members.iter().map(|it| it.who.pace()).fold(f32::MAX, f32::min)
    }

    fn walk(&mut self, seconds: f32, hurry: f32, seen: Seen) {
        let furthest = (0..self.members.len())
            .map(|at| length(minus(self.wanted(at).0, self.members[at].at)))
            .fold(0.0, f32::max);
        let (number, gone, pace, aside) = (self.number, self.gone, self.pace(), self.aside);
        let Some(way) = &self.way else {
            self.does = Does::Thinks;
            return;
        };
        let wanted = passes(way, gone, aside, number, seen.others);
        self.aside += (wanted - aside).clamp(-ASIDE * seconds, ASIDE * seconds);
        let waits = furthest > WAITS_FOR || !may_cross(way, gone, pace, seen.vehicles);
        if !waits {
            self.gone += pace * hurry * seconds;
        }
        let last = if self.goes_into_a_door() { BEHIND * self.members.len() as f32 } else { 0.0 };
        if self.gone >= way.length() + last {
            self.does = if self.goes_into_a_door() {
                Does::IsHome
            } else {
                Does::Stands(self.kind, self.stays())
            };
        }
    }

    fn goes_into_a_door(&self) -> bool {
        self.way.as_ref().is_some_and(|way| way.from_a_door(way.length()) <= 0.0)
    }

    /// Where this member wants to be now, and which way they look there.
    fn wanted(&self, at: usize) -> (Place, Place) {
        match (&self.way, self.does) {
            (Some(way), Does::Walks) => {
                // In front of a door they line up.
                let line = 1.0 - (way.from_a_door(self.gone) / ONE_BY_ONE).min(1.0);
                let (side, behind) = match (self.members.len(), at) {
                    (1, _) => (0.0, 0.0),
                    (_, 0) => (-SIDE, 0.0),
                    (_, 1) => (SIDE, BEHIND * line),
                    _ => (0.0, BEHIND * (1.0 + line)),
                };
                let (place, (x, z)) = way.at((self.gone - behind).max(0.0));
                let right = side * (1.0 - line) + self.aside * (1.0 - line);
                ((place.0 - z * right, place.1 + x * right), (x, z))
            }
            _ => self.in_the_circle(at),
        }
    }

    /// People who talk stand in a circle and look at each other.
    fn in_the_circle(&self, at: usize) -> (Place, Place) {
        let (middle, towards) = self.stand;
        let count = self.members.len();
        if count == 1 {
            return (middle, towards);
        }
        let turn = std::f32::consts::TAU * at as f32 / count as f32;
        let (sin, cos) = turn.sin_cos();
        // The first two stand across the way that one alone would look, so both face the street.
        let out = (-towards.1 * cos - towards.0 * sin, towards.0 * cos - towards.1 * sin);
        let radius = if count == 2 { 0.48 } else { 0.55 };
        let place = (middle.0 + out.0 * radius, middle.1 + out.1 * radius);
        let looks = if matches!(self.does, Does::Stands(HauntKind::Counter, _)) {
            towards
        } else {
            (-out.0, -out.1)
        };
        (place, looks)
    }
}

/// How far to the right of the way they pass whoever is ahead.
fn passes(way: &Stroll, gone: f32, aside: f32, number: u32, others: &[(u32, Place)]) -> f32 {
    if way.from_a_door(gone) < ONE_BY_ONE {
        return 0.0;
    }
    let (here, _) = way.at(gone);
    let near: Vec<Place> = others
        .iter()
        .filter(|it| it.0 != number && length(minus(it.1, here)) < 4.0)
        .map(|it| it.1)
        .collect();
    let is_good = |right: f32| {
        LOOKS.iter().all(|ahead| {
            let (at, (x, z)) = way.at(gone + ahead);
            let place = (at.0 - z * right, at.1 + x * right);
            near.iter().all(|other| length(minus(*other, place)) >= ROOM)
                && (right == 0.0 || way.is_free(place))
        })
    };
    // Whoever is already aside stays there until the way itself is free.
    let mut tries = PASSES.to_vec();
    tries.sort_by(|one, other| {
        let effort = |it: f32| if it == 0.0 { 0.0 } else { (it - aside).abs() + 0.1 };
        effort(*one).total_cmp(&effort(*other))
    });
    tries.into_iter().find(|it| is_good(*it)).unwrap_or(0.0)
}

/// Whether they may step on the next road, or are not in front of one.
fn may_cross(way: &Stroll, gone: f32, pace: f32, vehicles: &[Vehicle]) -> bool {
    let Some((from, to)) = way.next_road(gone) else { return true };
    if gone >= from || from - gone > KERB {
        return true;
    }
    let (middle, _) = way.at(f32::midpoint(from, to));
    let seconds = ((to - gone) / pace + 1.0).min(CROSSES_IN);
    let half = (to - from) / 2.0;
    !vehicles.iter().any(|it| it.reaches(middle, seconds, IN_THE_WAY.max(half.min(5.0))))
}

impl Vehicle {
    fn speed(&self) -> f32 {
        length(self.velocity)
    }

    /// How far a place is ahead of it, and how far to the right of its way.
    fn sees(&self, at: Place) -> (f32, f32) {
        let speed = self.speed().max(1e-3);
        let (x, z) = (self.velocity.0 / speed, self.velocity.1 / speed);
        let to = minus(at, self.at);
        (to.0 * x + to.1 * z, to.1 * x - to.0 * z)
    }

    /// Whether it comes this near to a place in so many seconds.
    fn reaches(&self, at: Place, seconds: f32, near: f32) -> bool {
        let (ahead, right) = self.sees(at);
        let speed = self.speed();
        speed > CREEPS
            && ahead > -1.0
            && ahead < speed * seconds + 1.0
            && right.abs() < self.half_width + near
    }
}

impl Member {
    /// Whoever is in the way of a vehicle jumps to the nearer side of it.
    fn watch_out(&mut self, seconds: f32, vehicles: &[Vehicle], way: Option<&Stroll>) {
        let near = |it: &&Vehicle| it.reaches(self.at, JUMPS, CLEAR);
        let Some(comes) = vehicles.iter().find(near) else {
            self.refuge = self.refuge.map(|it| (it.0, it.1 - seconds)).filter(|it| it.1 > 0.0);
            return;
        };
        let (_, right) = comes.sees(self.at);
        let speed = comes.speed();
        let (x, z) = (comes.velocity.0 / speed, comes.velocity.1 / speed);
        let beside = |side: f32| {
            let out = side * (comes.half_width + CLEAR + 0.3) - right;
            (self.at.0 - z * out, self.at.1 + x * out)
        };
        let is_free = |at: &Place| way.is_none_or(|way| way.is_free(*at));
        let first = if right < 0.0 { -1.0 } else { 1.0 };
        let to = [first, -first].map(beside).into_iter().find(is_free);
        self.refuge = Some((to.unwrap_or(self.at), STAYS_AWAY));
    }

    fn follow(&mut self, place: Place, towards: Place, seconds: f32, hurry: f32) {
        let (goal, speed) = match self.refuge {
            Some((refuge, _)) => (refuge, RUNS),
            None => (place, self.who.pace() * hurry * HURRIES),
        };
        let way = minus(goal, self.at);
        let left = length(way);
        let step = speed * seconds;
        if left > step {
            let share = step / left;
            self.at = (self.at.0 + way.0 * share, self.at.1 + way.1 * share);
            self.towards = (way.0 / left, way.1 / left);
        } else {
            self.at = goal;
            if self.refuge.is_none() {
                self.towards = towards;
            }
        }
    }
}

#[cfg(test)]
mod tests;
