//! All patches, in two meshes: one for what stands still, and one for what moves.
//!
//! The chip draws see-through things in the order of their distance, so patches of different shapes
//! would each cost a draw call, and so would two of the same shape with something between them.
//! The first mesh changes only when a patch comes into view or leaves it.

use bevy::{
    asset::RenderAssetUsages, camera::visibility::NoFrustumCulling, prelude::*,
    transform::TransformSystems,
};

use crate::{mirror::not_mirrored, travel::Stays};

use super::Patches;

/// A patch that starts this far behind the player is not drawn, in metres. It is more than half the
/// width of the largest building.
const BEHIND: f32 = 14.0;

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
    /// With how far each one shows.
    shown: Vec<(Entity, GlobalTransform, f32)>,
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
    let to = at - camera.translation;
    to.length() < reach && camera.forward().dot(to) > -BEHIND
}

fn draw(
    camera: Single<&Transform, crate::mirror::Eye>,
    lying: Query<(Entity, &Lying, &GlobalTransform, &InheritedVisibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut all: Query<(&mut Together, &Mesh3d, &mut Visibility)>,
) {
    for (mut together, drawn, mut visibility) in &mut all {
        let seen: Vec<_> = lying
            .iter()
            .filter(|(_, patch, place, visibility)| {
                patch.moves == together.moves
                    && visibility.get()
                    && is_seen(place.translation(), patch.reach, &camera)
            })
            .map(|(entity, patch, place, _)| (entity, *place, patch.reach))
            .collect();
        if seen == together.shown {
            continue;
        }
        let shapes = seen.iter().filter_map(|&(entity, place, reach)| {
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
        together.shown = seen;
        let Some(mut mesh) = mesh else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
        visibility.set_if_neq(Visibility::Inherited);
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
