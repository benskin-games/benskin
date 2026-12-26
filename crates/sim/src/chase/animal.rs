//! What an animal does, step by step.

use fastrand::Rng;

use super::{
    Beast, Event, Home, Kind, Nature, Phase, Prey,
    plane::{Place, distance, length, minus, plus, right_of, side, times, unit},
};
use crate::{noise::Reaction, slip};

/// How long an animal looks at someone before it runs after them.
pub const WARNING: f32 = 0.6;
/// A bike slower than this stands, and is no fun.
const STANDS: f32 = 1.0;
/// How long a bike stands before the animal goes home.
const BORED_AFTER: f32 = 1.2;
/// How long an animal rests at home before it runs after the next one.
const CALM: f32 = 25.0;
/// An animal goes home when it is this far from there.
pub(super) const LEASH: f32 = 65.0;
/// This much farther than where it notices someone, an animal forgets them.
const FORGETS: f32 = 1.4;
/// How close to its place beside someone an animal must be to bite.
const REACH: f32 = 0.35;
/// An animal that bites and is this far from its place has lost its hold.
const LOSES_HOLD: f32 = 1.0;
/// It keeps up with whom it bites, up to this share of its running speed.
const HANGS_ON: f32 = 1.2;
/// Where an animal bites a bike: behind its middle and beside it, next to the feet.
const BESIDE_A_BIKE: (f32, f32) = (0.55, 0.72);
/// How far an animal that bites turns to the bike, as a share of the way ahead.
const TURNS_IN: f32 = 0.8;
/// Half the length and half the width of the ground of a bike where no animal stays.
pub(super) const UNDER_A_BIKE: (f32, f32) = (1.15, 0.5);
/// How fast an animal jumps away from a bike.
const JUMPING: f32 = 8.0;
/// How close to the middle of a person a hen pecks.
const BESIDE_A_PERSON: f32 = 0.4;
/// Whoever comes this close to a hen attacks her, in her eyes.
const TOO_CLOSE: f32 = 1.2;
/// A cross dog or goat attacks someone on foot who comes this close to it, after a longer warning, and
/// goes no farther than this from its home.
const ITS_GROUND: f32 = 3.0;
const WARNS_PEOPLE: f32 = 1.2;
const DEFENDS: f32 = 8.0;
/// How near someone comes before an animal with an owner looks at them.
const LOOKS_AT: f32 = 4.0;
/// How far an animal runs from a noise, in metres.
const FLEES_UNTIL: f32 = 14.0;
/// How often a calm hen looks for trouble.
const HEN_LOOKS_EVERY: f32 = 4.0;
/// How often a look of a hen ends in an attack.
const HEN_IS_CROSS: f32 = 0.3;

/// One animal, where it is now.
#[derive(Debug, Clone)]
pub struct Animal {
    pub(super) beast: Beast,
    pub(super) home: Home,
    pub(super) at: Place,
    pub(super) facing: Place,
    phase: Phase,
    /// The side of the bike where it runs: 1 is the right, -1 the left.
    side: f32,
    /// How long the bike has stood still. Nobody bites it then.
    bored: f32,
    bites: u8,
    has_cloth: bool,
    /// Whether it is a friend of the player, and how much longer it hops for joy.
    pub(super) is_friend: bool,
    pub(super) glad: f32,
    /// How many other friends go with the player.
    pub(super) others: usize,
    /// Share of its speed at which it runs on this ground.
    footing: f32,
    pub(super) rng: Rng,
}

impl Animal {
    /// An animal at home. The same seed and the same people always give the same steps.
    #[must_use]
    pub fn new(home: Home, seed: u64) -> Self {
        Self {
            beast: home.beast,
            home,
            at: home.at,
            facing: home.towards,
            phase: Phase::Rests(0.0),
            side: 1.0,
            bored: 0.0,
            bites: 0,
            has_cloth: false,
            is_friend: false,
            glad: 0.0,
            others: 0,
            footing: 1.0,
            rng: Rng::with_seed(seed),
        }
    }

    /// Which animal it is.
    #[must_use]
    pub fn beast(&self) -> Beast {
        self.beast
    }

    /// How it takes people.
    #[must_use]
    pub fn nature(&self) -> Nature {
        self.home.nature
    }

    /// Where it is.
    #[must_use]
    pub fn at(&self) -> Place {
        self.at
    }

    /// Where it looks. The length is 1.
    #[must_use]
    pub fn facing(&self) -> Place {
        self.facing
    }

    /// What it does.
    #[must_use]
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Whether it has a scrap of trousers in its mouth. It takes it home.
    #[must_use]
    pub fn has_cloth(&self) -> bool {
        self.has_cloth
    }

    /// Opens its mouth, because it was knocked over.
    pub fn drops_cloth(&mut self) {
        self.has_cloth = false;
    }

    /// Tells it how much of the dry grip is left. With less, it runs more slowly.
    pub fn runs_on(&mut self, grip: f32) {
        self.footing = slip::on_foot(grip);
    }

