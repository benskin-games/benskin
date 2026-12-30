//! What another moto-taxi rider sees, chooses and signals. Free of any engine.
//!
//! Every place is seen from the rider: `across` is measured from the middle of the road, with the
//! rider's own right positive, and `ahead` from the rider. So one rule serves both directions.
//! Lengths are in metres, times in seconds and speeds in metres per second.
//!
//! A rider never surprises anyone. They signal, wait for [`NOTICE`], and only then leave their
//! line or brake harder than a bike does without its brakes.

use fastrand::Rng;

use crate::riding::TOP_SPEED;

mod rider;

pub use rider::{Rider, steer_towards};

/// How long a signal shows before the move it announces.
pub const NOTICE: f32 = 0.7;
/// The shortest time a rider holds an arm, or the others could not read it. Only the light replaces
/// an arm sooner.
pub const READABLE: f32 = 0.5;
/// How long a rider stands still for a client who waves.
pub const BOARDING: f32 = 4.0;
/// Steps of the physics between two choices of one rider. At 64 steps per second, a rider chooses
/// about ten times per second.
pub const STEPS_PER_CHOICE: u32 = 6;

/// Half the width of the road. No part of a rider or of a load goes beyond it.
pub const ROAD_HALF_WIDTH: f32 = 4.0;

/// How far beside the road people wait, in metres.
pub(crate) const BESIDE_THE_ROAD: f32 = 0.8;

/// Whether this rider chooses at this step. Riders take turns, so few of them choose at once.
#[must_use]
pub fn chooses(step: u32, rider: u32) -> bool {
    step.wrapping_add(rider).is_multiple_of(STEPS_PER_CHOICE)
}

/// A side of the rider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The rider's left.
    Left,
    /// The rider's right.
    Right,
}

impl Side {
    fn of(move_right: f32) -> Self {
        if move_right > 0.0 { Self::Right } else { Self::Left }
    }
}

/// What the others can read on a rider.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Signals {
    /// An arm held out: the rider goes to that side, around a hazard or to give way.
    pub arm_out: Option<Side>,
    /// An arm held up: the rider brakes, or backs away.
    pub arm_up: bool,
    /// A turned head: the rider overtakes on that side.
    pub head: Option<Side>,
    /// A light: the rider keeps to their line and wants the other to give way.
    pub light: bool,
}

/// What a rider asks of the bike they face.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Plea {
    /// The horn sounds.
    pub horn: bool,
    /// The headlamp flashes.
    pub headlamp: bool,
}

/// Whether a rider with this `roll` between 0 and 1 gives way to the bike they face. The horn and
/// the headlamp make it more likely, never sure.
#[must_use]
pub fn gives_way(plea: Plea, roll: f32) -> bool {
    let horn = if plea.horn { 0.2 } else { 0.0 };
    let headlamp = if plea.headlamp { 0.15 } else { 0.0 };
    roll < 0.55 + horn + headlamp
}

/// What a rider carries, or how much of a hurry they are in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Manner {
    /// Three clients on one bike: slow.
    ThreeClients,
    /// A goat on the lap: slow.
    WithGoat,
    /// A mattress across the bike: the slowest, and wide.
    WithMattress,
    /// Nothing special.
    Ordinary,
    /// Late, so as fast as the bike goes.
    Hurried,
}

impl Manner {
    /// Every manner.
    pub const ALL: [Self; 5] =
        [Self::ThreeClients, Self::WithGoat, Self::WithMattress, Self::Ordinary, Self::Hurried];

    /// Whether a client who waits still finds a seat behind the rider.
    #[must_use]
    pub fn has_a_seat(self) -> bool {
        !matches!(self, Self::ThreeClients | Self::WithMattress)
    }

    /// The speed the rider likes on a clear road.
    #[must_use]
    pub fn pace(self) -> f32 {
        TOP_SPEED
            * match self {
                Self::WithMattress => 0.35,
                Self::ThreeClients => 0.4,
                Self::WithGoat => 0.45,
                Self::Ordinary => 0.65,
                Self::Hurried => 1.0,
            }
    }

    /// Half the width of the bike and its load.
    #[must_use]
    pub fn half_width(self) -> f32 {
        match self {
            Self::WithMattress => 0.8,
            Self::WithGoat => 0.45,
            Self::ThreeClients | Self::Ordinary | Self::Hurried => 0.3,
        }
    }
}

/// Where someone waits for a moto-taxi, beside a road that is `length` long. The first number is
/// across the road, from its middle, and the second along it, from its start. `turn` counts the
/// people who waited there before.
#[must_use]
pub fn waiting_place(seed: u64, turn: u32, length: f32) -> (f32, f32) {
    let mut rng = Rng::with_seed(seed ^ u64::from(turn).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let side = if rng.bool() { 1.0 } else { -1.0 };
    (side * (ROAD_HALF_WIDTH + BESIDE_THE_ROAD), rng.f32() * length)
}

/// What a rider avoids on the road.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HazardKind {
    /// It shakes the bike.
    Pothole,
    /// It takes the grip.
    Puddle,
    /// It walks, so the rider also slows down.
    Goat,
    /// Someone who crosses. The rider slows down as for a goat.
    Person,
    /// A herd or a handcart: nobody pushes it aside, so the rider stops until it has passed.
    Block,
}

/// One hazard, as the rider sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hazard {
    /// What it is.
    pub kind: HazardKind,
    /// Its middle, across the road.
    pub across: f32,
    /// Its middle, ahead of the rider.
    pub ahead: f32,
    /// Half its width.
    pub half_width: f32,
}

/// Another bike, as the rider sees it. It can be the player's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OtherBike {
    /// Its middle, across the road.
    pub across: f32,
    /// Its middle, ahead of the rider. Negative when it is behind.
    pub ahead: f32,
    /// Half its width, with its load.
    pub half_width: f32,
    /// Its speed in the rider's direction. Negative when it comes closer from the front.
    pub speed: f32,
    /// Whether it points towards the rider's end of the road.
    pub faces_me: bool,
    /// What its rider asks for.
    pub plea: Plea,
    /// What its rider announces.
    pub signals: Signals,
}

/// Everything a rider knows when they choose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sight<'a> {
    /// Where the rider is, across the road.
    pub across: f32,
    /// The rider's forward speed.
    pub speed: f32,
    /// The hazards nearby.
    pub hazards: &'a [Hazard],
    /// The other bikes nearby.
    pub bikes: &'a [OtherBike],
    /// How far ahead a client waves, if one does. Negative when the client is behind.
    pub client: Option<f32>,
}

/// What a rider does until their next choice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    /// The line to ride on, across the road.
    pub line: f32,
    /// The speed to go at. Negative to back away.
    pub speed: f32,
    /// Whether the rider brakes to get there. Without the brakes, the bike only coasts.
    pub brakes: bool,
    /// What the others see.
    pub signals: Signals,
}

/// How far a rider sees along the road, in both directions.
pub const SEES: f32 = 60.0;
/// How far behind and how far ahead a client can be for a rider to stop for them.
pub const SEES_CLIENT: (f32, f32) = (-5.0, 24.0);

#[cfg(test)]
mod tests;
