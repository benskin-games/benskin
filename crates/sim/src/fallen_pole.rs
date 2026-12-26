//! A pole of the power lines that a crash knocks over. It falls across the road, and its cables lie
//! from one side to the other: nobody rides past until someone puts it up again.
//!
//! The pole is old wood, but it holds a slow bike. Lengths are in metres, times in seconds and
//! speeds in metres per second. Nobody is ever hurt.

use crate::{
    Outcome,
    map::{HALF_WIDTH, Lot, Map, Street},
    tariffs::Tariffs,
};

/// Weight times speed that an old wooden pole still holds, in kilograms and metres per second. A bike
/// without a client only breaks it at two thirds of its top speed or more.
const HOLDS: f32 = 1_700.0;
/// Half the thickness of a pole that lies.
const HALF_THICK: f32 = 0.15;
/// How far a pole that falls across a road can turn towards the way the bike went, in degrees. It
/// tries the angles between them when something stands in the way.
const TURNS: f32 = 40.0;
const STEP: f32 = 10.0;
/// A pole this much farther from its road does not reach it.
const REACHES: f32 = 0.9;
/// How far the hit alone tilts the pole, in radians.
const PUSHED: f32 = 0.3;
const GRAVITY: f32 = 9.81;
/// After this many nights, the power company puts the pole up by itself.
pub const NIGHTS: u8 = 3;

/// Whether a pole breaks at its foot. `weight` is that of what hits it, in kilograms, and `closing`
/// how fast it comes, without the part of its speed that goes past the pole.
#[must_use]
pub fn breaks(weight: f32, closing: f32) -> bool {
    weight * closing.abs() > HOLDS
}

/// How far a pole of this height leans, in radians, so long after the hit. It starts slowly, and lies
/// at a quarter turn.
#[must_use]
pub fn tilt(height: f32, seconds: f32) -> f32 {
    // The exact motion of a rod that falls around its foot.
    let rate = (1.5 * GRAVITY / height).sqrt();
    let quarter = (PUSHED / 4.0).tan() * (rate * seconds).exp();
    (4.0 * quarter.atan()).min(std::f32::consts::FRAC_PI_2)
}

/// How a pole lies, and what its cables close.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fall {
    /// Where the pole stood.
    pub foot: (f32, f32),
    /// The way from its foot to its top, with the length 1.
    pub towards: (f32, f32),
    /// How long it is.
    pub height: f32,
    /// The two sides of the street that its cables reach, the near one first. `None` when the pole
    /// is too far from every road.
    sides: Option<[(f32, f32); 2]>,
}

/// The street that a pole of this height closes when it falls: the nearest one, if it reaches it.
fn closes(map: &Map, foot: (f32, f32), height: f32) -> Option<&Street> {
    let away = |street: &Street| {
        let place = street.locate(foot.0, foot.1);
        place.across.abs().max(place.beyond)
    };
    let street = map.streets.iter().min_by(|one, other| away(one).total_cmp(&away(other)));
    street.filter(|it| away(it) < HALF_WIDTH + REACHES * height)
}

fn side_of(street: &Street, foot: (f32, f32)) -> f32 {
    if street.locate(foot.0, foot.1).across < 0.0 { -1.0 } else { 1.0 }
}

