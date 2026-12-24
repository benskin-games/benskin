//! Who crosses the street, and how they do it without a trap for anyone. Free of any engine.
//!
//! `across` is measured from the middle of the road and `along` from the place where a party
//! crosses. Lengths are in metres, times in seconds and speeds in metres per second.
//!
//! Three rules hold for everyone. They show it at the edge for [`NOTICE`] before they leave it.
//! Nobody steps on the road in front of a bike that could not stop. And nobody is ever hurt: a
//! person or a hen steps out of the way of a bike that does not brake.

use fastrand::Rng;

use crate::{
    map::{AROUND_A_STOP, Area, KIOSK, Lot, Map, Object, WORKSHOP},
    traffic::ROAD_HALF_WIDTH,
};

/// How long the first of a party faces the road before they step on it.
pub const NOTICE: f32 = 0.8;

/// Share of the speed of a bike that scares its client like a jolt, when someone jumps aside.
const SCARE: f32 = 0.25;
/// How long before the next scare. One party is one scare, even with three pupils.
const CALMS_DOWN: f32 = 3.0;

/// From the edge of the road to the first of those who wait.
const BESIDE_THE_ROAD: f32 = 0.8;
/// Someone this close to the road looks before they step on it.
const LOOKS_BEFORE: f32 = 0.4;

/// How long a player may take before they brake.
const REACTION: f32 = 1.0;
/// The weakest brakes of any handling, in metres per second squared.
const WEAK_BRAKES: f32 = 8.0;
/// Room left between a bike that braked and those who cross.
const SPARE: f32 = 3.0;

/// How long before a bike arrives a walker cares about it.
const LOOKS_AHEAD: f32 = 3.0;
/// How long before a bike arrives anyone jumps aside.
const JUMPS_WITHIN: f32 = 0.6;
/// How fast someone jumps aside.
const JUMPING: f32 = 4.5;
/// Room left beside a passing bike.
const ROOM: f32 = 0.35;
/// A bike slower than this stands in the way, and people walk around it.
const STANDS: f32 = 1.0;
/// How close anyone comes to a bike that stands in the way.
const KEEPS_OFF: f32 = 0.6;
/// How deep a bike must stand in the way of a herd or a cart to stop it. One that waits with its
/// front wheel against them does not.
const IN_THE_WAY: f32 = 0.15;
/// Half the room along the road that a party needs beside it.
const WAITING_ROOM: f32 = 2.5;
/// Nobody crosses this close to the middle of a crossroads: a bike that turns could not see them.
const CROSSROADS: f32 = 14.0;
/// Two parties are at least this far from each other, so that one can be read after the other.
const APART: f32 = 12.0;
/// How many places a party tries in its part of the street, and then in the rest.
const TRIES: u8 = 60;
/// Share of their pace at which people run away from an angry hen.
const FLEES: f32 = 2.6;
/// How long a hen runs, walks or stands before it changes its mind.
const CHANGES_MIND: f32 = 0.7;

/// Who crosses together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// One adult, who stops in the middle to let a bike pass.
    Walker,
    /// Three pupils in a line, the first with an arm up.
    Pupils,
    /// A ball, then the child who runs after it, then a friend.
    ChildrenAtPlay,
    /// Four zebus that do not care about bikes, and their herder.
    Herd,
    /// A hen that runs, stops and runs again, and her chicks.
    Hens,
    /// A loaded cart with the one who pushes it. Once on its way, it does not stop.
    Handcart,
}

impl Kind {
    /// Every kind.
    pub const ALL: [Self; 6] =
        [Self::Walker, Self::Pupils, Self::ChildrenAtPlay, Self::Herd, Self::Hens, Self::Handcart];

