//! What a river remembers of a driver who follows it: the further and the more often, the more likely
//! the fish that speaks shows itself. What it does then is in [`minister`]. Free of any engine. Lengths are in metres.
//!
//! No screen shows a number. The player hears of the fish from riders, clients and people who fish.

use crate::water::{Beside, WADED, Waters};

pub mod anglers;
pub mod minister;

/// Someone this close to the bank of a river follows it.
pub const FOLLOWS: f32 = 30.0;
/// The fish may show itself after each such stretch.
pub const STRETCH: f32 = 100.0;
/// A trip of this length counts as one more time.
const A_TRIP: f32 = 300.0;
/// Away from the river for longer than this, in seconds, the trip is over: a street may go round a
/// house or two.
const LEFT_FOR: f32 = 40.0;
/// Who is further along than this since the last look did not ride there.
const JUMP: f32 = 60.0;
/// How likely the fish is on a stretch for a stranger to the river, and how much more for a friend.
const CHANCE: (f32, f32) = (0.002, 0.06);
/// After this distance, and after this many trips, half of what they can add is there.
const HALF: (f32, f32) = (4_000.0, 5.0);
/// How likely it is on a stretch for someone who knows where it hides.
const KNOWN: f32 = 0.25;
/// The share of clients who fish, once the fish stole from the driver.
const FISHERMEN: f32 = 0.25;

/// How a meeting with the fish ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// The driver rode on. It may call again.
    Ignored,
    /// It found no cash, and promised a secret.
    Lied,
    /// It took a share of the cash.
    Stole,
    /// Someone who fishes took it home to cook it. The driver gets nothing.
    Caught,
}

/// What the rivers of the country remember of the driver. It stays from one day to the next.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Bond {
    /// How far the driver followed a river, in all trips.
    metres: f32,
    /// How many times.
    trips: u32,
    /// How many stretches are behind them. Each one has its own luck.
    stretches: u32,
    /// How many times the fish stole from them.
    robbed: u32,
    /// Whether someone who fishes caught it. Then no river has one any more.
    is_caught: bool,
    /// The number of the day after which it shows itself again.
    rests_on: Option<u32>,
}

impl Bond {
    /// How likely the fish shows itself on the next stretch, from 0 to 1.
    #[must_use]
    pub fn chance(&self) -> f32 {
        let grows = |now: f32, half: f32| now / (now + half);
        let far = grows(self.metres, HALF.0);
        let often = grows(self.trips as f32, HALF.1);
        CHANCE.0 + CHANCE.1 * far * often
    }

    /// Whether the fish shows itself on this day, for a `roll` between 0 and 1. It speaks once a day at
    /// most. Someone who fishes, and rides `with` the driver, knows where it hides, on any day.
    #[must_use]
    pub fn shows_itself(&self, day: u32, with_a_fisherman: bool, roll: f32) -> bool {
        if self.is_caught {
            return false;
        }
        if with_a_fisherman && self.wants_revenge() {
            return roll < self.chance().max(KNOWN);
        }
        self.rests_on.is_none_or(|rests| day > rests) && roll < self.chance()
    }

    /// Whether the fish stole from the driver and still swims.
    #[must_use]
    pub fn wants_revenge(&self) -> bool {
        self.robbed > 0 && !self.is_caught
    }

    /// Whether the client with this `roll` between 0 and 1 is someone who fishes. They look for the
    /// driver once the fish stole from him.
    #[must_use]
    pub fn sends_a_fisherman(&self, roll: f32) -> bool {
        self.wants_revenge() && roll < FISHERMEN
    }

    /// Whether someone caught the fish.
    #[must_use]
    pub fn is_caught(&self) -> bool {
        self.is_caught
    }

    /// How many stretches the driver followed: the number of the next roll. Someone who starts the game
    /// again finds the same luck.
    #[must_use]
    pub fn stretches(&self) -> u32 {
        self.stretches
    }

    /// What the meeting on this `day` leaves behind.
    #[must_use]
    pub fn after(self, end: End, day: u32) -> Self {
        let met = Self { rests_on: Some(day), ..self };
        match end {
            End::Ignored => self,
            End::Lied => met,
            End::Stole => Self { robbed: self.robbed.saturating_add(1), ..met },
            End::Caught => Self { is_caught: true, ..met },
        }
    }