impl Fall {
    /// How a pole falls that something pushed this way. `taken` is the ground of everything solid
    /// around it. `None` when there is no room: its cables then hold the pole.
    #[must_use]
    pub fn after(
        map: &Map,
        foot: (f32, f32),
        height: f32,
        push: (f32, f32),
        taken: &[Lot],
    ) -> Option<Self> {
        let is_free = |fall: &Self| !taken.iter().any(|it| it.overlaps(fall.lies()));
        let Some(street) = closes(map, foot, height) else {
            let length = push.0.hypot(push.1);
            let towards =
                if length > 0.0 { (push.0 / length, push.1 / length) } else { (1.0, 0.0) };
            return Some(Self { foot, towards, height, sides: None }).filter(is_free);
        };
        let side = side_of(street, foot);
        let (across, ahead) = (street.towards(side), street.ahead());
        let along = push.0 * ahead.0 + push.1 * ahead.1;
        let wanted = if along < 0.0 { -TURNS } else { TURNS };
        // First the way the bike went, then more and more towards the other way.
        let steps = (2.0 * TURNS / STEP) as u8;
        (0..=steps)
            .map(|step| (wanted - wanted.signum() * f32::from(step) * STEP).to_radians().sin_cos())
            .map(|(sin, cos)| {
                let towards = (cos * across.0 + sin * ahead.0, cos * across.1 + sin * ahead.1);
                Self::across(street, foot, height, towards)
            })
            .find(is_free)
    }

    /// A pole that already lies, from a saved game. `towards` has the length 1.
    #[must_use]
    pub fn lying(map: &Map, foot: (f32, f32), height: f32, towards: (f32, f32)) -> Self {
        match closes(map, foot, height) {
            Some(street) => Self::across(street, foot, height, towards),
            None => Self { foot, towards, height, sides: None },
        }
    }

    fn across(street: &Street, foot: (f32, f32), height: f32, towards: (f32, f32)) -> Self {
        let fall = Self { foot, towards, height, sides: None };
        let (place, side) = (street.locate(foot.0, foot.1), side_of(street, foot));
        let edge = street.setback();
        let top = street.locate(fall.top().0, fall.top().1).along;
        let near = street.point(place.along, side * edge.max(place.across.abs()));
        Self { sides: Some([near, street.point(top, -side * edge)]), ..fall }
    }

    /// Where its top lies.
    #[must_use]
    pub fn top(&self) -> (f32, f32) {
        self.at(self.height)
    }

    fn at(&self, along: f32) -> (f32, f32) {
        (self.foot.0 + along * self.towards.0, self.foot.1 + along * self.towards.1)
    }

    /// The ground under the pole.
    #[must_use]
    pub fn lies(&self) -> Lot {
        let half = self.height / 2.0;
        Lot::around(self.at(half), (half, HALF_THICK), self.towards)
    }

    /// The two torn cables, each from the pole to a side of the street: one from its foot, and one
    /// from its top. Together with the pole, they close the street.
    #[must_use]
    pub fn cables(&self) -> Option<[[(f32, f32); 2]; 2]> {
        self.sides.map(|[near, far]| [[self.foot, near], [self.top(), far]])
    }
}

/// How long poles stay down: a pole that nobody pays for stands again after [`NIGHTS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Down {
    nights: u8,
}

impl Default for Down {
    fn default() -> Self {
        Self { nights: NIGHTS }
    }
}

impl Down {
    /// A night goes by. `None` when the power company has put the pole up.
    #[must_use]
    pub fn sleep(self) -> Option<Self> {
        Self::left(self.nights.saturating_sub(1))
    }

    /// How many nights are left, for the saved game.
    #[must_use]
    pub fn nights(self) -> u8 {
        self.nights
    }

    /// Reads what [`Self::nights`] wrote. A damaged number never closes a road for longer.
    #[must_use]
    pub fn left(nights: u8) -> Option<Self> {
        (nights > 0).then_some(Self { nights: nights.min(NIGHTS) })
    }
}

/// What a driver does about a pole that closes the street.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Pays the crew of the power company, and waits until the pole stands.
    Pay,
    /// Takes another street, this time and each time until the pole stands.
    GoAround,
}

/// What the answer costs, each time that the closed street is on the way.
#[must_use]
pub fn resolve(answer: Answer, tariffs: &Tariffs) -> Outcome {
    let time = &tariffs.time;
    let (paid, delay) = match answer {
        Answer::Pay => (tariffs.poles.repair, time.pay + time.raise_pole),
        Answer::GoAround => (0, time.around_pole),
    };
    Outcome { paid, delay, ..Outcome::default() }
}

#[cfg(test)]
mod tests;
