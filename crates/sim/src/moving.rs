//! Someone who moves house by moto-taxi: their things on the rack, and a long ride. So does someone
//! who brings a large pig home from the market.
//!
//! The ropes come loose with each hard jolt. The load leans first, and then the thing on top falls.
//! A stop ties the ropes again. Whoever stops next to a thing that fell picks it up.
//! A pig never lies still for long. When it struggles, it pulls the bike to one side and works its way
//! out of the ropes. A slow bike calms it.

use std::f32::consts::TAU;

use crate::{
    bike_kind::BikeKind,
    comfort::is_felt,
    map::{Life, Map, STRIP},
    passenger::RIDE_LENGTH,
    riding::Handling,
    tariffs::{Costs, MovingTariffs},
};

/// Of all the clients that the driver knows, this share moves house. Beside a market, as many more
/// bring a pig home.
pub const SHARE: f32 = 0.15;
/// Of those who move house, this share goes to the next town. A pig stays in its own.
pub const LEAVES_TOWN: f32 = 0.3;
/// The driver picks up what fell from this far, in metres.
pub const REACH: f32 = 3.5;
/// How many times the patience of anyone else someone has who sits next to all they own: they get off
/// last, for nobody else would take their things along.
pub const PATIENCE: f32 = 3.0;
/// A market reaches this far around the middle of its place, in metres.
const MARKET: f32 = 90.0;
/// The hard jolts that new ropes bear before something falls.
const HOLDS: f32 = 5.0;
/// The load leans once this share of it is used up.
const LEANS: f32 = 0.5;
/// What is left on the rack is still loose after something fell.
const AFTER_A_FALL: f32 = 0.4;
/// How long the driver stands still to tie loose ropes again, in seconds.
const TIES: f32 = 3.0;
/// A pig struggles once in this many seconds, for this long.
const STRUGGLES_EVERY: f32 = 14.0;
const STRUGGLES_FOR: f32 = 2.5;
/// How often it throws itself from side to side in that time.
const SWINGS: f32 = 2.5;
/// How far it turns the handlebar, as a share of a full turn.
const PULL: f32 = 0.3;
/// How much of new ropes it uses up while it struggles, per second, on a fast and on a slow bike.
const WRIGGLES: (f32, f32) = (0.1, 0.03);
/// A bike slower than this calms it, in metres per second.
pub const CALMS: f32 = 5.0;
/// What the bike loses of its brakes, its pull and its grip for each thing on the rack.
const HEAVIER: f32 = 0.05;
/// Of all the clients that the driver knows, this share moves something large once he has a box for it.
const SHARE_FOR_A_BOX: f32 = 0.45;

/// One thing on the rack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Piece {
    /// A hard suitcase.
    Suitcase,
    /// A large checked bag with a zip.
    Bag,
    /// A mattress, rolled up and tied.
    Mattress,
    /// A large pig, alive.
    Pig,
    /// A sack of fifty kilograms.
    Sack,
    /// A fridge, on its back.
    Fridge,
}

/// What someone takes along to their new home.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Luggage {
    /// Two suitcases.
    Suitcases,
    /// A student with a mattress and a bag.
    Student,
    /// Everything that one room holds.
    Household,
    /// A large pig from the market. It lies across the rack.
    Pig,
    /// A trader with six full sacks. They only go in a box.
    Sacks,
    /// A family with a fridge and all the rest. It only goes in a box.
    WholeHome,
}

impl Luggage {
    /// Every kind.
    pub const ALL: [Self; 6] =
        [Self::Suitcases, Self::Student, Self::Household, Self::Pig, Self::Sacks, Self::WholeHome];
    /// The kinds that people take along everywhere.
    const OF_A_MOVE: [Self; 3] = [Self::Suitcases, Self::Student, Self::Household];
    /// The same for a driver with a box.
    const FOR_A_BOX: [Self; 3] = [Self::Household, Self::Sacks, Self::WholeHome];

