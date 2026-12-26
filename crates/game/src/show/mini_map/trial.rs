//! What `just demo map` needs: a driver who has been to places, and a map that opens by itself.

use bevy::prelude::*;

use super::{Large, Store, remember, window::build};

/// Gives the driver what this text says about each map.
pub(crate) fn learn(world: &mut World, text: &str) {
    let Some(store) = world.get_resource::<Store>() else { return };
    // Nothing can go wrong in the memory of a demo.
    let _ = store.0.save(text);
    let _ = world.run_system_cached(remember);
    let _ = world.run_system_cached(build);
}

/// Shows this much of the open map: pixels for each metre, around a place on the map where he is.
pub(crate) fn look(world: &mut World, scale: f32, at: Vec2) {
    if let Some(mut large) = world.get_resource_mut::<Large>() {
        (large.scale, large.at) = (scale, at);
    }
}
