//! What a rider sees of the last map after a ride over a gate, until the next map shows the same.
//!
//! The ground and the far houses are large meshes, which the next map makes again on other threads. For
//! some frames, those of the last map stay in their place. Both are the same shapes at the same places,
//! so nobody sees which one is in front.

use bevy::{
    camera::visibility::{VisibilityRange, VisibilitySystems},
    light::NotShadowCaster,
    prelude::*,
};

use crate::{
    finish::Finished,
    mirror::{Eye, not_mirrored},
    town_view::{FarTown, Loading, Together},
    travel::{Over, RidesOver},
    wet::Wet,
};

/// The new ground needs this many frames to have all its shapes near the player.
const FRAMES: u16 = 60;
/// After this many, the far houses go too, whatever is still on its way.
const AT_LAST: u16 = 900;

/// The new ground is flat and pale for so many frames, until its first shapes are there. Nobody sees it
/// before that.
const WAITS: u16 = 3;

/// Ground of the next map that nobody sees yet.
#[derive(Component)]
struct Waits;

/// Shows until the next map has its own.
#[derive(Component)]
pub(crate) struct Lingers {
    frames: u16,
    is_ground: bool,
}

/// Keeps the ground and the far town over a gate.
pub(crate) struct LingersPlugin;

impl Plugin for LingersPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(RidesOver, linger)
            .add_systems(Last, go)
            .add_systems(PostUpdate, wait.before(VisibilitySystems::VisibilityPropagate));
    }
}

type Seen<M> = (
    &'static GlobalTransform,
    &'static ViewVisibility,
    &'static Mesh3d,
    &'static MeshMaterial3d<M>,
    Option<&'static VisibilityRange>,
);

type FarHouses = Or<(With<FarTown>, With<Together>)>;

fn linger(
    mut commands: Commands,
    over: Res<Over>,
    ground: Query<Seen<Wet>, Without<Lingers>>,
    houses: Query<Seen<Finished>, FarHouses>,
) {
    for (at, seen, mesh, paint, range) in &ground {
        if seen.get() {
            let place = over.moved(&at.compute_transform());
            let look = (Name::new("Last ground"), mesh.clone(), paint.clone(), place);
            stay(commands.spawn(look), range, true);
        }
    }
    for (at, seen, mesh, paint, range) in &houses {
        if seen.get() {
            let place = over.moved(&at.compute_transform());
            let look = (Name::new("Last far town"), mesh.clone(), paint.clone(), place);
            stay(commands.spawn(look), range, false);
        }
    }
}

type NewGround = (With<MeshMaterial3d<Wet>>, Without<Lingers>);

fn wait(
    mut commands: Commands,
    last: Query<&Lingers>,
    mut ground: Query<(Entity, &mut Visibility, Has<Waits>), NewGround>,
    mut waits: Local<bool>,
) {
    let is_new = last.iter().any(|it| it.is_ground && it.frames < WAITS);
    if !is_new && !std::mem::replace(&mut *waits, is_new) {
        return;
    }
    *waits = is_new;
    for (entity, mut seen, is_waiting) in &mut ground {
        if is_new && !is_waiting && *seen != Visibility::Hidden {
            *seen = Visibility::Hidden;
            commands.entity(entity).insert(Waits);
        } else if !is_new && is_waiting {
            *seen = Visibility::Inherited;
            commands.entity(entity).remove::<Waits>();
        }
    }
}

fn stay(mut look: EntityCommands, range: Option<&VisibilityRange>, is_ground: bool) {
    look.insert((Lingers { frames: 0, is_ground }, NotShadowCaster, not_mirrored()));
    if let Some(range) = range {
        look.insert(range.clone());
    }
}

fn go(
    mut commands: Commands,
    loading: Option<Res<Loading>>,
    eyes: Query<(), Eye>,
    mut last: Query<(Entity, &mut Lingers)>,
) {
    let has_houses = loading.is_none_or(|it| it.far_is_done()) || eyes.is_empty();
    for (entity, mut it) in &mut last {
        it.frames += 1;
        let is_new_there = it.frames > FRAMES && (it.is_ground || has_houses);
        if is_new_there || it.frames > AT_LAST {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_stays_goes_once_the_new_one_had_time() {
        let mut app = App::new();
        app.add_plugins(LingersPlugin);
        let ground = app.world_mut().spawn(Lingers { frames: 0, is_ground: true }).id();
        for _ in 0..FRAMES {
            app.update();
        }
        assert!(app.world().get_entity(ground).is_ok());
        app.update();
        assert!(app.world().get_entity(ground).is_err());
    }
}
