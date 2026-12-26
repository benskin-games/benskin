//! All patches, in two meshes: one for what stands still, and one for what moves.
//!
//! The chip draws see-through things in the order of their distance, so patches of different shapes
//! would each cost a draw call, and so would two of the same shape with something between them.
//! The first mesh also holds the patches a little out of view, so that it does not change with each patch
//! that comes or goes: to make it takes time, and so does to hand it to the chip.

use bevy::{
    asset::RenderAssetUsages, camera::visibility::NoFrustumCulling, ecs::entity::EntityHashMap,
    prelude::*, transform::TransformSystems,
};

use crate::{mirror::not_mirrored, travel::Stays};

use super::Patches;

/// A patch that starts this far behind the player is not drawn, in metres. It is more than half the
/// width of the largest building.
const BEHIND: f32 = 14.0;
/// What stands still is in its mesh from this much further away, in metres. The shader shows nothing of it
/// there.
const MARGIN: f32 = 15.0;

/// The patch of something, around its own origin.
#[derive(Component, Debug)]
#[require(Transform, Visibility)]
pub(crate) struct Lying {
    pub(crate) mesh: Handle<Mesh>,
    /// Up to how far it shows, in metres.
    pub(crate) reach: f32,
    pub(crate) moves: bool,
}

/// Draws every [`Lying`].
pub(super) fn plugin(app: &mut App) {
    // After everything has its place for this frame, or a patch would trail behind its rider.
    app.add_systems(PostStartup, prepare)
        .add_systems(PostUpdate, draw.after(TransformSystems::Propagate));
}

/// A mesh that shows many patches, and what is in it now.
#[derive(Component, Default)]
#[require(Stays)]
struct Together {
    moves: bool,
    /// Where each one lies, and how far it shows.
    shown: EntityHashMap<(GlobalTransform, f32)>,
}

fn prepare(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, patches: Res<Patches>) {
    for moves in [false, true] {
        commands.spawn((
            Name::new("Patches"),
            Together { moves, ..default() },
            // A mesh with nothing in it makes the engine warn, so a hidden square waits for the first patch.
            super::look(meshes.add(Rectangle::default()), &patches),
            NoFrustumCulling,
            // The water does not show the ground that they lie on.
            not_mirrored(),
            Visibility::Hidden,
        ));
    }
}

/// Whether this camera can see a patch there.
fn is_seen(at: Vec3, reach: f32, camera: &Transform) -> bool {
    is_close(at, reach, 0.0, camera)
}

/// Whether this camera sees a patch there, or may after it moves by `margin` metres.
fn is_close(at: Vec3, reach: f32, margin: f32, camera: &Transform) -> bool {
    let to = at - camera.translation;
    to.length() < reach + margin && camera.forward().dot(to) > -BEHIND - margin
}

