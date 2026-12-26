//! Animals who live beside the streets and never go on a road: cats, ducks, egrets, donkeys, a
//! camel, and the zebus and goats of a cattle market. Free of any engine.
//!
//! Places are `x`, `z` on the ground, in metres. Times are in seconds and speeds in metres per
//! second.
//!
//! An animal stands, strolls to another place of its own ground, and runs there when a bike comes. A cat or
//! a bird also runs from the driver on foot.
//! Nobody ever rides over it. So nothing here costs money, slows a bike or hurts anyone, and a slow
//! device can leave them all out.

mod animal;
mod home;
mod kind;
mod market;
#[cfg(test)]
mod tests;

pub use animal::Animal;
pub use home::{Home, homes};
pub use kind::Kind;
