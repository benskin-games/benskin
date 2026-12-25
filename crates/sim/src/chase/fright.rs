//! How an animal without an owner gets away from people, and how one of them makes a friend.

use super::{
    Animal, Beast, Event, Kind, Nature, Phase, Prey,
    plane::{Place, distance, dot, length, minus, plus, right_of, times, unit},
};

/// An animal runs until its danger is this much farther than where it started to run.
const FAR_ENOUGH: f32 = 1.8;
/// How long an animal stays away once nobody frightens it, in seconds.
const STAYS_AWAY: f32 = 5.0;
/// It never runs farther than this from its home, and then around whoever comes.
const RUNS_FROM_HOME: f32 = 25.0;
/// A bike frightens an animal that it will pass in less than this time, in seconds, and at less than
/// this distance, in metres. One on the other side of the road is no danger.
const SOON: f32 = 0.9;
const CLOSE: f32 = 3.2;
/// A bike slower than this frightens nobody.
const ROLLS: f32 = 1.0;
/// How far ahead an animal looks for a free way, and the turns that it tries, in radians.
const LOOKS_AHEAD: f32 = 1.2;
const TURNS: [f32; 7] = [0.0, 0.7, -0.7, 1.4, -1.4, 2.1, -2.1];

/// How near the driver must come to an animal that may be his friend, for how many seconds, and how
/// fast he may walk. Someone who runs is no friend.
const MEETS: f32 = 5.0;
pub(super) const TRUSTS_AFTER: f32 = 3.0;
const WALKS: f32 = 2.0;
/// Where friends go, each at its own place: how far behind the driver, and how far to his right. The
/// first ones go beside him, where he sees them.
const PLACES: [(f32, f32); 5] = [(-0.4, -1.2), (-0.4, 1.2), (0.3, -2.3), (0.3, 2.3), (1.9, 0.0)];
/// They leave a bike more room.
const BIKE_IS_WIDER: f32 = 1.35;
/// How near they stay when he stands, at least and at most.
const STAYS_WITHIN: (f32, f32) = (0.8, 2.4);
/// How much faster than him it goes for each metre to its place, and how far behind him it changes sides.
const HURRIES: f32 = 1.5;
const CHANGES_SIDES: f32 = 1.5;
/// It loses him when he is this far, or when it does not see him for this long.
const LOSES_HIM: f32 = 28.0;
const WAITS_FOR_HIM: f32 = 10.0;
/// How long it hops when it sees its friend, how high, and how often in a second.
pub(super) const HOPS_FOR: f32 = 1.2;
const HOP: (f32, f32) = (0.16, 2.5);

impl Beast {
    /// How near someone on foot may come before it runs.
    fn shies_at(self) -> f32 {
        match self {
            Self::Dog => 5.0,
            Self::Goat => 4.0,
            Self::Hen => 3.0,
        }
    }
}

impl Animal {
    /// Whether it is a friend of the player.
    #[must_use]
    pub fn is_friend(&self) -> bool {
        self.is_friend
    }

    /// How high it hops now, in metres.
    #[must_use]
    pub fn hop(&self) -> f32 {
        let (high, often) = HOP;
        high * (std::f32::consts::PI * often * self.glad).sin().abs()
    }

    /// Whoever frightens an animal without an owner. Someone on foot does it from this many times
    /// the usual distance.
    pub(super) fn danger(&self, prey: &[Prey], farther: f32) -> Option<Place> {
        let fears_people = self.nature() == Nature::Shy;
        let fears = |it: &&Prey| match it.kind {
            Kind::Person => {
                fears_people && distance(it.at, self.at) < farther * self.beast.shies_at()
            }
            Kind::Bike => fears_people && self.is_nearly_hit_by(it),
        };
        let far = |it: &Prey| distance(it.at, self.at);
        let nearest = prey.iter().filter(fears).min_by(|a, b| far(a).total_cmp(&far(b)));
        nearest.map(|it| it.at)
    }

    fn is_nearly_hit_by(&self, bike: &Prey) -> bool {
        let speed = length(bike.velocity);
        let Some(way) = unit(bike.velocity).filter(|_| speed > ROLLS) else { return false };
        let to_it = minus(self.at, bike.at);
        let (before, beside) = (dot(to_it, way), dot(to_it, right_of(way)));
        beside.abs() < CLOSE && (0.0..speed * SOON + 1.0).contains(&before)
    }

    /// Runs from the danger, then stands and looks at it, then goes home.
    pub(super) fn shies(
        &mut self,
        prey: &[Prey],
        (from, calm): (Place, f32),
        is_free: &impl Fn(Place) -> bool,
        seconds: f32,
    ) -> Phase {
        if let Some(from) = self.danger(prey, FAR_ENOUGH) {
            self.escape(from, is_free, seconds);
            return Phase::Shies(from, 0.0);
        }
        // A bike is no danger any more once it is past, but the animal still gets out of its way.
        if calm == 0.0 && distance(from, self.at) < FAR_ENOUGH * self.beast.shies_at() {
            self.escape(from, is_free, seconds);
            if distance(from, self.at) < FAR_ENOUGH * self.beast.shies_at() {
                return Phase::Shies(from, 0.0);
            }
        }
        self.face(minus(from, self.at));
        if calm < STAYS_AWAY { Phase::Shies(from, calm + seconds) } else { Phase::Returns }
    }

