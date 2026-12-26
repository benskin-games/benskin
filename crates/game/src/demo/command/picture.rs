//! `--picture`: one picture of the demo, for whoever cannot sit in front of it.

use std::{path::PathBuf, time::Duration};

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
};

use crate::demo::ready::is_ready;

/// How long the demo runs before the picture, when nobody says it, in seconds.
const USUAL: f32 = 5.0;

/// A slow machine draws the end before the picture in short steps, or it would miss what lives for a
/// moment, such as the splash of a drop. In seconds: from when on, and how short.
const CAREFUL_FROM: f32 = 0.4;
const SHORT_STEP: f32 = 1.0 / 30.0;

/// A picture to take.
#[derive(Resource, Debug, Clone, PartialEq)]
pub(crate) struct Picture {
    path: PathBuf,
    /// In seconds of the game, once the player sees everything.
    left: f32,
    /// Whether it is on its way.
    asked: bool,
}

impl Picture {
    pub(super) fn new(path: PathBuf, after: Option<f32>) -> Self {
        Self { path, left: after.unwrap_or(USUAL), asked: false }
    }

    /// Takes the picture, then stops the game.
    pub(crate) fn plan(self, app: &mut App) {
        app.insert_resource(self).add_systems(Last, take.run_if(is_ready));
    }
}

fn take(
    mut commands: Commands,
    (time, real): (Res<Time>, Res<Time<Real>>),
    mut clock: ResMut<Time<Virtual>>,
    mut picture: ResMut<Picture>,
) {
    if picture.asked {
        return;
    }
    // The large map stops the ride, and its clock.
    picture.left -= if clock.is_paused() { real.delta_secs() } else { time.delta_secs() };
    if picture.left < CAREFUL_FROM {
        clock.set_max_delta(Duration::from_secs_f32(SHORT_STEP));
    }
    if picture.left > 0.0 {
        return;
    }
    picture.asked = true;
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(picture.path.clone()))
        .observe(|_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
            exit.write(AppExit::Success);
        });
}
