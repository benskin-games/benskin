//! Animals who come to a puddle: most of them drink, and the pig plays in the mud. Free of any
//! engine.
//!
//! Places are `x`, `z` on the ground, in metres. Times are in seconds and speeds in metres per
//! second.
//!
//! An animal waits beside the road, goes to the water when no bike comes, and goes back. It runs
//! away early enough when a bike comes, and nobody ever rides over it. So nothing here costs money,
//! slows a bike or hurts anyone.

mod bank;
mod guest;
#[cfg(test)]
mod tests;
mod visitor;

pub use bank::{Bank, Grounds};
pub use guest::Guest;
pub(crate) use visitor::beside;
pub use visitor::{PLAY, Passing, Phase, Visitor};
