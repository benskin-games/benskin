//! Android entry point for Benskin.

use bevy::prelude::*;

/// Starts Benskin on Android.
#[bevy_main]
pub fn main() -> AppExit {
    benskin::app::main()
}
