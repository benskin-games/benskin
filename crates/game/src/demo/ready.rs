//! When the player can see the demo. Before that, a crash or a thief would come and go unseen: the
//! first frames wait for the models, and for what the graphics chip needs to draw them.

use bevy::prelude::*;

use crate::{chip::Prepares, town_view::Veil};

/// So many frames in a row with nothing left to prepare, because each new model may need more.
const CALM_FRAMES: u32 = 10;

/// How many frames in a row had nothing left to prepare.
#[derive(Resource, Default)]
pub(super) struct Calm(u32);

/// Run condition: the player sees everything. Once true, it stays true.
pub(super) fn is_ready(calm: Res<Calm>) -> bool {
    calm.0 >= CALM_FRAMES
}

pub(super) fn add(app: &mut App) {
    app.init_resource::<Calm>().add_systems(First, count.run_if(not(is_ready)));
}

fn count(prepares: Option<Res<Prepares>>, veil: Option<Res<Veil>>, mut calm: ResMut<Calm>) {
    let is_hidden = veil.is_some_and(|veil| veil.darkness() > 0.0);
    let waits = is_hidden || prepares.is_some_and(|it| it.is_busy());
    calm.0 = if waits { 0 } else { calm.0 + 1 };
}
