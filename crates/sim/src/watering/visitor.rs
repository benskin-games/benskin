//! What an animal at a puddle does, step by step.

use fastrand::Rng;

use super::{Bank, Guest};
use crate::{
    chase::{
        Place,
        plane::{distance, dot, length, minus, plus, right_of, times, unit},
    },
    noise::Reaction,
    slip,
};

/// How long the pig plays once: it lies down, rolls and stands up again.
pub const PLAY: f32 = 7.0;
/// How many times the pig plays before it drinks.
const PLAYS: u8 = 2;
/// How long an animal drinks: at least, and at most.
const DRINK: (f32, f32) = (6.0, 12.0);
/// How long an animal waits beside the road: at least, and at most.
const PAUSE: (f32, f32) = (8.0, 20.0);
/// How long a head takes to go down or up.
const HEAD: f32 = 0.8;
/// Time that an animal has left when it is off the road, before the bike is there.
const SPARE: f32 = 1.2;
/// It takes the pig this long to stand up.
const STANDS_UP: f32 = 0.9;
/// An animal only goes to the water when no bike will be there for this long.
const QUIET: f32 = 9.0;
/// A slower bike frightens nobody.
const STANDS: f32 = 1.0;
/// Free way on both sides of a bike, beyond half the length of the animal.
const PASSES: f32 = 1.6;
/// A bike is no danger any more once it is this far past.
const PAST: f32 = 1.5;
/// A bike this close to the place at the water keeps an animal away, even when it stands.
const TOO_CLOSE: f32 = 2.5;
/// Half the length and half the width of the ground of a bike.
const BIKE: (f32, f32) = (1.1, 0.4);
/// How fast an animal jumps away from a bike.
const JUMPING: f32 = 8.0;
/// How close to a place counts as there.
const THERE: f32 = 0.05;

/// A bike on the road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Passing {
    /// Its middle.
    pub at: Place,
    /// Its speed and direction.
    pub velocity: Place,
    /// Where its front wheel is. The length is 1.
    pub ahead: Place,
}

/// What an animal does now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// It stands beside the road, for this much longer.
    Waits(f32),
    /// It goes to the water.
    Comes,
    /// It drinks, for this much longer.
    Drinks(f32),
    /// It plays in the mud, for this long so far.
    Plays(f32),
    /// It stands up or lifts its head for this much longer, because a bike comes.
    Startles(f32),
    /// It runs from a bike.
    Flees,
    /// It goes back.
    Leaves,
}

/// An animal and its puddle.
#[derive(Debug, Clone)]
pub struct Visitor {
    bank: Bank,
    at: Place,
    facing: Place,
    phase: Phase,
    /// Share of its speed at which it goes on this ground.
    footing: f32,
    rng: Rng,
}

impl Visitor {
    /// An animal that waits beside the road.
    #[must_use]
    pub fn new(bank: Bank, seed: u64) -> Self {
        let facing = unit(bank.towards()).unwrap_or(times(bank.out, -1.0));
        Self {
            bank,
            at: bank.at,
            facing,
            phase: Phase::Waits(0.0),
            footing: 1.0,
            rng: Rng::with_seed(seed),
        }
    }

    /// Which animal it is.
    #[must_use]
    pub fn guest(&self) -> Guest {
        self.bank.guest
    }

    /// Its puddle, and where it waits.
    #[must_use]
    pub fn bank(&self) -> &Bank {
        &self.bank
    }

    /// Where it is.
    #[must_use]
    pub fn at(&self) -> Place {
        self.at
    }

