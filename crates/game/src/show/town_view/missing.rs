//! For the test in `tests/ride_past`, which has a program of its own and so sees only what is public.

use bevy::{ecs::system::RunSystemOnce, prelude::*};

use super::{Dressed, FarTowns, Loading, far, near};
use crate::{mirror::Eye, quality::QualityChoice, town_look::Look};

/// What the camera can see that is not there yet. It looks at the far town up to `far_enough`, in metres.
#[doc(hidden)]
pub fn missing(world: &mut World, far_enough: f32) -> Vec<String> {
    let find = move |things: Query<(&Look, &GlobalTransform, Has<Dressed>)>,
                     camera: Single<&Transform, Eye>,
                     (far, loading): (Res<FarTowns>, Res<Loading>),
                     choice: Res<QualityChoice>| {
        let level = choice.level();
        let eye = camera.translation;
        let mut missing: Vec<String> = things
            .iter()
            .filter(|(look, at, is_there)| {
                let look = look.on(level);
                let seen = look.last_seen(level).unwrap_or(look.reach(level).middle);
                // Bridges are always there, however far. The haze hides what comes later than the start.
                !is_there && at.translation().distance(eye) < seen.min(near::AT_THE_START)
            })
            .map(|(look, at, _)| format!("{look:?} {:.0} m away", at.translation().distance(eye)))
            .collect();
        let until = far::far_until(level).min(far_enough);
        let near = loading.looks_near(eye.xz(), until);
        if !far.has_the_nearest(eye.xz(), until, |look| near.contains(look)) {
            missing.push("a far part of the town".into());
        }
        missing
    };
    world.run_system_once(find).unwrap_or_else(|error| vec![format!("nobody can look: {error}")])
}
