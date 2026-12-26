//! What a rule puts somewhere else is there at once.
//!
//! Between two steps, the picture shows everything on its way from one place to the next. A car that
//! comes back 300 m away would race through the town for a moment.

use avian3d::prelude::TransformInterpolation;
use bevy::prelude::*;
use bevy_transform_interpolation::{
    RotationEasingState, TransformEasingSystems, TranslationEasingState,
};

/// Nothing goes as far as this in one step, in metres: it would be 190 metres per second.
const LEAP: f32 = 3.0;

pub(super) struct LeapsPlugin;

impl Plugin for LeapsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedLast, land.after(TransformEasingSystems::UpdateEnd));
    }
}

type Eased = (&'static mut TranslationEasingState, Option<&'static mut RotationEasingState>);

fn land(mut all: Query<Eased, With<TransformInterpolation>>) {
    for (mut at, looks) in &mut all {
        let leaps =
            at.start.zip(at.end).is_some_and(|(from, to)| from.distance_squared(to) > LEAP * LEAP);
        if leaps {
            at.start = None;
            if let Some(mut looks) = looks {
                looks.start = None;
            }
        }
    }
}