    /// Each member: who, how far behind the first, how far aside, and how much later they start.
    fn members(self) -> &'static [(Who, f32, f32, f32)] {
        match self {
            Self::Walker => &[(Who::Adult, 0.0, 0.0, 0.0)],
            Self::Pupils => &[
                (Who::LeadingPupil, 0.0, 0.0, 0.0),
                (Who::Pupil, 1.0, 0.15, 0.0),
                (Who::Pupil, 2.0, -0.1, 0.0),
            ],
            Self::ChildrenAtPlay => &[
                (Who::Ball, 0.0, 0.0, 0.0),
                (Who::Child, 1.0, 0.1, 1.0),
                (Who::Child, 1.6, -1.0, 1.8),
            ],
            Self::Herd => &[
                (Who::Zebu, 0.0, -0.9, 0.0),
                (Who::Zebu, 0.7, 0.9, 0.0),
                (Who::Zebu, 2.5, -0.8, 0.0),
                (Who::Zebu, 3.2, 1.0, 0.0),
                (Who::Herder, 4.8, 0.0, 0.0),
            ],
            Self::Hens => &[
                (Who::Hen, 0.0, 0.0, 0.0),
                (Who::Chick, 0.5, 0.2, 0.0),
                (Who::Chick, 0.7, -0.2, 0.0),
                (Who::Chick, 0.9, 0.05, 0.0),
            ],
            Self::Handcart => &[(Who::Handcart, 0.0, 0.0, 0.0)],
        }
    }

    /// Whether there are people in it whose hands are free to run.
    pub(crate) fn has_people(self) -> bool {
        matches!(self, Self::Walker | Self::Pupils | Self::ChildrenAtPlay)
    }

    /// From the middle of the road to the first who waits, to their middle.
    fn front(self) -> f32 {
        ROAD_HALF_WIDTH + BESIDE_THE_ROAD + self.longest()
    }

    /// From the first to the last.
    fn depth(self) -> f32 {
        self.members().iter().map(|&(_, behind, ..)| behind).fold(0.0, f32::max)
    }

    /// Half the length of the longest member.
    fn longest(self) -> f32 {
        self.members().iter().map(|&(who, ..)| who.half_length()).fold(0.0, f32::max)
    }

    /// The ground that a party needs when it crosses the main street at `along`: the road, and room
    /// to wait on both sides.
    #[must_use]
    pub fn ground(self, along: f32) -> Area {
        Area::around((0.0, along), (self.front() + self.depth() + self.longest(), WAITING_ROOM))
    }

    /// How long the nearest bike must need to arrive before they start.
    fn gap(self) -> f32 {
        if self == Self::Pupils { 4.0 } else { 0.0 }
    }
}

/// One of those who cross.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Who {
    /// A grown-up.
    Adult,
    /// The first pupil of the line, with an arm up.
    LeadingPupil,
    /// A pupil in uniform.
    Pupil,
    /// A child at play.
    Child,
    /// A football.
    Ball,
    /// A humped cow with long horns.
    Zebu,
    /// The one who walks behind the zebus with a stick.
    Herder,
    /// A hen.
    Hen,
    /// Her chick.
    Chick,
    /// A cart and the one who pushes it.
    Handcart,
}

impl Who {
    /// Length in the direction they go, height, and width, in metres.
    #[must_use]
    pub fn size(self) -> [f32; 3] {
        match self {
            Self::Adult | Self::Herder => [0.4, 1.7, 0.5],
            Self::LeadingPupil | Self::Pupil => [0.35, 1.4, 0.4],
            Self::Child => [0.35, 1.2, 0.4],
            Self::Ball => [0.24, 0.24, 0.24],
            // As high at the shoulder as the zebus of Cameroon, 1.3 to 1.4 m: a Goudali is a
            // little lower, and a Bororo a little higher.
            Self::Zebu => [2.3, 1.6, 0.8],
            Self::Hen => [0.4, 0.4, 0.25],
            Self::Chick => [0.16, 0.16, 0.12],
            Self::Handcart => [2.7, 1.35, 1.2],
        }
    }

    /// Whether a bike runs into them like into a wall. The others step aside.
    #[must_use]
    pub fn is_solid(self) -> bool {
        matches!(self, Self::Zebu | Self::Handcart)
    }

    /// Whether this is a person that a bike could frighten.
    #[must_use]
    pub fn is_person(self) -> bool {
        matches!(self, Self::Adult | Self::Herder | Self::LeadingPupil | Self::Pupil | Self::Child)
    }

    /// How close to the end of a vehicle, along the road, it is still in their way. Negative when
    /// it has to stand in front of them.
    pub(crate) fn stands_off(self) -> f32 {
        if self.is_solid() { -IN_THE_WAY } else { ROOM }
    }

    fn pace(self) -> f32 {
        match self {
            Self::Adult | Self::LeadingPupil | Self::Pupil => 1.4,
            Self::Child => 2.6,
            Self::Ball => 3.0,
            Self::Zebu | Self::Herder => 1.15,
            Self::Hen | Self::Chick => 1.6,
            Self::Handcart => 0.9,
        }
    }

