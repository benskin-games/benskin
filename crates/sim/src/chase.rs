//! Dogs and goats who run after bikes and bite, and hens who go for people. Free of any engine.
//!
//! Places are `x`, `z` on the ground, in metres. Times are in seconds and speeds in metres per
//! second.
//!
//! Nobody is hurt. A bite takes a scrap of trousers, makes the bike wobble and slows it a little.
//! It breaks nothing, but it makes the clients on the bike angry: see [`crate::comfort`]. There are
//! always two ways out: ride faster than the animal, or stop. An animal only runs after what runs away.

use crate::contact::Wobble;

mod animal;
mod beast;
pub(crate) mod homes;
pub(crate) mod plane;
mod prey;
#[cfg(test)]
mod tests;

pub use animal::{Animal, Event, Phase, WARNING, farthest};
pub use beast::Beast;
pub use homes::{Home, homes, walls};
pub use plane::Place;
pub use prey::{Kind, Prey};

/// Speed that a bite takes from a bike. A client does not feel it as a jolt: see `comfort`.
const TUG: f32 = 0.8;
/// How hard a bite turns the handlebars: as much as a touch between two bikes at this speed.
const SHAKE: f32 = 4.0;

/// Forward speed that a bite takes from a bike, with the same sign as `speed`. It never throws a
/// bike backwards.
#[must_use]
pub fn tug(speed: f32) -> f32 {
    TUG.min(speed.abs()).copysign(speed)
}

/// The handlebars of a bike whose rider is bitten on this side.
#[must_use]
pub fn wobble(on_the_left: bool) -> Wobble {
    Wobble::after_a_touch(SHAKE, on_the_left)
}