    /// Runs away from there, around whatever is in the way.
    fn escape(&mut self, from: Place, is_free: &impl Fn(Place) -> bool, seconds: f32) {
        let away = unit(minus(self.at, from)).unwrap_or(times(self.facing, -1.0));
        let (home, here) = (self.home.at, self.at);
        let is_near = |to: Place| {
            distance(to, home) < RUNS_FROM_HOME || distance(to, home) < distance(here, home)
        };
        let ways = TURNS.map(|turn| {
            let (sin, cos) = turn.sin_cos();
            (away.0 * cos - away.1 * sin, away.0 * sin + away.1 * cos)
        });
        let is_open = |way: &Place| {
            let half_way = plus(here, times(*way, LOOKS_AHEAD / 2.0));
            let to = plus(here, times(*way, LOOKS_AHEAD));
            is_free(half_way) && is_free(to) && is_near(to)
        };
        let way = ways.into_iter().find(is_open).unwrap_or(away);
        self.go(plus(here, times(way, LOOKS_AHEAD)), self.beast.runs(), is_free, seconds);
    }

    /// Tells it how many other friends already go with the player, so that each has its own place.
    pub fn goes_after(&mut self, others: usize) {
        self.others = others;
    }

    /// The player, when an animal without an owner may make friends with him or knows him already.
    pub(super) fn may_meet(&self, prey: &[Prey]) -> bool {
        let Some(him) = the_player(prey).filter(|_| self.nature() == Nature::Friendly) else {
            return false;
        };
        let far = distance(him.at, self.at);
        if self.is_friend {
            far < self.beast.notices()
        } else {
            him.kind == Kind::Person && far < MEETS && length(him.velocity) < WALKS
        }
    }

    /// Looks at the player until it trusts him.
    pub(super) fn meets(
        &mut self,
        prey: &[Prey],
        since: f32,
        seconds: f32,
    ) -> (Phase, Option<Event>) {
        let Some(him) = the_player(prey).filter(|_| self.may_meet(prey)) else {
            return (Phase::Rests(0.0), None);
        };
        self.face(minus(him.at, self.at));
        if !self.is_friend && since < TRUSTS_AFTER {
            return (Phase::Meets(since + seconds), None);
        }
        let event = (!self.is_friend).then_some(Event::Befriends(him.id));
        (self.is_friend, self.glad) = (true, HOPS_FOR);
        (Phase::Follows(0.0), event)
    }

    /// Goes where the player goes, on foot or beside his bike.
    pub(super) fn follows(
        &mut self,
        prey: &[Prey],
        alone: f32,
        is_free: &impl Fn(Place) -> bool,
        seconds: f32,
    ) -> Phase {
        let Some(him) = the_player(prey) else {
            // He pays or mends something, and is back soon.
            return if alone < WAITS_FOR_HIM {
                Phase::Follows(alone + seconds)
            } else {
                Phase::Returns
            };
        };
        let is_too_far = distance(self.at, self.home.at) > super::animal::LEASH;
        if is_too_far || distance(him.at, self.at) > LOSES_HIM {
            return Phase::Returns;
        }
        let (behind, right) = PLACES[self.others % PLACES.len()];
        let wider = if him.kind == Kind::Bike { BIKE_IS_WIDER } else { 1.0 };
        // To change sides, it falls back on its own side first, then goes across behind him.
        let (before, beside) = him.sees(self.at);
        let place = if beside * right < 0.0 {
            let side = if before > -CHANGES_SIDES { -right } else { right };
            him.beside(-CHANGES_SIDES - 0.5, wider * side)
        } else {
            him.beside(-behind, wider * right)
        };
        let (left, far) = (distance(self.at, place), distance(self.at, him.at));
        let stands = length(him.velocity) < ROLLS;
        let (near, still_near) = STAYS_WITHIN;
        if stands && (left < 0.3 || (near..still_near).contains(&far)) {
            self.face(minus(him.at, self.at));
        } else {
            let speed = length(him.velocity) + HURRIES * left;
            let speed = speed.clamp(self.beast.trots(), self.beast.runs());
            self.go(place, speed, is_free, seconds);
            // It goes around him, and never through him.
            let away = minus(self.at, him.at);
            let around = plus(him.at, times(unit(away).unwrap_or(him.ahead), near));
            if length(away) < near && is_free(around) {
                self.at = around;
            }
        }
        Phase::Follows(0.0)
    }
}

/// Where the driver is, on foot or on his bike.
fn the_player(prey: &[Prey]) -> Option<&Prey> {
    prey.iter().find(|it| it.is_player)
}