    /// Whether they stop on the road to let a bike pass.
    fn lets_pass(self) -> bool {
        matches!(self, Self::Adult | Self::Herder)
    }

    fn half_length(self) -> f32 {
        self.size()[0] / 2.0
    }

    fn half_width(self) -> f32 {
        self.size()[2] / 2.0
    }
}

/// A bike near a party.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bike {
    /// Its middle, across the road.
    pub across: f32,
    /// Its middle, along the road.
    pub along: f32,
    /// Its speed across the road.
    pub speed_across: f32,
    /// Its speed along the road.
    pub speed_along: f32,
    /// Half its size across the road.
    pub half_width: f32,
    /// Half its size along the road.
    pub half_length: f32,
}

/// The part of the way of one member that a bike is about to take.
#[derive(Debug, Clone, Copy)]
struct Path {
    bike: usize,
    from: f32,
    to: f32,
    arrives: f32,
    leaves: f32,
}

impl Path {
    fn holds(&self, across: f32) -> bool {
        self.from < across && across < self.to
    }

    /// Whether someone who keeps this speed is in the path while the bike is there.
    fn meets(&self, across: f32, speed: f32) -> bool {
        let (one, other) = (across + speed * self.arrives, across + speed * self.leaves);
        one.min(other) < self.to && one.max(other) > self.from
    }
}

impl Bike {
    /// How far ahead of the bike a place is, along the road. Negative when it is behind.
    fn ahead(&self, along: f32) -> f32 {
        (along - self.along) * self.speed_along.signum()
    }

    /// Whether a careful player still stops before someone who steps on the road now.
    fn could_stop(&self, member: &Member) -> bool {
        let (ahead, speed) = (self.ahead(member.along), self.speed_along.abs());
        let reach = self.half_length + member.who.half_width();
        ahead < -reach
            || speed < STANDS
            || ahead - reach > speed * REACTION + speed * speed / (2.0 * WEAK_BRAKES) + SPARE
    }

    /// Where and when the bike passes the place of a member, if it keeps its speed.
    fn path(&self, bike: usize, member: &Member) -> Option<Path> {
        let speed = self.speed_along.abs();
        if speed < STANDS {
            return None;
        }
        let ahead = self.ahead(member.along);
        let reach = self.half_length + member.who.half_width();
        let (arrives, leaves) = (((ahead - reach) / speed).max(0.0), (ahead + reach) / speed);
        if leaves < 0.0 {
            return None;
        }
        let side = self.half_width + member.who.half_length() + ROOM;
        let at = |time: f32| self.across + self.speed_across * time;
        let (one, other) = (at(arrives), at(leaves));
        let (from, to) = (one.min(other) - side, one.max(other) + side);
        Some(Path { bike, from, to, arrives, leaves })
    }

    /// Whether the bike is just in front of a member who goes in this `direction`.
    fn blocks(&self, member: &Member, direction: f32) -> bool {
        let beside = (self.along - member.along).abs();
        let before = (self.across - member.across) * direction;
        let near = self.half_width + member.who.half_length() + KEEPS_OFF;
        beside < self.half_length + member.who.half_width() + member.who.stands_off()
            && (0.0..near).contains(&before)
    }
}

/// One of a party, where they are now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Member {
    /// Who it is.
    pub who: Who,
    /// Their middle, across the road.
    pub across: f32,
    /// Their middle, along the road.
    pub along: f32,
    /// Whether they moved in the last step.
    pub moves: bool,
    /// How far behind the first of the party.
    behind: f32,
    /// How far aside of the first of the party.
    aside: f32,
    /// How much later than the first of the party they start.
    later: f32,
    /// Share of their pace: a hen's until it changes its mind, and that of people who flee.
    hurry: f32,
}

