//! People who are out together, or someone alone: where they go, what they do there, and how they
//! keep out of the way of others.

use fastrand::Rng;

use super::{
    Haunt, HauntKind, Haunts, Member, Place,
    haunts::{chair, stand_at},
    length,
    manners::{ONE_BY_ONE, Vehicle, may_cross, passes},
    minus,
    people::{guests, together},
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
/// How often they look ahead, in seconds.
const LOOKS_EVERY: f32 = 0.15;
/// How fast they move aside, in metres per second.
const ASIDE: f32 = 0.9;
/// The others wait for whoever is this far behind, in metres.
const WAITS_FOR: f32 = 1.3;
/// Whoever gets up from a table stands this far in front of it, in metres.
const GETS_UP: f32 = 1.7;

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
    /// They sit at a table, until something makes them [get up](Company::get_up).
    Sits,
    /// Behind a door.
    IsHome,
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
    /// What they saw when they last looked ahead.
    sees: Ahead,
    dice: Rng,
}

/// What is ahead of a company. It takes time to find out, so they look some times in a second.
#[derive(Debug, Clone, Copy)]
struct Ahead {
    /// How long until they look again, in seconds.
    looks_in: f32,
    /// How far to the right they shall walk, in metres.
    aside: f32,
    /// Whether two can walk side by side.
    is_wide: bool,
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
        company.does = match haunt.kind {
            HauntKind::Table => Does::Sits,
            kind => Does::Stands(kind, left),
        };
        for at in 0..company.members.len() {
            let (there, towards) = company.wanted(at);
            (company.members[at].at, company.members[at].towards) = (there, towards);
        }
        Some(company)
    }

    /// People who come out of the nearest door, to go to this place. Nobody goes to a table: its
    /// guests are there already, or not at all.
    #[must_use]
    pub fn from_a_door(
        (number, seed): (u32, u64),
        haunt: &Haunt,
        hour: f32,
        ways: &Ways,
        taken: &[Place],
    ) -> Option<Self> {
        if haunt.kind == HauntKind::Table {
            return None;
        }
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
            let mut dice = Rng::with_seed(seed ^ 0x4B0);
            let people = match haunt.kind {
                HauntKind::Table => guests(&mut dice),
                _ => together(&mut dice, hour),
            };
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
            // They do not all look in the same step.
            sees: Ahead { looks_in: LOOKS_EVERY * dice.f32(), aside: 0.0, is_wide: true },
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
        let is_a_table = |number: usize| haunts.all()[number].kind == HauntKind::Table;
        let near = haunts.around(self.stand.0, least, most);
        let near: Vec<usize> = near.filter(|it| !is_a_table(*it)).collect();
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
            HauntKind::Roadside | HauntKind::Table => RESTS,
        };
        least + (most - least) * self.dice.f32()
    }

    /// They go on for some seconds. `hurry` is their pace as a share of the usual one: 0 for people
    /// who stand still with fright, more than 1 for those who run.
    pub fn step(&mut self, seconds: f32, hurry: f32, seen: Seen) {
        let stands = self.does != Does::Walks;
        for member in &mut self.members {
            member.watch_out(seconds, seen.vehicles, self.way.as_ref(), stands);
        }
        match self.does {
            Does::Walks => self.walk(seconds, hurry, seen),
            Does::Stands(kind, left) if left > seconds => {
                self.does = Does::Stands(kind, left - seconds);
            }
            Does::Stands(..) => self.does = Does::Thinks,
            // Guests jump up from a bike that comes at them.
            Does::Sits if self.members.iter().any(|it| it.refuge.is_some()) => self.get_up(),
            Does::Thinks | Does::Sits | Does::IsHome => {}
        }
        for at in 0..self.members.len() {
            let (place, towards) = self.wanted(at);
            self.members[at].follow(place, towards, seconds, hurry);
        }
    }

    /// Whoever sits gets up, steps in front of the table, and then goes on like everyone else.
    pub fn get_up(&mut self) {
        if self.does == Does::Sits {
            let (table, (x, z)) = self.stand;
            // The street is in front of the bar.
            let front = (-z, x);
            let place = (table.0 + front.0 * GETS_UP, table.1 + front.1 * GETS_UP);
            (self.stand, self.kind) = ((place, front), HauntKind::Roadside);
            self.does = Does::Stands(HauntKind::Roadside, STAYS_ON);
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
        self.sees.looks_in -= seconds;
        if self.sees.looks_in <= 0.0 {
            let aside = passes(way, gone, aside, number, seen.others);
            self.sees = Ahead { looks_in: LOOKS_EVERY, aside, is_wide: self.is_wide(way) };
        }
        self.aside += (self.sees.aside - aside).clamp(-ASIDE * seconds, ASIDE * seconds);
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
                // In front of a door and between walls they line up.
                let near_a_door = 1.0 - (way.from_a_door(self.gone) / ONE_BY_ONE).min(1.0);
                let line =
                    if self.members.len() > 1 && !self.sees.is_wide { 1.0 } else { near_a_door };
                let (side, behind) = match (self.members.len(), at) {
                    (1, _) => (0.0, 0.0),
                    (_, 0) => (-SIDE, 0.0),
                    (_, 1) => (SIDE, BEHIND * line),
                    _ => (0.0, BEHIND * (1.0 + line)),
                };
                let (place, (x, z)) = way.at((self.gone - behind).max(0.0));
                let right = side * (1.0 - line) + self.aside * (1.0 - near_a_door);
                ((place.0 - z * right, place.1 + x * right), (x, z))
            }
            (_, Does::Sits) => chair(self.stand.0, self.stand.1, at),
            _ => self.in_the_circle(at),
        }
    }

    /// Whether two can walk side by side here and right ahead.
    fn is_wide(&self, way: &Stroll) -> bool {
        [0.0, SIDE, 2.0 * SIDE].iter().all(|ahead| {
            let (at, (x, z)) = way.at(self.gone + ahead);
            [-SIDE, SIDE].iter().all(|side| {
                let right = side * 1.3 + self.aside;
                way.is_free((at.0 - z * right, at.1 + x * right))
            })
        })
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

#[cfg(test)]
mod tests;
