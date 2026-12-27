//! The kinds of bike that the player rides, and how each of them rides.

use crate::{pair, riding::Handling, slip::DRY, suspension::Springs};

/// Share of the top speed and of the grip on a dry road that the tall bike with coarse tyres has.
const TRAIL_TOP_SPEED: f32 = 0.8;
const TRAIL_GRIP: f32 = 0.85;
/// How much its tyres still feel of high grass and of wet ground, from 0 to 1.
const TRAIL_FEELS_GRASS: f32 = 0.5;
const TRAIL_FEELS_WET: f32 = 0.55;
/// Share of the top speed that the light scooter has, and how much quicker it starts and turns.
const SCOOTER_TOP_SPEED: f32 = 0.7;
const SCOOTER_PICKUP: f32 = 1.2;
const SCOOTER_HANDS: f32 = 1.4;
/// How much more its small, smooth wheels feel of short grass and of wet ground. High grass
/// holds back the taxi just as much.
const SCOOTER_FEELS_GRASS: f32 = 1.4;
const SCOOTER_FEELS_WET: f32 = 1.3;
/// Share of the top speed that the long bike has, and how much slower it starts and turns.
const GIANT_TOP_SPEED: f32 = 0.65;
const GIANT_PICKUP: f32 = 0.6;
const GIANT_HANDS: f32 = 0.6;
const GIANT_TURNING: f32 = 0.6;
/// How many clients sit on it, one behind the other.
const GIANT_SEATS: usize = 6;
/// Share of its braking that it loses with each client after the first.
const GIANT_HEAVIER: f32 = 0.08;
/// How much harder a hole shakes everyone on it, for each client after the first.
const GIANT_SHAKEN: f32 = 0.05;
/// Share of the patience that is left when its clients share the long seat.
const GIANT_SHARED: f32 = 0.85;
/// How much further back its rear wheel is than on the usual bike, in metres.
const GIANT_LONGER: f32 = 1.2;
/// Share of the top speed that the tricycle has, and how much slower it starts and turns.
const KEKE_TOP_SPEED: f32 = 0.5;
const KEKE_PICKUP: f32 = 0.6;
const KEKE_HANDS: f32 = 0.7;
const KEKE_TURNING: f32 = 0.75;
/// How much more its three small wheels feel of short grass.
const KEKE_FEELS_GRASS: f32 = 1.4;
/// How many clients sit on its bench, side by side.
const KEKE_SEATS: usize = 3;
/// Share of its braking that it loses with each client after the first.
const KEKE_HEAVIER: f32 = 0.08;
/// How much further back its rear axle is than on the usual bike, in metres.
const KEKE_LONGER: f32 = 0.8;
/// How wide its body is, and how wide a bike with two wheels is, in metres.
const KEKE_WIDTH: f32 = 1.2;
const BIKE_WIDTH: f32 = 0.6;
/// The same for the tricycle with a steel box: what it carries weighs more than its driver.
const CARGO_TOP_SPEED: f32 = 0.46;
const CARGO_PICKUP: f32 = 0.5;
const CARGO_HANDS: f32 = 0.6;
const CARGO_TURNING: f32 = 0.7;
const CARGO_LONGER: f32 = 0.915;
const CARGO_WIDTH: f32 = 1.36;
/// How much of a load, and of the jolts that shake it, its box leaves to feel.
const CARGO_FEELS_LOADS: f32 = 0.3;
const CARGO_SHAKES_LOADS: f32 = 0.5;

/// The most clients that any bike of the player carries.
pub const MOST_SEATS: usize = GIANT_SEATS;

/// Which bike the player rides.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum BikeKind {
    /// The usual moto-taxi of a town: fast on a road.
    #[default]
    Taxi,
    /// A tall bike with coarse tyres and long springs: slower on a road, at home beside it.
    Trail,
    /// A light scooter with small wheels: quick in a town, weak on holes, grass and wet ground.
    Scooter,
    /// A bike of 3.2 m that welders made longer: slow and wide in a bend, with six places.
    Giant,
    /// A yellow tricycle with a roof: slow, dry, and with a bench for three.
    Keke,
    /// A blue tricycle with a steel box behind the driver: very slow, for loads that no bike takes.
    Cargo,
}

impl BikeKind {
    /// Every kind of bike.
    pub const ALL: [Self; 6] =
        [Self::Taxi, Self::Trail, Self::Scooter, Self::Giant, Self::Keke, Self::Cargo];