impl Member {
    /// Whether any part of them is on the road.
    #[must_use]
    pub fn is_on_the_road(&self) -> bool {
        self.across.abs() - self.who.half_length() < ROAD_HALF_WIDTH
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    /// Beside the road, for this much longer.
    Rests(f32),
    /// Facing the road, for this long.
    Shows(f32),
    /// On the way, for this long.
    Crosses(f32),
}

/// Some who cross the road together, again and again, from one side to the other.
#[derive(Debug, Clone)]
pub struct Party {
    kind: Kind,
    rng: Rng,
    /// The side they come from: 1 or -1.
    side: f32,
    phase: Phase,
    members: Vec<Member>,
    since_scare: f32,
    since_thought: f32,
}

impl Party {
    /// A party from a seed. The same seed and the same bikes always give the same steps.
    #[must_use]
    pub fn new(kind: Kind, seed: u64) -> Self {
        let mut rng = Rng::with_seed(seed);
        let side = if rng.bool() { 1.0 } else { -1.0 };
        let rest = rng.f32() * 2.5;
        let members = kind.members().iter().map(|&(who, behind, aside, later)| Member {
            who,
            across: 0.0,
            along: aside,
            moves: false,
            behind,
            aside,
            later,
            hurry: 1.0,
        });
        let mut party = Self {
            kind,
            rng,
            side,
            phase: Phase::Rests(rest),
            members: members.collect(),
            since_scare: CALMS_DOWN,
            since_thought: 0.0,
        };
        let front = kind.front();
        for member in &mut party.members {
            member.across = side * (front + member.behind);
        }
        party
    }

    /// Who crosses.
    #[must_use]
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// Everyone, always in the same order.
    #[must_use]
    pub fn members(&self) -> &[Member] {
        &self.members
    }

    /// The way they look across the road, 1 or -1, once they want to cross. `None` while they rest.
    #[must_use]
    pub fn faces(&self) -> Option<f32> {
        (!matches!(self.phase, Phase::Rests(_))).then_some(-self.side)
    }

    /// An angry hen is after one of them: they all run to the other side. They still look before
    /// they step on the road.
    pub fn flee(&mut self) {
        if let Phase::Rests(_) = self.phase {
            self.phase = Phase::Rests(0.0);
        }
        self.members.iter_mut().for_each(|member| member.hurry = FLEES);
    }

    /// Lets everyone act for some `seconds`. Returns the bike that someone had to jump away from.
    pub fn step(&mut self, bikes: &[Bike], seconds: f32) -> Option<usize> {
        self.since_scare += seconds;
        self.phase = match self.phase {
            Phase::Rests(left) if left > seconds => Phase::Rests(left - seconds),
            Phase::Rests(_) => Phase::Shows(0.0),
            Phase::Shows(shown) if shown >= NOTICE && self.may_start(bikes) => Phase::Crosses(0.0),
            Phase::Shows(shown) => Phase::Shows(shown + seconds),
            Phase::Crosses(since) => Phase::Crosses(since + seconds),
        };
        self.change_minds(seconds);
        let mut scared_by = None;
        for index in 0..self.members.len() {
            let mut member = self.members[index];
            let paths: Vec<_> =
                bikes.iter().enumerate().filter_map(|(at, bike)| bike.path(at, &member)).collect();
            let imminent = paths
                .iter()
                .find(|path| path.arrives < JUMPS_WITHIN && path.holds(member.across))
                .filter(|_| !member.who.is_solid());
            let before = (member.across, member.along);
            if let Some(path) = imminent {
                let step = JUMPING * seconds;
                member.across += (free_place(&member, &paths) - member.across).clamp(-step, step);
                if member.who.is_person() && self.since_scare >= CALMS_DOWN {
                    self.since_scare = 0.0;
                    scared_by = Some(path.bike);
                }
            } else {
                self.walk(&mut member, index, bikes, &paths, seconds);
            }
            member.moves = before != (member.across, member.along);
            self.members[index] = member;
        }
        self.arrive();
        scared_by
    }

    fn may_start(&self, bikes: &[Bike]) -> bool {
        let first = &self.members[0];
        bikes.iter().enumerate().all(|(at, bike)| {
            let late = bike.path(at, first).is_none_or(|path| path.arrives > self.kind.gap());
            bike.could_stop(first) && late
        })
    }

    fn change_minds(&mut self, seconds: f32) {
        self.since_thought += seconds;
        if self.kind != Kind::Hens || self.since_thought < CHANGES_MIND {
            return;
        }
        self.since_thought = 0.0;
        // The chicks follow the hen.
        let hurry = [0.0, 1.0, 1.0, 1.8][self.rng.usize(..4)];
        self.members.iter_mut().for_each(|member| member.hurry = hurry);
    }