    /// The things, from the bottom to the top.
    #[must_use]
    pub fn pieces(self) -> &'static [Piece] {
        use Piece::{Bag, Fridge, Mattress, Sack, Suitcase};
        match self {
            Self::Suitcases => &[Suitcase, Suitcase],
            Self::Student => &[Bag, Mattress],
            Self::Household => &[Suitcase, Suitcase, Bag, Mattress],
            Self::Pig => &[Piece::Pig],
            Self::Sacks => &[Sack; 6],
            Self::WholeHome => &[Fridge, Suitcase, Suitcase, Bag, Bag, Mattress],
        }
    }

    /// What someone with this `roll`, between 0 and 1, takes along. Most clients have nothing.
    #[must_use]
    pub fn of(roll: f32, beside_a_market: bool) -> Option<Self> {
        if (SHARE..2.0 * SHARE).contains(&roll) && beside_a_market {
            return Some(Self::Pig);
        }
        let turn = (roll / SHARE * Self::OF_A_MOVE.len() as f32) as usize;
        Self::OF_A_MOVE.get(turn).copied()
    }

    /// The same for a driver whose tricycle has a box: more people ask him, and they bring more.
    #[must_use]
    pub fn for_a_box(roll: f32, beside_a_market: bool) -> Option<Self> {
        if (SHARE_FOR_A_BOX..SHARE_FOR_A_BOX + SHARE).contains(&roll) && beside_a_market {
            return Some(Self::Pig);
        }
        let turn = (roll / SHARE_FOR_A_BOX * Self::FOR_A_BOX.len() as f32) as usize;
        Self::FOR_A_BOX.get(turn).copied()
    }
}

impl Piece {
    /// Whether it lives, and pulls at the ropes.
    #[must_use]
    pub fn is_alive(self) -> bool {
        self == Self::Pig
    }

    /// Whether it only goes in a box.
    #[must_use]
    pub fn is_heavy(self) -> bool {
        matches!(self, Self::Sack | Self::Fridge)
    }

    /// Half of its width on the rack, in metres: a pig sticks out on both sides.
    #[must_use]
    pub fn half_width(self) -> f32 {
        match self {
            Self::Suitcase | Self::Bag => 0.3,
            Self::Mattress => 0.45,
            Self::Pig => 0.62,
            Self::Sack => 0.42,
            Self::Fridge => 0.57,
        }
    }

    /// How many ordinary things it weighs.
    fn weight(self) -> f32 {
        match self {
            Self::Suitcase | Self::Bag | Self::Mattress => 1.0,
            Self::Sack | Self::Fridge => 2.0,
            Self::Pig => 4.0,
        }
    }

    /// What the client adds to the fare for it, in FCFA.
    fn price(self, moving: &MovingTariffs) -> i64 {
        match self {
            Self::Suitcase | Self::Bag | Self::Mattress => moving.piece,
            Self::Sack | Self::Fridge => moving.heavy,
            Self::Pig => moving.animal,
        }
    }

    /// What the client keeps back when it stays on the road, in FCFA.
    fn worth(self, moving: &MovingTariffs) -> i64 {
        match self {
            Self::Suitcase | Self::Bag | Self::Mattress => moving.lost,
            Self::Sack | Self::Fridge => moving.lost_heavy,
            Self::Pig => moving.lost_animal,
        }
    }
}

/// How the player's bike rides with these things on the rack.
#[must_use]
pub fn loaded(ride: Handling, pieces: &[Piece]) -> Handling {
    loaded_on(BikeKind::default(), ride, pieces)
}

/// The same on this kind of bike.
#[must_use]
pub fn loaded_on(kind: BikeKind, ride: Handling, pieces: &[Piece]) -> Handling {
    let weight = pieces.iter().map(|it| it.weight()).sum::<f32>() * kind.feels_loads();
    let share = 1.0 - HEAVIER * weight;
    ride.with_braking(share).with_pickup(share).with_grip(share)
}