    /// Where its muzzle is while it drinks.
    #[must_use]
    pub fn muzzle(&self) -> Place {
        plus(self.at, times(self.facing, self.guest().muzzle()))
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

    /// Tells it how much of the dry grip is left. With less, it goes more slowly.
    pub fn goes_on(&mut self, grip: f32) {
        self.footing = slip::on_foot(grip);
    }

    /// It heard a noise. One at the water stands up and leaves, and one on its way runs from the
    /// loudest noises.
    pub fn hears(&mut self, reaction: Reaction) {
        if reaction < Reaction::Starts {
            return;
        }
        self.phase = match self.phase {
            Phase::Plays(_) => Phase::Startles(STANDS_UP),
            Phase::Drinks(_) => Phase::Startles(HEAD / 2.0),
            Phase::Comes | Phase::Leaves if reaction == Reaction::Flees => Phase::Flees,
            other => other,
        };
    }

    /// Puts it at the water at once when it could be there, or else beside the road. Only for an
    /// animal that nobody sees: so the player finds it busy.
    pub fn settle(&mut self, shore: Option<f32>, bikes: &[Passing]) {
        let place = shore.map(|shore| self.place(shore)).filter(|&at| self.is_quiet(at, bikes));
        self.at = place.unwrap_or(self.bank.at);
        self.facing = unit(self.bank.towards()).unwrap_or(self.facing);
        self.phase =
            if place.is_some() { self.starts() } else { Phase::Waits(self.between(PAUSE)) };
    }

    /// Lets it act for some `seconds`. `shore` is the way from the middle of the puddle to its edge
    /// on the side of this animal, or nothing when the puddle is dry.
    pub fn step(&mut self, shore: Option<f32>, bikes: &[Passing], seconds: f32) {
        let place = shore.map(|shore| self.place(shore));
        let is_busy = matches!(self.phase, Phase::Comes | Phase::Drinks(_) | Phase::Plays(_));
        let walks = self.guest().walks();
        self.phase = if is_busy && self.is_in_danger(bikes) {
            match self.phase {
                Phase::Plays(_) => Phase::Startles(STANDS_UP),
                Phase::Drinks(_) => Phase::Startles(HEAD / 2.0),
                _ => Phase::Flees,
            }
        } else {
            match (self.phase, place) {
                (Phase::Waits(left), Some(place)) if left <= 0.0 => {
                    if self.is_quiet(place, bikes) {
                        Phase::Comes
                    } else {
                        Phase::Waits(1.0)
                    }
                }
                (Phase::Waits(left), _) => Phase::Waits((left - seconds).max(0.0)),
                (Phase::Comes, Some(place)) => {
                    if self.go(place, walks, seconds) {
                        self.starts()
                    } else {
                        Phase::Comes
                    }
                }
                (Phase::Plays(so_far), Some(_)) if so_far + seconds < f32::from(PLAYS) * PLAY => {
                    Phase::Plays(so_far + seconds)
                }
                (Phase::Plays(_), Some(_)) => Phase::Drinks(self.between(DRINK)),
                (Phase::Drinks(left), Some(_)) if left > seconds => Phase::Drinks(left - seconds),
                (Phase::Startles(left), _) if left > seconds => Phase::Startles(left - seconds),
                (Phase::Startles(_), _) => Phase::Flees,
                (Phase::Flees, _) => self.goes_back(self.guest().runs(), Phase::Flees, seconds),
                (Phase::Comes | Phase::Plays(_) | Phase::Drinks(_) | Phase::Leaves, _) => {
                    self.goes_back(walks, Phase::Leaves, seconds)
                }
            }
        };
        self.jump_aside(bikes, seconds);
    }

    /// What it does first at the water.
    fn starts(&mut self) -> Phase {
        if self.guest().plays() { Phase::Plays(0.0) } else { Phase::Drinks(self.between(DRINK)) }
    }

    /// Its place at the water: the edge, or the middle for one who plays.
    fn place(&self, shore: f32) -> Place {
        if self.guest().plays() { self.bank.water } else { self.bank.drinking_place(shore) }
    }

    fn between(&mut self, (least, most): (f32, f32)) -> f32 {
        least + (most - least) * self.rng.f32()
    }

    fn goes_back(&mut self, speed: f32, until_there: Phase, seconds: f32) -> Phase {
        if !self.go(self.bank.at, speed, seconds) {
            return until_there;
        }
        self.facing = unit(self.bank.towards()).unwrap_or(self.facing);
        Phase::Waits(self.between(PAUSE))
    }

    /// Goes towards a place, and tells whether it is there.
    fn go(&mut self, to: Place, speed: f32, seconds: f32) -> bool {
        let way = minus(to, self.at);
        if let Some(direction) = unit(way) {
            self.at =
                plus(self.at, times(direction, (speed * self.footing * seconds).min(length(way))));
            self.facing = direction;
        }
        let is_there = distance(self.at, to) < THERE;
        if is_there {
            self.at = to;
        }
        is_there
    }

    /// Whether a bike will pass here before the animal could be back beside the road.
    fn is_in_danger(&self, bikes: &[Passing]) -> bool {
        let back = distance(self.at, self.bank.at) / (self.guest().runs() * self.footing);
        let time = STANDS_UP + back + SPARE;
        bikes.iter().any(|bike| self.passes(bike, self.at, time))
    }

    /// Whether nobody comes to a place for long enough.
    fn is_quiet(&self, place: Place, bikes: &[Passing]) -> bool {
        !bikes
            .iter()
            .any(|bike| distance(bike.at, place) < TOO_CLOSE || self.passes(bike, place, QUIET))
    }

    /// Whether a bike that goes on like this passes close to a place within this `time`.
    fn passes(&self, bike: &Passing, place: Place, time: f32) -> bool {
        let speed = length(bike.velocity);
        let Some(way) = unit(bike.velocity).filter(|_| speed > STANDS) else { return false };
        let to_it = minus(place, bike.at);
        let (before, beside) = (dot(to_it, way), dot(to_it, right_of(way)));
        beside.abs() < PASSES + self.guest().size()[0] / 2.0
            && before > -PAST
            && before < speed * time
    }

    /// No bike rides over an animal.
    fn jump_aside(&mut self, bikes: &[Passing], seconds: f32) {
        let half = self.guest().size()[0] / 2.0;
        for bike in bikes {
            if let Some(at) = beside(self.at, half, bike, seconds) {
                self.at = at;
                if matches!(self.phase, Phase::Drinks(_) | Phase::Plays(_)) {
                    self.phase = Phase::Flees;
                }
            }
        }
    }
}

/// Where an animal jumps to when this bike is on its ground, or nothing. `half` is half its length.
pub(crate) fn beside(at: Place, half: f32, bike: &Passing, seconds: f32) -> Option<Place> {
    let (to_it, right) = (minus(at, bike.at), right_of(bike.ahead));
    let (before, beside) = (dot(to_it, bike.ahead), dot(to_it, right));
    let wide = BIKE.1 + half;
    (before.abs() < BIKE.0 + half && beside.abs() < wide).then(|| {
        let step = (wide - beside.abs()).min(JUMPING * seconds);
        plus(at, times(right, step.copysign(beside)))
    })
}