    /// Goes on towards the other side, unless something is in the way.
    fn walk(
        &self,
        member: &mut Member,
        index: usize,
        bikes: &[Bike],
        paths: &[Path],
        seconds: f32,
    ) {
        let pace = member.who.pace() * member.hurry;
        let step = pace * seconds;
        let direction = -self.side;
        let Phase::Crosses(since) = self.phase else {
            // Whoever had to leave their place goes back to it.
            let place = self.side * (self.kind.front() + member.behind);
            member.across += (place - member.across).clamp(-step, step);
            member.along += (member.aside - member.along).clamp(-step, step);
            return;
        };
        let end = direction * (self.kind.front() + self.kind.depth() - member.behind);
        let left = (end - member.across) * direction;
        if since < member.later || left <= 0.0 {
            return;
        }
        if let Some(bike) = bikes.iter().find(|bike| bike.blocks(member, direction)) {
            if !member.who.is_solid() && bike.speed_along.abs() < STANDS {
                let around = if bike.along > member.along { -1.0 } else { 1.0 };
                member.along += around * member.who.pace() * seconds;
            }
            return;
        }
        let to_the_road = member.across * self.side - member.who.half_length() - ROAD_HALF_WIDTH;
        let about_to_enter = (0.0..LOOKS_BEFORE).contains(&to_the_road);
        if about_to_enter && !bikes.iter().all(|bike| bike.could_stop(member)) {
            return;
        }
        let waits = member.who.lets_pass()
            && paths.iter().any(|path| {
                path.arrives < LOOKS_AHEAD
                    && path.meets(member.across, pace * direction)
                    && !path.holds(member.across)
            });
        if waits || self.follows_closely(member, index, direction) {
            return;
        }
        member.across += direction * step.min(left);
    }

    /// Whether another member is just in front.
    fn follows_closely(&self, member: &Member, index: usize, direction: f32) -> bool {
        self.members.iter().enumerate().any(|(at, other)| {
            let before = (other.across - member.across) * direction;
            let near = other.who.half_length() + member.who.half_length() + 0.1;
            let beside = other.who.half_width() + member.who.half_width();
            at != index
                && (0.0..near).contains(&before)
                && (other.along - member.along).abs() < beside
        })
    }

    /// Once everyone is on the other side, they rest there and come back later.
    fn arrive(&mut self) {
        let (front, depth) = (self.kind.front(), self.kind.depth());
        let there = self.members.iter().all(|member| {
            let end = front + depth - member.behind;
            end + member.across * self.side < 0.01
        });
        if there && matches!(self.phase, Phase::Crosses(_)) {
            self.side = -self.side;
            self.phase = Phase::Rests(4.0 + self.rng.f32() * 8.0);
            for member in &mut self.members {
                member.behind = depth - member.behind;
                member.hurry = 1.0;
            }
        }
    }
}

/// The nearest place across the road that no bike is about to take.
fn free_place(member: &Member, paths: &[Path]) -> f32 {
    let far = |place: &f32| (place - member.across).abs();
    let soon = || paths.iter().filter(|path| path.arrives < LOOKS_AHEAD);
    soon()
        .flat_map(|path| [path.from, path.to])
        .filter(|&place| !soon().any(|path| path.holds(place)))
        .min_by(|one, other| far(one).total_cmp(&far(other)))
        .unwrap_or(member.across)
}

/// The jolt that a client feels when someone jumps away from their bike, in metres per second.
#[must_use]
pub fn scare(speed: f32) -> f32 {
    SCARE * speed.abs()
}

/// Where parties cross the main street of a map: their kind and their place along it, between
/// `clear` and `half_length` from the start of the player on each side. Six parties in a row are of
/// six kinds. A party that finds no room between the houses stays at home.
#[must_use]
pub fn places(map: &Map, seed: u64, count: u8, half_length: f32, clear: f32) -> Vec<(Kind, f32)> {
    let taken = taken(map);
    let mut rng = Rng::with_seed(seed);
    let mut kinds = [Kind::ALL; 2];
    kinds.iter_mut().for_each(|kinds| rng.shuffle(kinds));
    let gap = (half_length - clear) / f32::from(count.div_ceil(2).max(1));
    let mut places: Vec<(Kind, f32)> = Vec::new();
    for number in 0..count {
        let half = usize::from(number % 2);
        let turn = number / 2;
        let kind = kinds[half][usize::from(turn) % 6];
        let side = if half == 0 { -1.0 } else { 1.0 };
        // Each party has its part of the street. If that part is full, it goes anywhere else.
        let own = (clear + gap * (f32::from(turn) + 0.1), gap * 0.8);
        let anywhere = (clear, half_length - clear);
        let place = (0..2 * TRIES)
            .map(|number| if number < TRIES { own } else { anywhere })
            .map(|(from, length)| side * (from + length * rng.f32()))
            .find(|&place| {
                let ground = kind.ground(place);
                taken.iter().all(|area| !area.overlaps(ground))
                    && places.iter().all(|(_, other)| (other - place).abs() > APART)
            });
        places.extend(place.map(|place| (kind, place)));
    }
    places
}

/// The ground of the map where nobody waits to cross, and no animal lives.
pub(crate) fn taken(map: &Map) -> Vec<Lot> {
    let mut taken: Vec<_> = map.buildings().into_iter().map(|building| building.area).collect();
    let posts = map.lamps().into_iter().map(|lamp| Area::around(lamp.at, (0.5, 0.5)));
    let objects = map.objects();
    let trunks = objects.iter().filter_map(Object::solid).map(|area| area.grown(0.3));
    let stops = [KIOSK, WORKSHOP].map(|stop| Area::around(stop, AROUND_A_STOP));
    taken.extend(map.vehicles().into_iter().map(|vehicle| vehicle.area.grown(0.3)));
    let crossings = map.crossings().into_iter();
    let crossings = crossings.map(|at| Area::around(at, (CROSSROADS, CROSSROADS)));
    taken.extend(trunks);
    taken.extend(posts.chain(stops).chain(crossings).map(Lot::from));
    taken
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        comfort::{Comfort, Mood},
        riding::TOP_SPEED,
    };

