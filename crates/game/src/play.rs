//! What moves: the bike, the people, the traffic and what they do. It calls the rules of `crates/sim`,
//! and never what draws.

pub mod bike;
pub mod bindings;
pub mod bumps;
pub mod busy;
pub mod cars;
pub mod chase;
pub mod client;
pub mod crossing;
pub mod daylight;
pub mod edge;
pub(crate) mod footing;
pub mod ground;
pub mod hazard;
pub mod headlamp;
pub mod look;
pub mod on_foot;
pub(crate) mod one_thread;
pub mod parts;
pub mod pieces;
pub(crate) mod places;
pub mod police;
pub mod rides;
pub mod rivals;
pub mod runaway;
pub mod second_client;
pub mod soak;
pub mod speech;
pub mod stir;
pub mod strangers;
pub mod street;
pub mod theft;
pub mod touch;
pub mod watering;
pub mod weather;
pub(crate) mod work;
