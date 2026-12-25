//! Tells the physics where each solid thing is, before each of its steps.
//!
//! Avian works out the place of everything in the world for that, down to the wheels and the hands,
//! and does it again for every step. The physics only needs the few solid things. Bevy works out the
//! rest once in each frame, before it draws.
//!
//! So in a fixed step, the `GlobalTransform` of a thing that is not solid is the one of the last frame.

use avian3d::{
    physics_transform::{PhysicsTransformConfig, PhysicsTransformSystems},
    prelude::*,
};
use bevy::prelude::*;

/// Replaces the way of Avian. Add it after `PhysicsPlugins`.
pub(crate) struct PlacesPlugin;

impl Plugin for PlacesPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PhysicsTransformConfig {
            propagate_before_physics: false,
            ..default()
        })
        .add_systems(
            FixedPostUpdate,
            (place_what_stands_alone, place_what_hangs_on_something)
                .chain()
                .in_set(PhysicsSystems::Prepare)
                .before(PhysicsTransformSystems::TransformToPosition),
        );
    }
}

type StandsAlone = (With<Position>, Without<ChildOf>, Or<(Changed<Transform>, Added<Position>)>);

fn place_what_stands_alone(mut solid: Query<(&Transform, &mut GlobalTransform), StandsAlone>) {
    for (here, mut place) in &mut solid {
        place.set_if_neq(GlobalTransform::from(*here));
    }
}

type HangsOnSomething = (With<Position>, With<ChildOf>);

/// Such as a collider on a part of something. The game has very few of them, or none.
fn place_what_hangs_on_something(
    mut solid: Query<(Entity, &mut GlobalTransform), HangsOnSomething>,
    tree: TransformHelper,
) {
    for (entity, mut place) in &mut solid {
        if let Ok(now) = tree.compute_global_transform(entity) {
            place.set_if_neq(now);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    const THERE: Vec3 = Vec3::new(3.0, 5.0, -7.0);

    fn world_with_physics() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, PhysicsPlugins::default(), PlacesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)));
        app.finish();
        app.cleanup();
        app
    }

    fn solid() -> impl Bundle {
        (RigidBody::Static, Collider::cuboid(1.0, 1.0, 1.0), Transform::default())
    }

    fn move_there(app: &mut App, entity: Entity) {
        app.world_mut().get_mut::<Transform>(entity).unwrap().translation = THERE;
    }

    fn physics_place(app: &App, entity: Entity) -> Vec3 {
        app.world().get::<Position>(entity).unwrap().0
    }

    #[test]
    fn the_physics_sees_a_solid_thing_that_the_game_moved() {
        let mut app = world_with_physics();
        // A thing with a child is worked out in another way by Bevy.
        let wall = app.world_mut().spawn(solid()).with_child(Transform::default()).id();
        app.update();
        app.update();
        move_there(&mut app, wall);
        app.update();
        assert_eq!(physics_place(&app, wall), THERE);
    }

    #[test]
    fn the_physics_sees_a_solid_part_of_a_thing_that_moved() {
        let mut app = world_with_physics();
        let thing = app.world_mut().spawn(Transform::default()).id();
        let up = Transform::from_translation(Vec3::Y);
        let part = app.world_mut().spawn((solid(), ChildOf(thing))).insert(up).id();
        app.update();
        app.update();
        move_there(&mut app, thing);
        app.update();
        assert_eq!(physics_place(&app, part), THERE + Vec3::Y);
    }

    #[test]
    fn the_physics_does_not_wait_for_what_is_not_solid() {
        let mut app = world_with_physics();
        let thing = app.world_mut().spawn(Transform::default()).id();
        let hand = app.world_mut().spawn((Transform::default(), ChildOf(thing))).id();
        app.update();
        move_there(&mut app, thing);
        let place = |app: &App| app.world().get::<GlobalTransform>(hand).unwrap().translation();
        app.world_mut().run_schedule(FixedPostUpdate);
        assert_eq!(place(&app), Vec3::ZERO, "worked out before the physics");
        app.update();
        assert_eq!(place(&app), THERE, "worked out before the drawing");
    }
}