    const STEP: f32 = 1.0 / 64.0;
    const SEEDS: u64 = 40;
    const LINES: [f32; 5] = [-3.0, -1.5, 0.0, 1.5, 3.0];
    const CAREFUL: f32 = 4.2;

    fn bike(across: f32, along: f32, speed: f32) -> Bike {
        Bike {
            across,
            along,
            speed_across: 0.0,
            speed_along: speed,
            half_width: 0.3,
            half_length: 0.95,
        }
    }

    fn overlaps(bike: &Bike, member: &Member) -> bool {
        (bike.across - member.across).abs() < bike.half_width + member.who.half_length()
            && (bike.along - member.along).abs() < bike.half_length + member.who.half_width()
    }

    /// What happened while one bike rode past one party.
    #[derive(Debug, Default)]
    struct Ride {
        /// Who the bike went through.
        touched: Vec<Who>,
        scares: u8,
        /// Whether someone was on the road when the bike was less than 25 m away.
        met: bool,
    }

    /// Rides past a party from a place across and along the road. A careful rider brakes with the
    /// weakest brakes, half a second after someone steps on the road.
    fn ride(kind: Kind, seed: u64, start: (f32, f32), speed: f32, careful: bool) -> Ride {
        let mut party = Party::new(kind, seed);
        let mut bike = bike(start.0, start.1, -speed);
        let (mut seen, mut result) = (0.0, Ride::default());
        for _ in 0..(20.0 / STEP) as u32 {
            result.scares += u8::from(party.step(&[bike], STEP).is_some());
            let on_the_road = party.members().iter().any(Member::is_on_the_road);
            result.met |= on_the_road && (0.0..25.0).contains(&bike.along);
            if on_the_road && bike.along > 0.0 {
                seen += STEP;
            }
            if careful && seen > 0.5 {
                bike.speed_along = (bike.speed_along + WEAK_BRAKES * STEP).min(0.0);
            }
            bike.along += bike.speed_along * STEP;
            let through = party.members().iter().filter(|member| overlaps(&bike, member));
            result.touched.extend(through.map(|member| member.who));
            if bike.along < -10.0 {
                break;
            }
        }
        result
    }

    fn rides(speed: f32, careful: bool) -> impl Iterator<Item = (String, Ride)> {
        Kind::ALL.into_iter().flat_map(move |kind| {
            (0..SEEDS).flat_map(move |seed| {
                LINES.into_iter().map(move |line| {
                    let name = format!("{kind:?}, seed {seed}, line {line}, speed {speed}");
                    // Some arrive just when a party wants to start.
                    let from = 26.0 + 1.5 * seed as f32;
                    (name, ride(kind, seed, (line, from), speed, careful))
                })
            })
        })
    }

