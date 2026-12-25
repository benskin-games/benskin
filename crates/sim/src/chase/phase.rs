//! What an animal does, and what it did just now.

use super::Place;

/// What just happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The animal starts to run after this one.
    Chases(u64),
    /// The animal bites this one.
    Bites(u64),
    /// The animal is a friend of this one from now on.
    Befriends(u64),
}

/// What an animal does now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// It is at home, and leaves everyone in peace for this much longer.
    Rests(f32),
    /// It stands and looks at someone, for this long.
    Watches(u64, f32),
    /// It runs after someone, for this long.
    Chases(u64, f32),
    /// It holds on to someone, for this long.
    Bites(u64, f32),
    /// It runs away from a noise here, for this much longer.
    Flees(Place, f32),
    /// It runs from someone who came from here, or has kept away for this long.
    Shies(Place, f32),
    /// It looks at the player, and has trusted them more and more for this long.
    Meets(f32),
    /// It goes with the player, whom it has not seen for this long.
    Follows(f32),
    /// It goes home.
    Returns,
}
