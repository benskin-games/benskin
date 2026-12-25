//! Those who cross the road together, and what they do there.

use fastrand::Rng;

use super::{
    Bike, Down, Kind, NOTICE, Who,
    bike::{Path, STANDS},
    down,
};
use crate::{lying::Lying, noise::Reaction, slip, traffic::ROAD_HALF_WIDTH};

/// How long before the next scare. One party is one scare, even with three pupils.
const CALMS_DOWN: f32 = 3.0;
/// Someone this close to the road looks before they step on it.
const LOOKS_BEFORE: f32 = 0.4;
/// How long before a bike arrives a walker cares about it.
const LOOKS_AHEAD: f32 = 3.0;
/// How long before a bike arrives anyone jumps aside.
pub(crate) const JUMPS_WITHIN: f32 = 0.6;
/// How fast someone jumps aside.
pub(crate) const JUMPING: f32 = 4.5;
/// Share of their pace at which people run away from an angry hen.
const FLEES: f32 = 2.6;
/// How long someone stands still who starts at a noise.
const FREEZES: f32 = 0.7;
/// How long a hen runs, walks or stands before it changes its mind.
const CHANGES_MIND: f32 = 0.7;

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
    /// Whether a bike knocked them over.
    pub down: Option<Down>,
    /// Whether they always jump in time.
    is_careful: bool,
    /// How far behind the first of the party.
    behind: f32,
    /// How far aside of the first of the party.
    aside: f32,
    /// How much later than the first of the party they start.
    later: f32,
    /// Share of their pace: a hen's until it changes its mind, and that of people who flee.
    pub(super) hurry: f32,
}

impl Member {
    /// Whether any part of them is on the road.
    #[must_use]
    pub fn is_on_the_road(&self) -> bool {
        self.across.abs() - self.who.half_length() < ROAD_HALF_WIDTH
    }

    pub(super) fn can_fall(&self) -> bool {
        self.who.may_fall() && !self.is_careful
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
    pub(super) side: f32,
    phase: Phase,
    pub(super) members: Vec<Member>,
    since_scare: f32,
    since_thought: f32,
    /// Share of their pace at which they walk on this ground.
    footing: f32,
    /// How long they still stand where a noise made them start.
    frozen: f32,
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
            down: None,
            is_careful: false,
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
            footing: 1.0,
            frozen: 0.0,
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

    /// From now on, everyone jumps away in time from any bike.
    pub fn takes_care(&mut self) {
        self.members.iter_mut().for_each(|member| member.is_careful = true);
    }

    /// Tells them how much of the dry grip is left. With less, they walk more slowly. They still
    /// jump aside as fast.
    pub fn walks_on(&mut self, grip: f32) {
        self.footing = slip::on_foot(grip);
    }

    /// An angry hen is after one of them: they all run to the other side. They still look before
    /// they step on the road.
    pub fn flee(&mut self) {
        if let Phase::Rests(_) = self.phase {
            self.phase = Phase::Rests(0.0);
        }
        self.members.iter_mut().for_each(|member| member.hurry = FLEES);
    }

    /// One of them heard a noise from this place across the road, and does this for so many
    /// `seconds`. Nobody steps on the road then. Those who are on it stop when they start. When
    /// they flee, they hurry to the other side, or back when the noise is there. A cart is too heavy to
    /// hurry.
    ///
    /// People who wait run to the other side from what is on their own.
    pub fn hears(&mut self, reaction: Reaction, across: f32, seconds: f32) {
        if reaction < Reaction::Starts {
            return;
        }
        let is_here = across * self.side > 0.0;
        match self.phase {
            Phase::Rests(_) | Phase::Shows(_)
                if reaction == Reaction::Flees && self.kind.has_people() && is_here =>
            {
                self.flee();
            }
            Phase::Rests(left) => self.phase = Phase::Rests(left.max(seconds)),
            Phase::Shows(_) => self.phase = Phase::Rests(seconds),
            Phase::Crosses(_) if reaction < Reaction::Flees || self.kind == Kind::Handcart => {
                self.frozen = FREEZES;
            }
            Phase::Crosses(_) => {
                let is_ahead = (self.members[0].across - across) * self.side > 0.0;
                if is_ahead && self.kind.has_people() {
                    self.turn_around();
                }
                self.members.iter_mut().for_each(|member| member.hurry = FLEES);
                // A hen thinks of nothing else until then.
                self.since_thought = -seconds;
            }
        }
    }

    /// The driver kicks one of them over: this fast across the road and along it.
    pub fn knock_over(&mut self, index: usize, (aside, thrown): (f32, f32), lying: Lying) {
        if let Some(member) = self.members.get_mut(index) {
            member.down = Some(Down { seconds: 0.0, thrown, aside, by: None, lying });
        }
    }

    /// Lets everyone act for some `seconds`. Returns the bike that someone had to jump away from.
    pub fn step(&mut self, bikes: &[Bike], seconds: f32) -> Option<usize> {
        self.since_scare += seconds;
        self.frozen = (self.frozen - seconds).max(0.0);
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
            // The same for every bike, and another one for each member.
            let chance = (self.since_thought + 0.37 * index as f32).fract();
            let hit = bikes.iter().enumerate().find_map(|(at, bike)| {
                member.down.is_none().then_some((at, down::hit(&member, at, bike, chance)?))
            });
            if let Some((by, fall)) = hit {
                member.down = Some(fall);
                if member.who.is_person() && self.since_scare >= CALMS_DOWN {
                    self.since_scare = 0.0;
                    scared_by = Some(by);
                }
            } else if member.down.is_some() {
                lie(&mut member, &paths, imminent.is_some(), seconds);
            } else if let Some(path) = imminent {
                // Whoever is late stands still with fright before they jump.
                if path.arrives < JUMPS_WITHIN - down::is_late(&member, path.speed) {
                    member.across = jump(&member, &paths, seconds);
                    if member.who.is_person() && self.since_scare >= CALMS_DOWN {
                        self.since_scare = 0.0;
                        scared_by = Some(path.bike);
                    }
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
        let pace = member.who.pace() * member.hurry * self.footing;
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
        // A ball hears nothing.
        let stands = self.frozen > 0.0 && member.who != Who::Ball;
        if since < member.later || left <= 0.0 || stands {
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
            self.turn_around();
            self.phase = Phase::Rests(4.0 + self.rng.f32() * 8.0);
            self.members.iter_mut().for_each(|member| member.hurry = 1.0);
        }
    }

    /// They go the other way from here: the last one is the first.
    fn turn_around(&mut self) {
        self.side = -self.side;
        let depth = self.kind.depth();
        self.members.iter_mut().for_each(|member| member.behind = depth - member.behind);
    }
}

/// Someone on the ground slides on, rolls out of the way of a bike, and gets up after a while.
fn lie(member: &mut Member, paths: &[Path], is_in_the_way: bool, seconds: f32) {
    let Some(mut fall) = member.down else { return };
    let (across, along) = fall.slides(seconds);
    member.across += across;
    member.along += along;
    if is_in_the_way {
        member.across = jump(member, paths, seconds);
    }
    let is_over = fall.is_over();
    member.down = (!is_over).then_some(fall);
    if is_over && member.who == Who::Hen {
        member.hurry = FLEES;
    }
}

/// Where someone is after they jump aside for some `seconds`.
fn jump(member: &Member, paths: &[Path], seconds: f32) -> f32 {
    let step = JUMPING * seconds;
    member.across + (free_place(member, paths) - member.across).clamp(-step, step)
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
