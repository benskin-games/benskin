//! What weight does in a crash: how fast the bike bounces back, how far it turns, how much its front
//! gives way, and whether it falls on its side.
//!
//! How much a crash breaks is in [`crate::crash`]. Nothing here changes it.

use crate::crash::Obstacle;

/// The bike with its driver, in kilograms.
const BIKE: f32 = 185.0;
/// One client, in kilograms.
const CLIENT: f32 = 65.0;
/// Share of the speed that a hard hit gives back: bent metal does not spring back.
const DEAD: f32 = 0.05;
/// How much more a gentle touch gives back.
const LIVELY: f32 = 0.25;
/// How fast that extra share goes away with the speed, in metres per second.
const STIFF_UNTIL: f32 = 4.0;
/// Below this speed the front gives way without a mark, in metres per second.
const NO_MARK: f32 = 3.0;
/// How far the front gives way for each metre per second above it, in metres.
const GIVES: f32 = 0.0231;
/// The wheel then touches the engine, and nothing moves any more, in metres.
const MOST_GIVEN: f32 = 0.2;
/// Nobody keeps a bike upright that loses more speed at once, in metres per second.
const UPRIGHT: f32 = 5.0;
/// Someone on foot gets under the front wheel: a bike that hits them faster than this falls, in metres per
/// second. That is 29 km/h.
const OVER_SOMEONE: f32 = 8.0;
/// A slower touch only stops the bike, in metres per second.
const TOUCH: f32 = 2.0;
/// Distance between the middle of the bike and its front, in metres.
const ARM: f32 = 0.65;
/// How hard the bike is to turn, in square metres for each kilogram: that of a box of its size.
const TURNS_LIKE: f32 = 0.33;
/// How long a turn lasts, in seconds.
const TURNING: f32 = 0.35;
/// No hit turns the bike further, in radians.
const MOST_TURNED: f32 = 0.6;
/// How long it then lies still, in seconds.
const STILL: f32 = 0.2;

/// Something of this weight flies half as wildly as a feather, in kilograms.
const FLIES_HALF: f32 = 12.0;
/// What the heaviest and the lightest loose thing take from a bike: a share of its speed, a speed
/// upwards in metres per second, and a turn in radians per second.
const TAKES: (f32, f32) = (0.25, 0.65);
const GOES_UP: (f32, f32) = (0.5, 3.0);
const TUMBLES: (f32, f32) = (0.8, 6.0);

/// Weight of what a bike runs into, in kilograms. The ground and a wall never move.
#[must_use]
pub fn weight(obstacle: Obstacle) -> f32 {
    match obstacle {
        Obstacle::Wood => 20.0,
        Obstacle::Animal => 30.0,
        Obstacle::Person => 60.0,
        Obstacle::Bike => 185.0,
        Obstacle::Cart => 250.0,
        Obstacle::Cattle => 350.0,
        Obstacle::Vehicle => 1_300.0,
        Obstacle::Road | Obstacle::Wall => f32::INFINITY,
    }
}

/// Share of the speed between two things that they keep after a hit, away from each other.
#[must_use]
pub fn bounce(closing: f32) -> f32 {
    DEAD + LIVELY * (-closing.abs() / STIFF_UNTIL).exp()
}

/// Speed that a thing of `mass` gets from a hit with a thing of `other` kilograms, in metres per
/// second. The lighter one gets more.
#[must_use]
pub fn push(mass: f32, other: f32, closing: f32) -> f32 {
    let share = if other.is_finite() { other / (mass + other) } else { 1.0 };
    share * (1.0 + bounce(closing)) * closing.abs()
}

/// One hit between a bike and something it cannot ride through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shock {
    /// What the bike ran into.
    pub obstacle: Obstacle,
    /// How fast the two came together, in metres per second.
    pub closing: f32,
    /// How many clients are on the bike.
    pub clients: u8,
}

impl Shock {
    /// Weight of the bike with everyone on it, in kilograms.
    #[must_use]
    pub fn bike(&self) -> f32 {
        BIKE + CLIENT * f32::from(self.clients)
    }

    /// Whether the hit does more than stop the bike.
    #[must_use]
    pub fn is_felt(&self) -> bool {
        self.closing > TOUCH
    }

    /// Speed that the bike loses, with its bounce, in metres per second.
    #[must_use]
    pub fn lost(&self) -> f32 {
        push(self.bike(), weight(self.obstacle), self.closing)
    }

    /// How fast the bike goes back, in metres per second.
    #[must_use]
    pub fn back(&self) -> f32 {
        (self.lost() - self.closing).max(0.0)
    }

    /// Speed that the obstacle gets, in metres per second.
    #[must_use]
    pub fn given(&self) -> f32 {
        let other = weight(self.obstacle);
        if other.is_finite() { push(other, self.bike(), self.closing) } else { 0.0 }
    }

