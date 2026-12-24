//! Fills the screen when the player asks for it on the settings page. Every start is in a window,
//! so nothing here is saved.

use bevy::{
    ecs::system::NonSendMarker,
    input::touch::Touches,
    prelude::*,
    window::{MonitorSelection, PrimaryWindow, WindowMode},
    winit::WINIT_WINDOWS,
};

/// How long the system may take to do what the player asked, in seconds. macOS moves the window
/// for almost a second, and a browser answers later than the frame that asks.
const PATIENCE: f32 = 2.0;

/// Whether the player wants the game to fill the screen.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fullscreen(pub bool);

/// Lets the player choose between a window and the whole screen.
pub struct FullscreenPlugin;

impl Plugin for FullscreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fullscreen>().add_systems(Update, follow);
    }
}

/// Whether this device has both a window and a full screen. The Android app always fills the
/// screen, and Safari on an iPhone never lets a page do so: asking there would stop the game.
#[must_use]
pub fn platform_offers() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|window| window.document())
            .is_some_and(|document| document.fullscreen_enabled())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        cfg!(not(target_os = "android"))
    }
}

/// Gives the window the mode that the player wants, then checks what the system made of it.
fn follow(
    mut wanted: ResMut<Fullscreen>,
    touches: Res<Touches>,
    window: Single<(Entity, &mut Window), With<PrimaryWindow>>,
    time: Res<Time<Real>>,
    mut apart: Local<f32>,
    // `WINIT_WINDOWS` is only filled on the main thread.
    _: NonSendMarker,
) {
    // A browser only fills the screen after a finger has left it, not while it is down.
    if touches.iter().next().is_some() {
        return;
    }
    let (entity, mut window) = window.into_inner();
    let mode = if wanted.0 {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
    if window.mode != mode {
        window.mode = mode;
        *apart = 0.0;
        return;
    }
    let real = WINIT_WINDOWS.with_borrow(|windows| {
        windows.get_window(entity).map(|window| window.fullscreen().is_some())
    });
    if let Some(corrected) = correct(wanted.0, real, &mut apart, time.delta_secs()) {
        wanted.0 = corrected;
    }
}

/// What the setting must say when the window stays different from it: a browser refused, or the
/// player left with Escape or a button of the system. `real` is `None` without a window.
fn correct(wanted: bool, real: Option<bool>, apart: &mut f32, seconds: f32) -> Option<bool> {
    let Some(real) = real.filter(|real| *real != wanted) else {
        *apart = 0.0;
        return None;
    };
    *apart += seconds;
    (*apart > PATIENCE).then_some(real)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_that_stays_different_corrects_the_setting() {
        for wanted in [false, true] {
            let mut apart = 0.0;
            assert_eq!(correct(wanted, Some(!wanted), &mut apart, 1.5), None);
            assert_eq!(correct(wanted, Some(!wanted), &mut apart, 1.5), Some(!wanted));
        }
    }

    #[test]
    fn a_window_that_follows_in_time_changes_nothing() {
        let mut apart = 0.0;
        assert_eq!(correct(true, Some(false), &mut apart, 1.5), None);
        assert_eq!(correct(true, Some(true), &mut apart, 1.5), None);
        assert_eq!(correct(true, Some(false), &mut apart, 1.5), None);
    }
}
