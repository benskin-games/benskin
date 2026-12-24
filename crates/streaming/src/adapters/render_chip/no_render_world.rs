//! Stands in for the render world in an app that has none.

use std::sync::{
    Mutex, PoisonError,
    mpsc::{Receiver, Sender},
};

use bevy::ecs::{resource::Resource, system::ResMut};

use super::link::{FromRender, ToRender};

/// Stands in for the render world when there is none, as in a test without a graphics chip:
/// every texture is whole at once.
#[derive(Resource)]
pub struct NoRenderWorld {
    from_main: Mutex<Receiver<ToRender>>,
    to_main: Mutex<Sender<FromRender>>,
}

impl NoRenderWorld {
    /// `link` is the render end of a [`Link`].
    #[must_use]
    pub fn new(link: (Receiver<ToRender>, Sender<FromRender>)) -> Self {
        Self { from_main: Mutex::new(link.0), to_main: Mutex::new(link.1) }
    }

    /// Gives the link back, for a render world that arrived later.
    #[must_use]
    pub fn into_link(self) -> (Receiver<ToRender>, Sender<FromRender>) {
        let from_main = self.from_main.into_inner().unwrap_or_else(PoisonError::into_inner);
        let to_main = self.to_main.into_inner().unwrap_or_else(PoisonError::into_inner);
        (from_main, to_main)
    }
}

/// Answers every texture as whole, while no render world has taken the link.
pub fn answer_at_once(world: Option<ResMut<NoRenderWorld>>) {
    let Some(mut world) = world else {
        return;
    };
    let world = &mut *world;
    let from_main = world.from_main.get_mut().unwrap_or_else(PoisonError::into_inner);
    let to_main = world.to_main.get_mut().unwrap_or_else(PoisonError::into_inner);
    answer_whole(from_main, to_main);
}

/// Answers every texture that waits on the render end of a [`Link`] as whole.
pub fn answer_whole(from_main: &Receiver<ToRender>, to_main: &Sender<FromRender>) {
    for message in from_main.try_iter() {
        if let ToRender::Begin(job) = message {
            let _ = to_main.send(FromRender::Whole(job.image));
        }
    }
}