    /// It heard a noise `from` there, and reacts for so many `seconds`. One that flees forgets whom it
    /// was after. One at home looks where the noise comes from.
    pub fn hears(&mut self, reaction: Reaction, from: Place, seconds: f32) {
        if reaction == Reaction::Flees {
            self.phase = Phase::Flees(from, seconds);
        } else if matches!(self.phase, Phase::Rests(_)) {
            self.face(minus(from, self.at));
        }
    }

    /// Puts it back home at once. Only for an animal that nobody sees. A friend stays a friend.
    pub fn go_home(&mut self) {
        let (rng, is_friend) = (self.rng.clone(), self.is_friend);
        *self = Self { rng, is_friend, ..Self::new(self.home, 0) };
    }

    /// Lets it act for some `seconds`. It never enters a place that is not free.
    pub fn step(
        &mut self,
        prey: &[Prey],
        is_free: impl Fn(Place) -> bool,
        seconds: f32,
    ) -> Option<Event> {
        let find = |id| prey.iter().find(|prey| prey.id == id);
        let mut event = None;
        self.glad = (self.glad - seconds).max(0.0);
        if matches!(self.phase, Phase::Rests(_) | Phase::Returns)
            && let Some(from) = self.danger(prey, 1.0)
        {
            self.phase = Phase::Shies(from, 0.0);
        }
        self.phase = match self.phase {
            Phase::Rests(left) => {
                self.look_at_a_guest(prey);
                match self.notice(prey, left, seconds) {
                    Some(id) => Phase::Watches(id, 0.0),
                    None if self.may_meet(prey) => Phase::Meets(0.0),
                    None => Phase::Rests((left - seconds).max(0.0)),
                }
            }
            Phase::Meets(since) => {
                let (phase, met) = self.meets(prey, since, seconds);
                event = met;
                phase
            }
            Phase::Follows(alone) => self.follows(prey, alone, &is_free, seconds),
            Phase::Shies(from, calm) => self.shies(prey, (from, calm), &is_free, seconds),
            Phase::Watches(id, since) => match find(id) {
                Some(prey) if self.sees(prey) => {
                    self.face(minus(prey.at, self.at));
                    if since < self.warns(prey.kind)
                        || (prey.kind == Kind::Bike && prey.comes_to(self.at))
                    {
                        Phase::Watches(id, since + seconds)
                    } else {
                        event = Some(Event::Chases(id));
                        (self.bored, self.bites) = (0.0, 0);
                        self.side = side(prey.sees(self.at).1);
                        Phase::Chases(id, 0.0)
                    }
                }
                _ => Phase::Rests(0.0),
            },
            Phase::Chases(id, since) => match find(id) {
                Some(prey) if !self.gives_up(prey, since, seconds) => {
                    let place = self.biting_place(prey);
                    self.go(place, self.beast.runs(), &is_free, seconds);
                    if self.bored == 0.0 && distance(self.at, place) < REACH {
                        event = Some(Event::Bites(id));
                        self.bites += 1;
                        self.has_cloth = self.beast != Beast::Hen;
                        Phase::Bites(id, 0.0)
                    } else {
                        Phase::Chases(id, since + seconds)
                    }
                }
                _ => Phase::Returns,
            },
            Phase::Bites(id, since) => self.hold(find(id), since, &is_free, seconds),
            Phase::Flees(from, left) => {
                let away = minus(self.at, from);
                if left > seconds && length(away) < FLEES_UNTIL {
                    let on = unit(away).unwrap_or(times(self.facing, -1.0));
                    let to = plus(self.at, times(on, FLEES_UNTIL));
                    self.go(to, self.beast.runs(), &is_free, seconds);
                }
                if left > seconds { Phase::Flees(from, left - seconds) } else { Phase::Returns }
            }
            Phase::Returns => {
                self.go(self.home.at, self.beast.trots(), &is_free, seconds);
                if distance(self.at, self.home.at) < 0.05 {
                    self.has_cloth = false;
                    self.at = self.home.at;
                    self.facing = self.home.towards;
                    Phase::Rests(CALM)
                } else {
                    Phase::Returns
                }
            }
        };
        self.jump_aside(prey, seconds);
        event
    }

    /// Whom it looks at next, once it is calm.
    fn notice(&mut self, prey: &[Prey], left: f32, seconds: f32) -> Option<u64> {
        if self.nature() != Nature::Cross {
            return None;
        }
        let far = |prey: &&Prey| distance(prey.at, self.at);
        let nearest = prey
            .iter()
            .filter(|prey| self.sees(prey) && far(prey) < self.notices(prey.kind))
            .filter(|prey| prey.kind == Kind::Person || length(prey.velocity) > STANDS)
            .min_by(|one, other| far(one).total_cmp(&far(other)))?;
        let (id, far) = (nearest.id, far(&nearest));
        if left > 0.0 {
            return None;
        }
        let attacks = self.beast != Beast::Hen
            || far < TOO_CLOSE
            || self.rng.f32() < HEN_IS_CROSS * seconds / HEN_LOOKS_EVERY;
        attacks.then_some(id)
    }

