//! Simple copies of the large things of the street, which only the water shows.
//!
//! The water moves, so nobody sees the fine model of a house in it. The game has a simpler model of
//! each house, for the player who is farther away. The engine draws a model only in its own range,
//! so the water needs a copy with another range.

use bevy::{
    camera::{
        primitives::Aabb,
        visibility::{RenderLayers, VisibilityRange},
    },
    prelude::*,
};

use crate::{
    finish::Finished,
    flora::{Leafy, Portrait},
    mirror::{Mirror, not_mirrored, only_mirrored},
};

/// From this size, from its middle to a corner, a thing has a copy, in metres. A car is large, a
/// motorbike is not.
const LARGE: f32 = 1.9;

/// What the water shows in place of this model. Nothing when the water shows the model itself.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Mirrored(pub(crate) Option<Entity>);

/// A copy that only the water shows.
#[derive(Component)]
pub(crate) struct WaterCopy;

/// Whether a model shows from where another one stops.
fn follows(nearer: &VisibilityRange, farther: &VisibilityRange) -> bool {
    nearer.end_margin.end > nearer.start_margin.start && farther.start_margin == nearer.end_margin
}

/// What decides whether a model has a copy.
type Model = (
    Entity,
    &'static VisibilityRange,
    &'static Aabb,
    &'static GlobalTransform,
    &'static ChildOf,
    Option<&'static RenderLayers>,
);
type Unknown = (Without<Mirrored>, Without<WaterCopy>);

/// Gives each large thing its copy, once the water mirrors the street.
pub(crate) fn make(
    mut commands: Commands,
    mirror: Res<Mirror>,
    fresh: Query<Model, Unknown>,
    models: Query<&Children>,
    ranges: Query<&VisibilityRange, Without<WaterCopy>>,
) {
    if !(mirror.is_on && mirror.shows_copies) {
        return;
    }
    for (thing, range, bounds, place, parent, layers) in &fresh {
        let is_simpler = |model: &Entity| ranges.get(*model).is_ok_and(|its| follows(range, its));
        let is_large = place.radius_vec3a(bounds.half_extents) > LARGE;
        // The water never shows the ground, but the mirrors of the bike do, and they need the real one.
        let is_mirrored = layers != Some(&not_mirrored());
        let simpler = models.get(parent.parent()).ok().filter(|_| is_large && is_mirrored);
        let copy = simpler.and_then(|models| models.iter().find(is_simpler)).map(|simpler| {
            let mut simpler = commands.entity(simpler);
            let mut copy = simpler.clone_and_spawn_with_opt_in(|cloner| {
                cloner
                    .allow::<(Mesh3d, Transform, ChildOf)>()
                    .allow::<(MeshMaterial3d<StandardMaterial>, MeshMaterial3d<Finished>)>()
                    .allow::<MeshMaterial3d<Leafy>>()
                    .allow::<MeshMaterial3d<Portrait>>();
            });
            copy.insert((
                Name::new("Copy in the water"),
                WaterCopy,
                only_mirrored(),
                range.clone(),
            ));
            copy.id()
        });
        commands.entity(thing).insert(Mirrored(copy));
    }
}

type Moved = (Changed<VisibilityRange>, Without<WaterCopy>);

/// A copy shows as far as the fine model, which changes with the tier.
pub(crate) fn follow(
    things: Query<(&Mirrored, &VisibilityRange), Moved>,
    mut copies: Query<&mut VisibilityRange, With<WaterCopy>>,
) {
    for (mirrored, range) in &things {
        if let Some(mut its) = mirrored.0.and_then(|copy| copies.get_mut(copy).ok()) {
            its.set_if_neq(range.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    #[test]
    fn a_house_has_a_simple_copy_that_only_the_water_shows_and_a_hen_and_the_ground_have_none() {
        let mut world = World::new();
        world.insert_resource(Mirror { is_on: true, shows_copies: true, ..default() });
        let mut meshes = Assets::<Mesh>::default();
        let [fine, simple] = [2.0, 1.0].map(|size| meshes.add(Cuboid::from_length(size)));
        let model = |mesh: &Handle<Mesh>, size: f32, from: f32, until: f32| {
            let bounds = Aabb::from_min_max(Vec3::splat(-size), Vec3::splat(size));
            (Mesh3d(mesh.clone()), bounds, VisibilityRange::abrupt(from, until))
        };
        let mut spawn = |size: f32| {
            let thing = world.spawn_empty().id();
            let near = world.spawn((model(&fine, size, 0.0, 50.0), ChildOf(thing))).id();
            world.spawn((model(&simple, size, 50.0, 150.0), ChildOf(thing)));
            near
        };
        let (house, hen, ground) = (spawn(4.0), spawn(0.2), spawn(30.0));
        world.entity_mut(ground).insert(not_mirrored());
        world.run_system_once(make).unwrap();
        assert_eq!(world.get::<Mirrored>(hen), Some(&Mirrored(None)));
        assert_eq!(world.get::<Mirrored>(ground), Some(&Mirrored(None)));
        let copy = world.get::<Mirrored>(house).unwrap().0.unwrap();
        assert_eq!(world.get::<Mesh3d>(copy).unwrap().0, simple);
        assert_eq!(world.get::<RenderLayers>(copy), Some(&only_mirrored()));

        let nearer = VisibilityRange::abrupt(0.0, 30.0);
        world.entity_mut(house).insert(nearer.clone());
        world.run_system_once(follow).unwrap();
        assert!(world.get::<VisibilityRange>(copy) == Some(&nearer));
    }
}