/// The ropes around the load.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Ropes {
    /// From 0, tied well, to 1, when something falls.
    loose: f32,
}

impl Ropes {
    /// Shakes the load. `speed_change` is the sudden speed change in any direction, in metres per
    /// second. Returns whether the thing on top falls.
    pub fn jolt(&mut self, speed_change: f32) -> bool {
        if !is_felt(speed_change) {
            return false;
        }
        self.loosen(speed_change * speed_change / (HOLDS * HOLDS))
    }

    fn loosen(&mut self, share: f32) -> bool {
        self.loose += share;
        let falls = self.loose >= 1.0;
        if falls {
            self.loose = AFTER_A_FALL;
        }
        falls
    }

    /// Lets the driver tie them while the bike stands still. Returns whether they just got tight.
    pub fn tie(&mut self, seconds: f32) -> bool {
        let before = self.loose;
        self.loose = (before - seconds / TIES).max(0.0);
        before > 0.0 && self.loose == 0.0
    }

    /// Whether the load leans: the last warning.
    #[must_use]
    pub fn lean(&self) -> bool {
        self.loose >= LEANS
    }

    /// How loose they are, from 0 to 1.
    #[must_use]
    pub fn loose(&self) -> f32 {
        self.loose
    }
}

/// An animal on the rack, which struggles from time to time.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Struggle {
    /// How long it has been on the rack, in seconds.
    since: f32,
}

impl Struggle {
    /// Lets it ride along for a moment, on a bike with this speed in metres per second. Returns
    /// whether it falls.
    pub fn pass(&mut self, seconds: f32, speed: f32, ropes: &mut Ropes) -> bool {
        self.since += seconds;
        let share = if speed.abs() < CALMS { WRIGGLES.1 } else { WRIGGLES.0 };
        self.is_on() && ropes.loosen(share * seconds)
    }

    /// Whether it struggles now.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.since % STRUGGLES_EVERY > STRUGGLES_EVERY - STRUGGLES_FOR
    }

    /// How far it throws itself to one side now, between -1 and 1. Left is positive.
    #[must_use]
    pub fn swing(&self) -> f32 {
        let into = self.since % STRUGGLES_EVERY - (STRUGGLES_EVERY - STRUGGLES_FOR);
        if into > 0.0 { (into / STRUGGLES_FOR * SWINGS * TAU).sin() } else { 0.0 }
    }

    /// How far it turns the handlebar now, as for `steer`.
    #[must_use]
    pub fn pull(&self) -> f32 {
        self.swing() * PULL
    }
}

/// Whether someone who waits at `at` comes from any market of the town, or from a street of traders.
#[must_use]
pub fn is_beside_a_market(map: &Map, at: (f32, f32)) -> bool {
    map.markets().any(|it| (it.at.0 - at.0).hypot(it.at.1 - at.1) < MARKET)
        || map
            .streets
            .iter()
            .filter(|street| street.life == Life::Trade)
            .any(|street| street.area(STRIP).contains(at.0, at.1))
}

/// The fuel for a ride of this many metres, in FCFA.
#[must_use]
pub fn fuel(metres: f32, costs: &Costs) -> i64 {
    (costs.fuel_per_ride as f32 * metres / RIDE_LENGTH) as i64
}

/// What someone pays for their things, on top of the price of the way.
#[must_use]
pub fn price(luggage: Luggage, moving: &MovingTariffs) -> i64 {
    luggage.pieces().iter().map(|it| it.price(moving)).sum()
}

/// What someone pays at their new home, when the `missing` things fell on the way and stayed there.
/// They never ask the driver for money.
#[must_use]
pub fn paid(promised: i64, missing: &[Piece], moving: &MovingTariffs) -> i64 {
    (promised - missing.iter().map(|it| it.worth(moving)).sum::<i64>()).max(0)
}

#[cfg(test)]
mod tests;