fn draw(
    camera: Single<&Transform, crate::mirror::Eye>,
    lying: Query<(Entity, &Lying, &GlobalTransform, &InheritedVisibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut all: Query<(&mut Together, &Mesh3d, &mut Visibility)>,
) {
    for (mut together, drawn, mut visibility) in &mut all {
        let margin = if together.moves { 0.0 } else { MARGIN };
        let mut near = EntityHashMap::default();
        let (mut is_any_seen, mut is_new) = (false, false);
        for (entity, patch, place, visibility) in &lying {
            let at = place.translation();
            let is_near = is_close(at, patch.reach, margin, &camera);
            if patch.moves != together.moves || !visibility.get() || !is_near {
                continue;
            }
            let here = (*place, patch.reach);
            if is_seen(at, patch.reach, &camera) {
                is_any_seen = true;
                is_new |= together.shown.get(&entity) != Some(&here);
            }
            near.insert(entity, here);
        }
        visibility.set_if_neq(if is_any_seen { Visibility::Inherited } else { Visibility::Hidden });
        // Something that broke or drove off takes its patch with it.
        let is_gone = |(entity, here): (&Entity, &(GlobalTransform, f32))| {
            !lying.get(*entity).is_ok_and(|(_, patch, place, visibility)| {
                visibility.get() && (*place, patch.reach) == *here
            })
        };
        if !is_any_seen || !is_new && !together.shown.iter().any(is_gone) {
            continue;
        }
        let shapes = near.iter().filter_map(|(&entity, &(place, reach))| {
            let (_, patch, ..) = lying.get(entity).ok()?;
            let shape = meshes.get(&patch.mesh)?.clone();
            let count = shape.count_vertices();
            // `patch.wesl` lets it fade out before it goes.
            let shape = shape
                .with_inserted_attribute(
                    Mesh::ATTRIBUTE_UV_0,
                    vec![place.translation().xz().to_array(); count],
                )
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![[reach, 0.0]; count]);
            Some(shape.transformed_by(place.compute_transform()))
        });
        let mesh = shapes.reduce(|mut all, patch| {
            // Every patch has the same kinds of corners.
            let _ = all.merge(&patch);
            all
        });
        together.shown = near;
        let Some(mut mesh) = mesh else { continue };
        mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
        // The handle is ours, so the mesh is always there.
        let _ = meshes.insert(drawn.id(), mesh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many corners each mesh of patches has: of what stands still, and of what moves.
    fn corners(app: &mut App) -> [usize; 2] {
        let mut all = app.world_mut().query::<(&Together, &Mesh3d, &Visibility)>();
        let meshes = app.world().resource::<Assets<Mesh>>();
        let mut corners = [0; 2];
        for (together, mesh, visibility) in all.iter(app.world()) {
            if *visibility != Visibility::Hidden {
                let mesh = meshes.get(&mesh.0).unwrap();
                corners[usize::from(together.moves)] = mesh.count_vertices();
            }
        }
        corners
    }

    /// The game with a camera that looks along `-z`, and a patch that stands still at each of these places.
    fn with_patches(ahead: &[f32]) -> (App, Entity, usize) {
        let mut app = App::new();
        app.add_plugins(TransformPlugin);
        app.init_resource::<Assets<Mesh>>().init_resource::<Assets<super::super::Paint>>();
        app.add_systems(Startup, super::super::prepare).add_plugins(plugin);
        let camera = app.world_mut().spawn((Camera3d::default(), Transform::default())).id();
        let shape = super::super::round_patch();
        let one = shape.count_vertices();
        let shape = app.world_mut().resource_mut::<Assets<Mesh>>().add(shape);
        for &ahead in ahead {
            let patch = Lying { mesh: shape.clone(), reach: 70.0, moves: false };
            let place = Transform::from_xyz(0.0, 0.0, -ahead);
            let patch = app.world_mut().spawn((patch, place)).id();
            app.world_mut().entity_mut(patch).insert(InheritedVisibility::VISIBLE);
        }
        app.update();
        (app, camera, one)
    }

    /// When the mesh of what stands still was made.
    fn made(app: &mut App) -> u32 {
        let mut all = app.world_mut().query::<Ref<Together>>();
        all.iter(app.world()).find(|it| !it.moves).unwrap().last_changed().get()
    }

    #[test]
    fn the_mesh_of_what_stands_still_waits_until_a_patch_is_missing() {
        let (mut app, camera, one) = with_patches(&[5.0, 80.0, 90.0]);
        assert_eq!(corners(&mut app), [2 * one, 0], "one is a little out of view");
        let before = made(&mut app);
        let look_from = |app: &mut App, z: f32| {
            app.world_mut().get_mut::<Transform>(camera).unwrap().translation.z = z;
            app.update();
        };
        look_from(&mut app, -12.0);
        assert_eq!(made(&mut app), before);
        look_from(&mut app, -25.0);
        assert_ne!(made(&mut app), before);
        assert_eq!(corners(&mut app), [3 * one, 0]);
    }

    #[test]
    fn a_patch_goes_with_the_thing_on_it() {
        let (mut app, _, one) = with_patches(&[5.0, 10.0]);
        let mut lying = app.world_mut().query_filtered::<Entity, With<Lying>>();
        let gone = lying.iter(app.world()).next().unwrap();
        app.world_mut().despawn(gone);
        app.update();
        assert_eq!(corners(&mut app), [one, 0]);
    }

    #[test]
    fn many_patches_make_two_meshes_that_hide_when_nobody_sees_them() {
        let mut app = App::new();
        app.add_plugins(TransformPlugin);
        app.init_resource::<Assets<Mesh>>().init_resource::<Assets<super::super::Paint>>();
        app.add_systems(Startup, super::super::prepare).add_plugins(plugin);
        let camera = app.world_mut().spawn((Camera3d::default(), Transform::default())).id();
        let shape = super::super::round_patch();
        let one = shape.count_vertices();
        let shape = app.world_mut().resource_mut::<Assets<Mesh>>().add(shape);
        let places = [(5.0, false), (15.0, false), (90.0, false), (9.0, true)];
        for (ahead, moves) in places {
            let patch = Lying { mesh: shape.clone(), reach: 70.0, moves };
            app.world_mut().spawn((patch, Transform::from_xyz(0.0, 0.0, -ahead)));
        }
        // The visibility of the engine is not part of this small app.
        let mut lying = app.world_mut().query_filtered::<&mut InheritedVisibility, With<Lying>>();
        for mut visibility in lying.iter_mut(app.world_mut()) {
            *visibility = InheritedVisibility::VISIBLE;
        }
        app.update();
        assert_eq!(corners(&mut app), [2 * one, one]);

        app.world_mut().get_mut::<Transform>(camera).unwrap().translation.z = 200.0;
        app.update();
        assert_eq!(corners(&mut app), [0, 0]);
    }

    #[test]
    fn a_patch_behind_the_player_is_not_drawn() {
        let camera = Transform::IDENTITY;
        assert!(is_seen(Vec3::NEG_Z * 20.0, 30.0, &camera));
        assert!(is_seen(Vec3::Z * 5.0, 30.0, &camera), "it may reach forward");
        assert!(!is_seen(Vec3::Z * 20.0, 30.0, &camera));
        assert!(!is_seen(Vec3::NEG_Z * 31.0, 30.0, &camera));
    }
}
