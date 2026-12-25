//! When the player can see the demo. Before that, a crash or a thief would come and go unseen: the
//! first frames wait for the models, and for what the graphics chip needs to draw them.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use bevy::{
    prelude::*,
    render::{Render, RenderApp, render_resource::PipelineCache},
};

use crate::town_view::{Files, Making};

/// So many frames in a row with nothing left to prepare, because each new model may need more.
const CALM_FRAMES: u32 = 10;

/// Whether the graphics chip still prepares something. The render world writes it.
#[derive(Resource, Clone, Default)]
struct Prepares(Arc<AtomicBool>);

/// How many frames in a row had nothing left to prepare.
#[derive(Resource, Default)]
pub(super) struct Calm(u32);

/// Run condition: the player sees everything. Once true, it stays true.
pub(super) fn is_ready(calm: Res<Calm>) -> bool {
    calm.0 >= CALM_FRAMES
}

pub(super) fn add(app: &mut App) {
    let prepares = Prepares::default();
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.insert_resource(prepares.clone()).add_systems(Render, look_at_the_chip);
    }
    app.insert_resource(prepares)
        .init_resource::<Calm>()
        .add_systems(First, count.run_if(not(is_ready)));
}

fn look_at_the_chip(cache: Res<PipelineCache>, prepares: Res<Prepares>) {
    prepares.0.store(cache.waiting_pipelines().next().is_some(), Ordering::Relaxed);
}

fn count(
    prepares: Res<Prepares>,
    (files, looks): (Option<Res<Files>>, Option<Res<Making>>),
    mut calm: ResMut<Calm>,
) {
    let waits = files.is_some() || looks.is_some() || prepares.0.load(Ordering::Relaxed);
    calm.0 = if waits { 0 } else { calm.0 + 1 };
}