    #[test]
    fn people_who_flee_cross_faster_and_calm_down_on_the_other_side() {
        let crossing_time = |flees: bool| {
            let mut party = Party::new(Kind::Walker, 3);
            if flees {
                party.flee();
            }
            let from = party.side;
            let steps = (0..64 * 60).take_while(|_| {
                party.step(&[], STEP);
                party.side == from
            });
            (steps.count() as f32 * STEP, party.members[0].hurry)
        };
        let ((calm, _), (fled, hurry)) = (crossing_time(false), crossing_time(true));
        assert!(fled < 0.6 * calm, "{fled} s against {calm} s");
        assert_eq!(hurry, 1.0);
    }

    #[test]
    fn a_player_who_brakes_in_time_never_reaches_anyone() {
        for speed in [CAREFUL, 9.0, TOP_SPEED] {
            for (name, ride) in rides(speed, true) {
                assert!(ride.touched.is_empty() && ride.scares == 0, "{name}: {ride:?}");
            }
        }
    }

    #[test]
    fn nobody_is_hurt_by_a_bike_that_never_brakes() {
        for speed in [CAREFUL, 9.0, TOP_SPEED] {
            for (name, ride) in rides(speed, false) {
                assert!(ride.touched.iter().all(|who| who.is_solid()), "{name}: {ride:?}");
            }
        }
    }

    #[test]
    fn a_player_often_has_to_care_about_each_kind() {
        for kind in Kind::ALL {
            let met = (0..SEEDS)
                .filter(|&seed| ride(kind, seed, (0.0, 85.0), TOP_SPEED, false).met)
                .count();
            assert!(met as u64 * 3 > SEEDS, "{kind:?} was on the road in {met} of {SEEDS} rides");
        }
    }

    #[test]
    fn a_bike_that_never_brakes_scares_some_people_but_only_once_each_time() {
        let scares: Vec<_> = rides(TOP_SPEED, false).map(|(_, ride)| ride.scares).collect();
        assert!(scares.contains(&1));
        assert!(scares.iter().all(|&scares| scares <= 1));
    }

    #[test]
    fn everyone_shows_it_before_they_step_on_the_road() {
        for kind in Kind::ALL {
            for seed in 0..SEEDS {
                let mut party = Party::new(kind, seed);
                let mut shown = 0.0;
                while !party.members().iter().any(Member::is_on_the_road) {
                    party.step(&[], STEP);
                    shown += if party.faces().is_some() { STEP } else { 0.0 };
                }
                assert!(shown > NOTICE, "{kind:?}, seed {seed}: only {shown} s");
            }
        }
    }

    #[test]
    fn everyone_gets_across_an_empty_road_and_comes_back() {
        for kind in Kind::ALL {
            let mut party = Party::new(kind, 7);
            let start: Vec<_> = party.members().iter().map(|member| member.across).collect();
            let mut sides = vec![start[0].signum()];
            for _ in 0..(120.0 / STEP) as u32 {
                party.step(&[], STEP);
                let across = party.members()[0].across;
                let all_off = party.members().iter().all(|member| !member.is_on_the_road());
                if all_off && sides.last() != Some(&across.signum()) {
                    sides.push(across.signum());
                }
            }
            assert!(sides.len() > 2, "{kind:?} was only on the sides {sides:?}");
        }
    }

    #[test]
    fn a_walker_stops_on_the_road_to_let_a_bike_pass() {
        let stopped = (0..SEEDS).any(|seed| {
            let mut party = Party::new(Kind::Walker, seed);
            let mut bike = bike(0.0, 85.0, -TOP_SPEED);
            (0..400).any(|_| {
                let scared = party.step(&[bike], STEP);
                assert_eq!(scared, None, "seed {seed}");
                bike.along -= TOP_SPEED * STEP;
                let walker = party.members()[0];
                walker.is_on_the_road() && walker.across.abs() < 3.5 && !walker.moves
            })
        });
        assert!(stopped);
    }

    #[test]
    fn a_herd_waits_behind_a_bike_that_stands_in_its_way() {
        let mut party = Party::new(Kind::Herd, 3);
        let bike = bike(0.0, 0.0, 0.0);
        for _ in 0..(60.0 / STEP) as u32 {
            assert_eq!(party.step(&[bike], STEP), None);
            assert!(!party.members().iter().any(|member| overlaps(&bike, member)));
        }
        assert!(party.members().iter().any(Member::is_on_the_road));
    }

