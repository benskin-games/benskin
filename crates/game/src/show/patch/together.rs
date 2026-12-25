//! All patches, in two meshes: one for what stands still, and one for what moves.
//!
//! The chip draws see-through things in the order of their distance, so patches of different shapes
//! would each cost a draw call, and so would two of the same shape with something between them.
//! The first mesh changes only when a patch comes into view, gets darker or leaves it.

use bevy::{
    asset::RenderAssetUsages, camera::visibility::NoFrustumCulling, mesh::VertexAttributeValues,
    prelude::*, transform::TransformSystems,
};

use crate::travel::Stays;

use super::Patches;

/// A patch that starts this far behind the player is not drawn, in metres. It is more than half the
/// width of the largest building.
const BEHIND: f32 = 14.0;

/// A patch gets dark in so many steps, over this last share of its reach. One that is there at once
/// catches the eye.
const STEPS: u8 = 5;
const FADES: f32 = 0.4;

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
    /// Each patch, and in how many steps of [`STEPS`] it is as dark as it gets.
    shown: Vec<(Entity, GlobalTransform, u8)>,
}

fn prepare(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, patches: Res<Patches>) {
    for moves in [false, true] {
        commands.spawn((
            Name::new("Patches"),
            Together { moves, ..default() },
            // A mesh with nothing in it makes the engine warn, so a hidden square waits for the first patch.
            super::look(meshes.add(Rectangle::default()), &patches),
            NoFrustumCulling,
            Visibility::Hidden,
        ));
    }
}

/// How dark a patch is this far from the camera, from 1 to [`STEPS`].
fn darkness(away: f32, reach: f32) -> u8 {
    let share = (reach - away) / (reach * FADES);
    (share.clamp(0.0, 1.0) * f32::from(STEPS)).ceil().max(1.0) as u8
}

/// The patch with this much of its darkness.
fn dimmed(mut patch: Mesh, steps: u8) -> Mesh {
    if steps < STEPS
        && let Some(VertexAttributeValues::Float32x4(colors)) =
            patch.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        for color in colors {
            color[3] *= f32::from(steps) / f32::from(STEPS);
        }
    }
    patch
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
            .map(|(entity, patch, place, _)| {
                let away = place.translation().distance(camera.translation);
                (entity, *place, darkness(away, patch.reach))
            })
            .collect();
        if seen == together.shown {
            continue;
        }
        let shapes = seen.iter().filter_map(|&(entity, place, steps)| {
            let (_, patch, ..) = lying.get(entity).ok()?;
            let patch = meshes.get(&patch.mesh)?.clone();
            Some(dimmed(patch.transformed_by(place.compute_transform()), steps))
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
        app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>();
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
    fn a_patch_gets_dark_little_by_little() {
        let steps = [69.0, 60.0, 50.0, 40.0, 5.0].map(|away| darkness(away, 70.0));
        assert!(steps.is_sorted() && steps[0] == 1 && steps[4] == STEPS, "{steps:?}");
        let alpha = |steps| {
            let patch = dimmed(super::super::round_patch(), steps);
            let Some(VertexAttributeValues::Float32x4(colors)) =
                patch.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("a patch has colours");
            };
            colors[0][3]
        };
        assert!(alpha(1) < alpha(3) && alpha(3) < alpha(STEPS));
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
