//! Dogs, goats and hens beside the streets. Free of any engine.
//!
//! Most of those without an owner run from people. Some attack: dogs and goats run after bikes and
//! bite, and hens go for people. Rarely, one becomes a friend of the player. Those with an owner stay
//! beside them.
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
mod fright;
pub(crate) mod homes;
mod nature;
#[cfg(test)]
mod natures_tests;
mod phase;
pub(crate) mod plane;
mod prey;
#[cfg(test)]
mod tests;

pub use animal::{Animal, WARNING, farthest};
pub use beast::Beast;
pub use homes::{Home, homes, walls};
pub use nature::Nature;
pub use phase::{Event, Phase};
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