    /// The name of the kind, as the command line and the saved game write it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Taxi => "taxi",
            Self::Trail => "trail",
            Self::Scooter => "scooter",
            Self::Giant => "giant",
            Self::Keke => "keke",
            Self::Cargo => "cargo",
        }
    }

    /// The kind with this name.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// The springs of its two wheels.
    #[must_use]
    pub fn springs(self) -> Springs {
        match self {
            Self::Taxi => Springs::TAXI,
            Self::Trail => Springs::OFF_ROAD,
            Self::Scooter => Springs::SMALL_WHEELS,
            Self::Giant => Springs::LONG,
            Self::Keke => Springs::THREE_WHEELS,
            Self::Cargo => Springs::UNDER_A_BOX,
        }
    }

    /// How many clients it carries behind the driver.
    #[must_use]
    pub fn seats(self) -> usize {
        match self {
            Self::Taxi | Self::Trail | Self::Scooter => pair::SEATS,
            Self::Giant => GIANT_SEATS,
            Self::Keke => KEKE_SEATS,
            // The rest of the box is for their things.
            Self::Cargo => 1,
        }
    }

    /// How many of this many clients the police count as one too many on a bike, from the second one on. A
    /// tricycle is built for all of its clients.
    #[must_use]
    pub fn crowd(self, clients: usize) -> usize {
        if self.balances() { clients } else { clients.min(1) }
    }

    /// Whether it has a roof. Rain reaches nobody under it.
    #[must_use]
    pub fn has_a_roof(self) -> bool {
        self == Self::Keke
    }

    /// Whether it falls over when nobody holds it. It leans in a bend, and stands on its stand or on a
    /// foot.
    #[must_use]
    pub fn balances(self) -> bool {
        !matches!(self, Self::Keke | Self::Cargo)
    }

    /// Whether it carries things in a box, and not on a rack behind the seat. Whoever moves house brings
    /// more for it, and no animal climbs out of it.
    #[must_use]
    pub fn has_a_box(self) -> bool {
        self == Self::Cargo
    }

    /// How much of the weight of a load it feels, from 0 to 1.
    #[must_use]
    pub fn feels_loads(self) -> f32 {
        if self.has_a_box() { CARGO_FEELS_LOADS } else { 1.0 }
    }

    /// How much of a jolt reaches its load, from 0 to 1.
    #[must_use]
    pub fn shakes_loads(self) -> f32 {
        if self.has_a_box() { CARGO_SHAKES_LOADS } else { 1.0 }
    }

    /// How wide it is behind the driver, in metres.
    #[must_use]
    pub fn width(self) -> f32 {
        match self {
            Self::Keke => KEKE_WIDTH,
            Self::Cargo => CARGO_WIDTH,
            Self::Taxi | Self::Trail | Self::Scooter | Self::Giant => BIKE_WIDTH,
        }
    }

    /// Whether one more client finds a seat.
    #[must_use]
    pub fn has_a_free_seat(self, clients: usize) -> bool {
        clients < self.seats()
    }

    /// Share of its braking that it keeps with this many clients.
    #[must_use]
    pub fn braking(self, clients: usize) -> f32 {
        match self {
            Self::Taxi | Self::Trail | Self::Scooter => pair::braking(clients),
            Self::Giant => 1.0 - GIANT_HEAVIER * pair::more_than_one(clients),
            Self::Keke | Self::Cargo => 1.0 - KEKE_HEAVIER * pair::more_than_one(clients),
        }
    }

    /// Share of a client's patience that is left with this many clients on it.
    #[must_use]
    pub fn patience(self, clients: usize) -> f32 {
        match self {
            Self::Taxi | Self::Trail | Self::Scooter => pair::patience(clients),
            Self::Giant => {
                if clients > 1 {
                    GIANT_SHARED
                } else {
                    1.0
                }
            }
            // Each of them has a place of their own.
            Self::Keke | Self::Cargo => 1.0,
        }
    }

    /// What each of this many clients feels of a sudden speed change, in metres per second.
    #[must_use]
    pub fn felt(self, speed_change: f32, clients: usize) -> f32 {
        match self {
            Self::Taxi | Self::Trail | Self::Scooter => pair::felt(speed_change, clients),
            Self::Giant => speed_change * (1.0 + GIANT_SHAKEN * pair::more_than_one(clients)),
            Self::Keke | Self::Cargo => speed_change,
        }
    }

    /// How much further back its rear wheel is than on the usual bike, in metres. The driver and the
    /// front wheel are where they always are.
    #[must_use]
    pub const fn longer(self) -> f32 {
        match self {
            Self::Taxi | Self::Trail | Self::Scooter => 0.0,
            Self::Giant => GIANT_LONGER,
            Self::Keke => KEKE_LONGER,
            Self::Cargo => CARGO_LONGER,
        }
    }

    /// How a bike of this kind answers a rider who would ride the usual one like this.
    #[must_use]
    pub fn tunes(self, usual: Handling) -> Handling {
        match self {
            Self::Taxi => usual,
            Self::Trail => usual.with_top_speed(TRAIL_TOP_SPEED).with_grip(TRAIL_GRIP),
            Self::Scooter => usual
                .with_top_speed(SCOOTER_TOP_SPEED)
                .with_pickup(SCOOTER_PICKUP)
                .with_hands(SCOOTER_HANDS),
            Self::Giant => usual
                .with_top_speed(GIANT_TOP_SPEED)
                .with_pickup(GIANT_PICKUP)
                .with_hands(GIANT_HANDS)
                .with_turning(GIANT_TURNING),
            Self::Keke => usual
                .with_top_speed(KEKE_TOP_SPEED)
                .with_pickup(KEKE_PICKUP)
                .with_hands(KEKE_HANDS)
                .with_turning(KEKE_TURNING),
            Self::Cargo => usual
                .with_top_speed(CARGO_TOP_SPEED)
                .with_pickup(CARGO_PICKUP)
                .with_hands(CARGO_HANDS)
                .with_turning(CARGO_TURNING),
        }
    }

    /// How thick grass of this thickness feels to its tyres, from 0 to 1.
    #[must_use]
    pub fn feels_grass(self, thickness: f32) -> f32 {
        match self {
            Self::Taxi | Self::Giant | Self::Cargo => thickness,
            Self::Trail => thickness * TRAIL_FEELS_GRASS,
            Self::Scooter => (thickness * SCOOTER_FEELS_GRASS).min(1.0),
            Self::Keke => (thickness * KEKE_FEELS_GRASS).min(1.0),
        }
    }

    /// The grip of its tyres on ground that leaves the usual ones this share of theirs.
    #[must_use]
    pub fn bites(self, grip: f32) -> f32 {
        match self {
            Self::Taxi | Self::Giant | Self::Keke | Self::Cargo => grip,
            Self::Trail => DRY - (DRY - grip) * TRAIL_FEELS_WET,
            Self::Scooter => DRY - (DRY - grip) * SCOOTER_FEELS_WET,
        }
    }
}

#[cfg(test)]
mod tests;