    /// Whether this is someone it runs after, near enough to be remembered.
    fn sees(&self, prey: &Prey) -> bool {
        (prey.kind == Kind::Person || self.beast.hunts() == Kind::Bike)
            && distance(prey.at, self.at) < FORGETS * self.notices(prey.kind)
    }

    /// How far it notices whom it may attack. A dog or a goat only defends its ground against
    /// someone on foot.
    fn notices(&self, kind: Kind) -> f32 {
        if kind == self.beast.hunts() { self.beast.notices() } else { ITS_GROUND }
    }

    /// How long it looks at someone before it attacks.
    fn warns(&self, kind: Kind) -> f32 {
        if kind == self.beast.hunts() { WARNING } else { WARNS_PEOPLE }
    }

    /// An animal with an owner turns to whoever comes, and stays where it is.
    fn look_at_a_guest(&mut self, prey: &[Prey]) {
        let far = |it: &Prey| distance(it.at, self.at);
        let guest = prey.iter().find(|it| it.is_player && far(it) < LOOKS_AT);
        if self.nature() == Nature::Owned {
            let way = guest.map_or(self.home.towards, |it| minus(it.at, self.at));
            self.face(way);
        }
    }

    fn gives_up(&mut self, prey: &Prey, since: f32, seconds: f32) -> bool {
        let stands = prey.kind == Kind::Bike && length(prey.velocity) < STANDS;
        self.bored = if stands { self.bored + seconds } else { 0.0 };
        self.bored >= BORED_AFTER
            || since >= self.beast.breath()
            || distance(self.at, self.home.at) > self.leash(prey.kind)
    }

    fn leash(&self, kind: Kind) -> f32 {
        if kind == self.beast.hunts() { LEASH } else { DEFENDS }
    }

    /// Where it must be to bite.
    fn biting_place(&self, prey: &Prey) -> Place {
        match prey.kind {
            Kind::Bike => {
                let (behind, beside) = BESIDE_A_BIKE;
                prey.beside(-behind, self.side * beside)
            }
            Kind::Person => {
                let away = minus(self.at, prey.at);
                plus(prey.at, times(unit(away).unwrap_or(prey.ahead), BESIDE_A_PERSON))
            }
        }
    }

    /// Runs along with the one it bites, then goes home, or bites again.
    fn hold(
        &mut self,
        prey: Option<&Prey>,
        since: f32,
        is_free: &impl Fn(Place) -> bool,
        seconds: f32,
    ) -> Phase {
        let (hold, most) = self.beast.bite();
        let Some(prey) = prey else { return Phase::Returns };
        let place = self.biting_place(prey);
        self.go(place, HANGS_ON * self.beast.runs(), is_free, seconds);
        match prey.kind {
            Kind::Bike => {
                let to_the_bike = times(right_of(prey.ahead), -self.side * TURNS_IN);
                self.face(plus(prey.ahead, to_the_bike));
            }
            Kind::Person => self.face(minus(prey.at, self.at)),
        }
        let lost = distance(self.at, place) > LOSES_HOLD;
        if since < hold && !lost {
            Phase::Bites(prey.id, since + seconds)
        } else if self.bites < most {
            Phase::Chases(prey.id, 0.0)
        } else {
            Phase::Returns
        }
    }

    /// Goes towards a place, along a wall if there is one.
    pub(super) fn go(
        &mut self,
        to: Place,
        speed: f32,
        is_free: &impl Fn(Place) -> bool,
        seconds: f32,
    ) {
        let way = minus(to, self.at);
        let Some(direction) = unit(way) else { return };
        let step = times(direction, (speed * self.footing * seconds).min(length(way)));
        let tries = [step, (step.0, 0.0), (0.0, step.1)];
        let next = tries.into_iter().filter(|&it| it != (0.0, 0.0));
        if let Some(step) = next.into_iter().find(|&step| is_free(plus(self.at, step))) {
            self.at = plus(self.at, step);
            self.face(step);
        }
    }

    pub(super) fn face(&mut self, way: Place) {
        self.facing = unit(way).unwrap_or(self.facing);
    }

    /// No bike rides over an animal.
    fn jump_aside(&mut self, prey: &[Prey], seconds: f32) {
        let (long, wide) = UNDER_A_BIKE;
        for bike in prey.iter().filter(|prey| prey.kind == Kind::Bike) {
            let (ahead, right) = bike.sees(self.at);
            if ahead.abs() < long && right.abs() < wide {
                let step = (wide - right.abs()).min(JUMPING * seconds);
                self.at = bike.beside(ahead, right + step.copysign(right));
            }
        }
    }
}

/// How far an animal can ever be from its home.
#[must_use]
pub fn farthest() -> f32 {
    LEASH + HANGS_ON * Beast::Dog.runs() * Beast::Dog.bite().0
}
