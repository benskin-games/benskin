//! What the game runs on.

use benskin_sim::quality::Platform;

/// The platform of this device. A browser on a computer draws as much as the installed game does.
#[must_use]
pub fn this_platform() -> Platform {
    let built_for = Platform::of_this_build();
    if built_for == Platform::Browser && has_a_mouse() { Platform::Computer } else { built_for }
}

/// Whether the main way to point is a mouse or a touchpad. On a phone or a tablet it is a finger.
/// A browser may hide the name of the system, but it answers this.
#[cfg(target_arch = "wasm32")]
fn has_a_mouse() -> bool {
    web_sys::window()
        .and_then(|window| window.match_media("(hover: hover) and (pointer: fine)").ok()?)
        .is_some_and(|answer| answer.matches())
}

#[cfg(not(target_arch = "wasm32"))]
fn has_a_mouse() -> bool {
    false
}
