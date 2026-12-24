//! The patches of everything that stands still, in one mesh.
//!
//! The chip draws see-through things in the order of their distance, so patches of different shapes
//! would each cost a draw call. Together they cost one. The mesh changes only when a patch comes
//! into view or leaves it.

use bevy::{
    asset::RenderAssetUsages, camera::visibility::NoFrustumCulling, prelude::*,
    transform::TransformSystems,
};

use super::Patches;

/// A patch that starts this far behind the player is not drawn, in metres. It is more than half the
/// width of the largest building.
const BEHIND: f32 = 14.0;

/// The patch of something that stands still, around its own origin.
#[derive(Component, Debug)]
#[require(Transform, Visibility)]
pub(crate) struct Lying {
    pub(crate) mesh: Handle<Mesh>,
    /// Up to how far it shows, in metres.
    pub(crate) reach: f32,
}

/// Draws every [`Lying`].
pub(super) fn plugin(app: &mut App) {
    // After everything has its place for this frame.
    app.add_systems(
        PostUpdate,
        draw.after(TransformSystems::Propagate).run_if(resource_exists::<Patches>),
    );
}

/// The one mesh that shows them all.
#[derive(Component)]
struct Together;

/// What the mesh shows: each patch and its place.
type Shown = Vec<(Entity, GlobalTransform)>;

/// Whether this camera can see a patch there.
fn is_seen(at: Vec3, reach: f32, camera: &Transform) -> bool {
    let to = at - camera.translation;
    to.length() < reach && camera.forward().dot(to) > -BEHIND
}

fn draw(
    mut commands: Commands,
    camera: Single<&Transform, With<Camera3d>>,
    lying: Query<(Entity, &Lying, &GlobalTransform, &InheritedVisibility)>,
    patches: Res<Patches>,
    mut meshes: ResMut<Assets<Mesh>>,
    together: Option<Single<Entity, With<Together>>>,
    mut shown: Local<Shown>,
) {
    let seen: Shown = lying
        .iter()
        .filter(|(_, patch, place, visibility)| {
            visibility.get() && is_seen(place.translation(), patch.reach, &camera)
        })
        .map(|(entity, _, place, _)| (entity, *place))
        .collect();
    if seen == *shown {
        return;
    }
    let shapes = seen.iter().filter_map(|&(entity, place)| {
        let (_, patch, ..) = lying.get(entity).ok()?;
        Some(meshes.get(&patch.mesh)?.clone().transformed_by(place.compute_transform()))
    });
    let mesh = shapes.reduce(|mut all, patch| {
        // Every patch has the same kinds of corners.
        let _ = all.merge(&patch);
        all
    });
    *shown = seen;
    if let Some(old) = together {
        commands.entity(*old).despawn();
    }
    if let Some(mut mesh) = mesh {
        mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
        commands.spawn((
            Name::new("Patches"),
            Together,
            super::look(meshes.add(mesh), &patches),
            NoFrustumCulling,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(app: &mut App) -> usize {
        app.world_mut().query::<&Together>().iter(app.world()).count()
    }

    #[test]
    fn many_patches_make_one_mesh_that_goes_when_nobody_sees_them() {
        let mut app = App::new();
        app.add_plugins(TransformPlugin);
        app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>();
        app.add_systems(Startup, super::super::prepare).add_plugins(plugin);
        let camera = app.world_mut().spawn((Camera3d::default(), Transform::default())).id();
        let shape = app.world_mut().resource_mut::<Assets<Mesh>>().add(super::super::round_patch());
        for ahead in [5.0, 15.0, 90.0] {
            let patch = Lying { mesh: shape.clone(), reach: 70.0 };
            app.world_mut().spawn((patch, Transform::from_xyz(0.0, 0.0, -ahead)));
        }
        // The visibility of the engine is not part of this small app.
        let mut lying = app.world_mut().query_filtered::<&mut InheritedVisibility, With<Lying>>();
        for mut visibility in lying.iter_mut(app.world_mut()) {
            *visibility = InheritedVisibility::VISIBLE;
        }
        app.update();
        let one = app.world_mut().query_filtered::<&Mesh3d, With<Together>>().single(app.world());
        let one = one.unwrap().0.clone();
        let meshes = app.world().resource::<Assets<Mesh>>();
        let corners = |mesh: &Handle<Mesh>| meshes.get(mesh).unwrap().count_vertices();
        assert_eq!(corners(&one), 2 * corners(&shape));

        app.world_mut().get_mut::<Transform>(camera).unwrap().translation.z = 200.0;
        app.update();
        assert_eq!(count(&mut app), 0);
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