    /// How far the front of the bike gives way, in metres.
    #[must_use]
    pub fn crush(&self) -> f32 {
        // The same hit against a wall would be this fast.
        let alone = self.lost() / (1.0 + bounce(self.closing));
        (GIVES * (alone - NO_MARK)).clamp(0.0, MOST_GIVEN)
    }

    /// Whether the bike falls on its side.
    #[must_use]
    pub fn falls(&self) -> bool {
        self.lost() > UPRIGHT || self.obstacle == Obstacle::Person && self.closing > OVER_SOMEONE
    }

    /// How fast the hit first turns the bike, in radians per second. `aside` is the sine of the
    /// angle between the way the bike points and the way it is pushed. A bike turns until it lies
    /// along the obstacle, and never past it.
    #[must_use]
    pub fn spin(&self, aside: f32) -> f32 {
        let aside = aside.clamp(-1.0, 1.0);
        let along = aside.abs().acos();
        let pushed = self.lost() * ARM * aside.abs() / TURNS_LIKE * TURNING / 2.0;
        2.0 * pushed.min(along).min(MOST_TURNED).copysign(aside) / TURNING
    }
}

/// How fast a turn that began at `spin` still goes after some seconds.
#[must_use]
pub fn spin_after(spin: f32, seconds: f32) -> f32 {
    spin * (1.0 - seconds / TURNING).max(0.0)
}

/// How fast a bike that starts to slide on its side at this speed must slow down at least, in metres
/// per second, each second. It lies still before the driver gets up.
#[must_use]
pub fn scrapes(speed: f32) -> f32 {
    let [(_, from), (_, until), ..] = Moment::FALL;
    speed / (until - from - STILL)
}

/// How something loose flies off when a bike hits it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    /// Share of the speed of the bike that it takes.
    pub share: f32,
    /// How fast it goes up, in metres per second.
    pub up: f32,
    /// How fast it tumbles, in radians per second.
    pub spin: f32,
}

/// The flight of something that weighs this many kilograms. A chair flies high and turns over. A full
/// sack hardly leaves the ground.
#[must_use]
pub fn flies(mass: f32) -> Flight {
    let light = FLIES_HALF / (FLIES_HALF + mass);
    let between = |(heavy, flying): (f32, f32)| heavy + (flying - heavy) * light;
    Flight { share: between(TAKES), up: between(GOES_UP), spin: between(TUMBLES) }
}

/// What happens after a hit, step by step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moment {
    /// The metal gives way: the bike stands against the obstacle.
    Gives,
    /// The bike goes back, and slides if it fell.
    Slides,
    /// The driver gets up, beside the bike that lies on the ground.
    Rises,
    /// He goes back to the bike.
    Returns,
    /// He lifts the bike.
    Lifts,
    /// He rides again.
    Rides,
}

impl Moment {
    /// Each one until the last, with the second at which it ends after a fall.
    const FALL: [(Self, f32); 5] = [
        (Self::Gives, 0.1),
        (Self::Slides, 1.5),
        (Self::Rises, 2.3),
        (Self::Returns, 3.2),
        (Self::Lifts, 3.9),
    ];
    /// The same for a bike that stays upright.
    const UPRIGHT: [(Self, f32); 2] = [(Self::Gives, 0.1), (Self::Slides, 0.4)];

    fn steps(falls: bool) -> &'static [(Self, f32)] {
        if falls { &Self::FALL } else { &Self::UPRIGHT }
    }

    /// The moment some seconds after the hit.
    #[must_use]
    pub fn after(seconds: f32, falls: bool) -> Self {
        let steps = Self::steps(falls).iter();
        steps.copied().find(|step| seconds < step.1).map_or(Self::Rides, |step| step.0)
    }

    /// How long after a hit someone on foot goes on their way, in seconds.
    #[must_use]
    pub fn back_on_the_feet() -> f32 {
        Self::Returns.ends()
    }

    /// When this moment of a fall is over, in seconds after the hit.
    #[must_use]
    pub fn ends(self) -> f32 {
        Self::FALL.iter().find(|it| it.0 == self).map_or(f32::INFINITY, |it| it.1)
    }

    /// How long this moment of a fall lasts, in seconds.
    #[must_use]
    pub fn lasts(self) -> f32 {
        let mut from = 0.0;
        for (moment, until) in Self::FALL {
            if moment == self {
                return until - from;
            }
            from = until;
        }
        0.0
    }

    /// How much of this moment of a fall is over, from 0 to 1.
    #[must_use]
    pub fn share(self, seconds: f32) -> f32 {
        let mut from = 0.0;
        for (moment, until) in Self::FALL {
            if moment == self {
                return ((seconds - from) / (until - from)).clamp(0.0, 1.0);
            }
            from = until;
        }
        1.0
    }

    /// Whether the bike lies on its side.
    #[must_use]
    pub fn lies(self) -> bool {
        matches!(self, Self::Gives | Self::Slides | Self::Rises | Self::Returns)
    }
}

#[cfg(test)]
mod tests;
