//! Who has the mouse: the ride, where it turns the camera, or the page over the ride.

use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{
    look::{Captured, LookInput},
    settings_page::Page,
};

/// Hides the pointer and keeps it in the window, or gives it back to the player.
pub(super) fn capture(cursor: &mut CursorOptions, captured: bool) {
    cursor.grab_mode = if captured { CursorGrabMode::Locked } else { CursorGrabMode::None };
    cursor.visible = !captured;
}

/// Frees the mouse for whatever page covers the ride, and takes it back when the ride goes on.
///
/// Escape opens the settings to free the mouse, so after them it stays free until the next click.
///
/// It looks at the page and not at what opened it, so that no new page can forget the pointer.
pub(super) fn share_with_the_page(
    page: Option<Res<Page>>,
    window: Single<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
    (mut captured, mut look): (ResMut<Captured>, ResMut<LookInput>),
    mut takes_back: Local<bool>,
) {
    let covered = page.as_ref().is_some_and(|page| page.covers_the_ride());
    let in_the_settings = page.is_some_and(|page| page.is_open());
    let (window, mut cursor) = window.into_inner();
    if covered && captured.0 {
        *takes_back = true;
        captured.0 = false;
        capture(&mut cursor, false);
        // Nobody reads the mouse behind a page, and its last move would turn the camera on and on.
        *look = LookInput::default();
    }
    if in_the_settings {
        *takes_back = false;
    } else if !covered && std::mem::take(&mut *takes_back) && window.focused {
        captured.0 = true;
        capture(&mut cursor, true);
    }
}
