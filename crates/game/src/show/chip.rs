//! Whether the graphics chip still prepares something. Each kind of surface has a program of its own, and
//! until that is ready, the chip leaves out all that needs it: a wall, a street or a whole town.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use bevy::{
    prelude::*,
    render::{Render, RenderApp, render_resource::PipelineCache},
};

/// Whether something waits for its program. The render world writes it.
#[derive(Resource, Clone, Default)]
pub(crate) struct Prepares(Arc<AtomicBool>);

impl Prepares {
    pub(crate) fn is_busy(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Watches the chip, where there is one.
pub(crate) fn watch(app: &mut App) {
    let prepares = Prepares::default();
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.insert_resource(prepares.clone()).add_systems(Render, look);
    }
    app.insert_resource(prepares);
}

fn look(cache: Option<Res<PipelineCache>>, prepares: Res<Prepares>) {
    let waits = cache.is_some_and(|cache| cache.waiting_pipelines().next().is_some());
    prepares.0.store(waits, Ordering::Relaxed);
}
