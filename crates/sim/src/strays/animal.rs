//! What an animal beside a street does, step by step.

use fastrand::Rng;

use super::{Home, Kind};
use crate::{
    chase::{
        Place,
        plane::{distance, dot, length, minus, plus, times, unit},
    },
    noise::Reaction,
    slip,
    watering::{Passing, beside},
};

/// How long an animal stands at one place: at least, and at most.
const STANDS: (f32, f32) = (5.0, 18.0);
/// A bike frightens an animal from this far, and only when it goes faster than this.
const SCARES: f32 = 7.0;
const SLOW: f32 = 1.5;

/// What an animal does now.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Does {
    /// It stands, for this much longer.
    Stands(f32),
    /// It goes to one of its places, at this speed.
    Goes(Place, f32),
}

/// An animal beside a street.
#[derive(Debug, Clone)]
pub struct Animal {
    home: Home,
    at: Place,
    facing: Place,
    does: Does,
    /// Share of its speed at which it goes on this ground.
    footing: f32,
    rng: Rng,
}

impl Animal {
    /// An animal that stands at the first place of its home.
    #[must_use]
    pub fn new(home: Home, seed: u64) -> Self {
        let mut rng = Rng::with_seed(seed);
        let turn = std::f32::consts::TAU * rng.f32();
        let at = home.places.first().copied().unwrap_or_default();
        let does = Does::Stands(STANDS.1 * rng.f32());
        let facing = home.towards.unwrap_or((turn.sin(), turn.cos()));
        Self { home, at, facing, does, footing: 1.0, rng }
    }

    /// Which animal it is.
    #[must_use]
    pub fn kind(&self) -> Kind {
        self.home.kind
    }

    /// Where it is.
    #[must_use]
    pub fn at(&self) -> Place {
        self.at
    }

    /// How high it stands above the ground.
    #[must_use]
    pub fn floor(&self) -> f32 {
        self.home.floor
    }

    /// Where it looks. The length is 1.
    #[must_use]
    pub fn facing(&self) -> Place {
        self.facing
    }

    /// Tells it how much of the dry grip is left. With less, it goes more slowly.
    pub fn goes_on(&mut self, grip: f32) {
        self.footing = slip::on_foot(grip);
    }

    /// It heard a noise `from` there, and reacts for so many `seconds`: it stops and looks, or runs to
    /// the place of its home that is farthest from it. One that is tied has no room to turn.
    pub fn hears(&mut self, reaction: Reaction, from: Place, seconds: f32) {
        if self.home.places.len() < 2 {
            return;
        }
        let runs = self.kind().runs();
        let far = self.farthest_from(from).filter(|_| reaction == Reaction::Flees);
        self.does = far.map_or(Does::Stands(seconds), |to| Does::Goes(to, runs));
        self.facing = unit(minus(from, self.at)).unwrap_or(self.facing);
    }

    /// Lets it act for some `seconds`. The `driver` is on foot, if anywhere.
    pub fn step(&mut self, bikes: &[Passing], driver: Option<Place>, seconds: f32) {
        let runs = self.kind().runs();
        let is_running = matches!(self.does, Does::Goes(_, speed) if speed >= runs);
        let bike = bikes.iter().find(|bike| self.is_scared_of(bike));
        // Where the danger will be in a second.
        let danger = bike.map(|bike| plus(bike.at, bike.velocity));
        let danger = danger.or(driver.filter(|&at| distance(at, self.at) < self.kind().shies_at()));
        if !is_running && let Some(from) = danger {
            self.does = self.farthest_from(from).map_or(self.does, |to| Does::Goes(to, runs));
        }
        self.does = match self.does {
            Does::Stands(left) if left > seconds => Does::Stands(left - seconds),
            Does::Stands(_) => {
                let next = self.rng.usize(0..self.home.places.len().max(1));
                let to = self.home.places.get(next).copied().unwrap_or(self.at);
                Does::Goes(to, self.kind().walks())
            }
            Does::Goes(to, speed) => {
                if self.go(to, speed * self.footing * seconds) {
                    // A bike pushed it aside, and it is back where it is tied.
                    self.facing = self.home.towards.unwrap_or(self.facing);
                    Does::Stands(STANDS.0 + (STANDS.1 - STANDS.0) * self.rng.f32())
                } else {
                    Does::Goes(to, speed)
                }
            }
        };
        let half = self.kind().size()[0] / 2.0;
        for bike in bikes {
            self.at = beside(self.at, half, bike, seconds).unwrap_or(self.at);
        }
    }

    /// Goes this far towards a place, and tells whether it is there.
    fn go(&mut self, to: Place, step: f32) -> bool {
        let way = minus(to, self.at);
        if let Some(direction) = unit(way) {
            self.facing = direction;
            self.at = plus(self.at, times(direction, step.min(length(way))));
        }
        length(way) <= step
    }

    fn is_scared_of(&self, bike: &Passing) -> bool {
        let to_it = minus(self.at, bike.at);
        !self.kind().is_for_sale()
            && length(bike.velocity) > SLOW
            && length(to_it) < SCARES
            && dot(to_it, bike.velocity) > 0.0
    }

    /// Its place that is the farthest from there. Nothing when it is at it.
    fn farthest_from(&self, danger: Place) -> Option<Place> {
        let places = self.home.places.iter().copied();
        let far = places.max_by(|&a, &b| distance(a, danger).total_cmp(&distance(b, danger)))?;
        (distance(far, self.at) > self.kind().size()[0]).then_some(far)
    }
}