    /// The text that the game saves.
    #[must_use]
    pub fn to_text(&self) -> String {
        let Self { metres, trips, stretches, robbed, is_caught, rests_on } = self;
        let rests = rests_on.map(|day| format!("rests {day}\n")).unwrap_or_default();
        let caught = if *is_caught { "caught 1\n" } else { "" };
        format!(
            "metres {metres:.0}\ntrips {trips}\nstretches {stretches}\nrobbed {robbed}\n{caught}{rests}"
        )
    }

    /// Reads the saved text. What cannot be read starts again from nothing.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let value = |name: &str| {
            let mut pairs = text.lines().filter_map(|line| line.trim().split_once(' '));
            pairs.find(|pair| pair.0 == name).map(|pair| pair.1)
        };
        let number = |name| value(name).and_then(|it| it.parse().ok());
        let metres = value("metres").and_then(|it| it.parse().ok());
        Self {
            metres: metres.filter(|it: &f32| it.is_finite() && *it >= 0.0).unwrap_or_default(),
            trips: number("trips").unwrap_or_default(),
            stretches: number("stretches").unwrap_or_default(),
            robbed: number("robbed").unwrap_or_default(),
            is_caught: value("caught") == Some("1"),
            rests_on: number("rests"),
        }
    }
}

/// A trip along one river. To ride to and fro counts once: only ground that is new on this trip counts.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Trip {
    way: Option<Way>,
    /// How long the driver has been away from the river, in seconds.
    away: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Way {
    river: usize,
    /// The furthest places up and down the river.
    ends: (f32, f32),
    /// Where the driver was at the last look.
    last: f32,
    /// How much of the way is in the bond already.
    counted: f32,
    is_a_trip: bool,
    goes_down: bool,
}

impl Trip {
    /// The driver is at this place `beside` a river, or beside none, `seconds` after the last look.
    /// Returns how many whole stretches are new.
    pub fn follow(&mut self, beside: Option<Beside>, seconds: f32, bond: &mut Bond) -> u32 {
        let Some(Beside { river, along, .. }) = beside else {
            self.away += seconds;
            if self.away > LEFT_FOR {
                self.way = None;
            }
            return 0;
        };
        self.away = 0.0;
        let goes_on = |way: &Way| way.river == river && (way.last - along).abs() < JUMP;
        let Some(way) = self.way.as_mut().filter(|way| goes_on(way)) else {
            // One who lost sight of the river for a while may come back further down.
            self.way = Some(Way {
                river,
                ends: (along, along),
                last: along,
                counted: 0.0,
                is_a_trip: false,
                goes_down: true,
            });
            return 0;
        };
        if along != way.last {
            way.goes_down = along > way.last;
        }
        way.last = along;
        way.ends = (way.ends.0.min(along), way.ends.1.max(along));
        let long = way.ends.1 - way.ends.0;
        if long >= A_TRIP && !way.is_a_trip {
            way.is_a_trip = true;
            bond.trips = bond.trips.saturating_add(1);
        }
        let new = ((long - way.counted) / STRETCH).max(0.0) as u32;
        way.counted += new as f32 * STRETCH;
        bond.metres += new as f32 * STRETCH;
        bond.stretches = bond.stretches.wrapping_add(new);
        new
    }

    /// Whether the driver goes down the river, with the water.
    #[must_use]
    pub fn goes_down(&self) -> bool {
        self.way.is_none_or(|way| way.goes_down)
    }
}

/// How far ahead of the driver the fish comes up.
const AHEAD: f32 = 32.0;
/// Where it is, as a share of the way from the middle of the water to the bank of the driver.
const OFF_THE_BANK: f32 = 0.45;
/// It never comes up this close to a bridge, or this close to an end of a river.
const OFF_A_BRIDGE: f32 = 8.0;

/// Where the fish comes up, ahead of a driver at this place. Nowhere in a brook that one can walk
/// through: it needs deep water.
#[must_use]
pub fn comes_up(waters: &Waters, beside: Beside, goes_down: bool) -> Option<(f32, f32)> {
    let river = waters.rivers.get(beside.river)?;
    let along = beside.along + if goes_down { AHEAD } else { -AHEAD };
    if !(OFF_A_BRIDGE..river.length() - OFF_A_BRIDGE).contains(&along) {
        return None;
    }
    let share = if beside.is_on_the_right { OFF_THE_BANK } else { -OFF_THE_BANK };
    let (x, z) = river.place(along, share)?;
    let is_free = waters.bridges.iter().all(|it| it.area().distance(x, z) > OFF_A_BRIDGE);
    (is_free && waters.depth(x, z) > WADED && waters.out_at_sea(x, z) < 0.0).then_some((x, z))
}

#[cfg(test)]
mod tests;