    #[test]
    fn a_herd_and_a_handcart_go_on_past_a_bike_that_waits_right_beside_them() {
        for (kind, widest) in [(Kind::Herd, 1.35), (Kind::Handcart, 0.6)] {
            let mut party = Party::new(kind, 3);
            let from = party.members()[0].across.signum();
            let bike = bike(0.0, widest + 0.95, 0.0);
            let across = (0..(60.0 / STEP) as u32).any(|_| {
                party.step(&[bike], STEP);
                party.members().iter().all(|it| it.across.signum() != from && !it.is_on_the_road())
            });
            assert!(across, "{kind:?} never went past the bike");
        }
    }

    #[test]
    fn people_walk_around_a_bike_that_stands_in_their_way() {
        for kind in [Kind::Walker, Kind::Pupils, Kind::ChildrenAtPlay, Kind::Hens] {
            let mut party = Party::new(kind, 3);
            let from = party.members()[0].across.signum();
            let bike = bike(0.0, 0.0, 0.0);
            let across = (0..(60.0 / STEP) as u32).any(|_| {
                party.step(&[bike], STEP);
                party.members().iter().all(|it| it.across.signum() != from && !it.is_on_the_road())
            });
            assert!(across, "{kind:?} never got around the bike");
        }
    }

    #[test]
    fn zebus_never_walk_through_each_other() {
        let mut party = Party::new(Kind::Herd, 5);
        for _ in 0..(90.0 / STEP) as u32 {
            party.step(&[], STEP);
            let zebus: Vec<_> = party.members().iter().filter(|it| it.who == Who::Zebu).collect();
            for (at, one) in zebus.iter().enumerate() {
                for other in &zebus[at + 1..] {
                    let apart = (one.across - other.across).abs() >= one.who.size()[0] - 0.01
                        || (one.along - other.along).abs() >= one.who.size()[2];
                    assert!(apart, "{one:?} is in {other:?}");
                }
            }
        }
    }

    #[test]
    fn a_ball_rolls_out_before_the_child() {
        let mut party = Party::new(Kind::ChildrenAtPlay, 1);
        let mut warned = 0.0;
        while !party.members()[1].is_on_the_road() {
            party.step(&[], STEP);
            warned += if party.members()[0].is_on_the_road() { STEP } else { 0.0 };
        }
        assert!(warned > 0.7, "only {warned} s between the ball and the child");
    }

    #[test]
    fn the_same_seed_always_gives_the_same_steps() {
        let steps = || {
            let mut party = Party::new(Kind::Hens, 9);
            (0..2_000).for_each(|_| {
                party.step(&[], STEP);
            });
            party.members().to_vec()
        };
        assert_eq!(steps(), steps());
    }

    #[test]
    fn a_scare_at_full_speed_worries_the_client_and_a_careful_one_does_not() {
        let after = |speed| {
            let mut client = Comfort::default();
            client.jolt(scare(speed));
            client.mood()
        };
        assert_eq!(after(TOP_SPEED), Mood::Worried);
        assert_eq!(after(CAREFUL), Mood::Calm);
    }

    #[test]
    fn each_half_of_the_street_has_every_kind_far_from_the_start() {
        let map = Map::first(21);
        for seed in 0..SEEDS {
            let places = places(&map, seed, 12, 280.0, 30.0);
            for half in [-1.0, 1.0] {
                let mine: Vec<_> = places.iter().filter(|(_, z)| z * half > 0.0).collect();
                assert!(Kind::ALL.iter().all(|kind| mine.iter().any(|(it, _)| it == kind)));
                assert!(mine.iter().all(|(_, z)| (30.0..280.0).contains(&z.abs())));
            }
        }
    }

    /// The rule of the places must hold for where the members really go.
    #[test]
    fn nobody_ever_walks_into_a_house_or_a_lamp() {
        let map = Map::first(21);
        let taken = taken(&map);
        for (number, (kind, z)) in (0..).zip(places(&map, 118, 12, 280.0, 30.0)) {
            let mut party = Party::new(kind, number);
            for _ in 0..(60.0 / STEP) as u32 {
                party.step(&[], STEP);
                for member in party.members() {
                    let half = (member.who.half_length(), member.who.half_width());
                    let body = Area::around((member.across, z + member.along), half);
                    let free = taken.iter().all(|area| !area.overlaps(body));
                    assert!(free, "{member:?} at {z} is in something");
                }
            }
        }
    }
}
