//! On the lowest levels, and on every level while it is muddy, the parts of the player's bike go to the
//! graphics chip as one mesh.
//!
//! Each part keeps its entity, its name and its movement: the joined mesh follows every part as a
//! skin follows bones. So a part still turns, bends, hides and breaks by itself.

use benskin_sim::quality::Level;
use bevy::{
    camera::visibility::{NoFrustumCulling, RenderLayers, VisibilitySystems},
    math::Affine3A,
    mesh::{
        MeshVertexAttributeId, VertexAttributeValues,
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
    prelude::*,
    transform::TransformSystems,
};

use crate::{
    bike::Bike,
    bike_in_water,
    bike_view::{BikeModel, HasParts},
    mud_view::{self, Muddy},
    quality::QualityChoice,
    soiled::Soiled,
    travel::Stays,
};

/// Joins the parts of the bike on the levels that need few draw calls, and shows the mud on it. It needs
/// `MudViewPlugin`.
pub struct BikeJoinedPlugin;

impl Plugin for BikeJoinedPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Groups>().add_systems(
            PostUpdate,
            (sort_the_parts, join.run_if(resource_changed::<Groups>), bike_in_water::show)
                .chain()
                .after(VisibilitySystems::VisibilityPropagate)
                .after(TransformSystems::Propagate)
                .before(VisibilitySystems::CheckVisibility)
                .run_if(resource_exists::<QualityChoice>),
        );
    }
}

/// Draws several parts of the bike at once.
#[derive(Component)]
#[require(Stays)]
pub struct Joined;

/// A part that a [`Joined`] mesh draws.
#[derive(Component)]
pub struct DrawnTogether;

/// Each part, with the mesh that shows it.
pub(crate) type Parts = [(Entity, AssetId<Mesh>)];

/// Meshes that can be drawn together: the same material and the same attributes.
#[derive(Clone, PartialEq)]
struct Kind {
    material: AssetId<StandardMaterial>,
    attributes: Vec<MeshVertexAttributeId>,
}

/// The parts that show and can be drawn together, each with its mesh.
#[derive(Clone, PartialEq)]
struct Group {
    kind: Kind,
    parts: Vec<(Entity, AssetId<Mesh>)>,
}

/// All that is drawn together now.
#[derive(Resource, Default, PartialEq)]
pub(crate) struct Groups(Vec<Group>);

impl Groups {
    /// The parts that are drawn together, whatever they are made of.
    pub(crate) fn parts(&self) -> impl Iterator<Item = Entity> {
        self.0.iter().flat_map(|group| &group.parts).map(|&(part, _)| part)
    }
}

/// The model whose parts show.
type TheModel = (With<BikeModel>, With<HasParts>);
type Part =
    (&'static Mesh3d, &'static MeshMaterial3d<StandardMaterial>, &'static InheritedVisibility);
type OneByOne = (Without<SkinnedMesh>, Without<Joined>);

/// Changes the groups only when a part appears, hides or changes its shape.
fn sort_the_parts(
    quality: Res<QualityChoice>,
    meshes: Res<Assets<Mesh>>,
    mut changes: MessageReader<AssetEvent<Mesh>>,
    models: Query<Entity, TheModel>,
    (children, parts): (Query<&Children>, Query<Part, OneByOne>),
    muddy: Query<&Soiled, With<Bike>>,
    mut groups: ResMut<Groups>,
) {
    let mut now = Groups::default();
    let is_muddy = muddy.iter().any(|soiled| mud_view::is_dirty(&soiled.0));
    if quality.level() <= Level::Medium || is_muddy {
        for model in &models {
            now.0.extend(groups_in(children.iter_descendants(model), &parts, &meshes));
        }
    }
    let is_ours = |id| now.0.iter().flat_map(|group| &group.parts).any(|&(_, mesh)| mesh == id);
    // All the messages are read, or the next frame would find the rest of them.
    let reshaped = changes
        .read()
        .filter(|change| matches!(change, AssetEvent::Modified { id } if is_ours(*id)))
        .count();
    if reshaped > 0 || *groups != now {
        *groups = now;
    }
}

/// Makes the joined meshes again.
fn join(
    mut commands: Commands,
    groups: Res<Groups>,
    (mut meshes, mut poses): (ResMut<Assets<Mesh>>, ResMut<Assets<SkinnedMeshInverseBindposes>>),
    materials: Query<&MeshMaterial3d<StandardMaterial>>,
    (looks, mut paints): (Res<Assets<StandardMaterial>>, ResMut<Assets<Muddy>>),
    (models, places): (Query<Entity, TheModel>, Query<&GlobalTransform>),
    (joined, together): (Query<Entity, With<Joined>>, Query<Entity, With<DrawnTogether>>),
) {
    for entity in &joined {
        commands.entity(entity).despawn();
    }
    for part in &together {
        // The part may have left with its bike.
        commands.entity(part).try_remove::<(DrawnTogether, RenderLayers)>();
    }
    let model = models.iter().next().and_then(|model| places.get(model).ok());
    let from_the_world = model.map_or(Affine3A::IDENTITY, |model| model.affine().inverse());
    for group in &groups.0 {
        let Some(mut mesh) = joined_mesh(&group.parts, &meshes) else { continue };
        let joints: Vec<_> = group.parts.iter().map(|&(part, _)| part).collect();
        let on_the_model: Vec<_> = joints
            .iter()
            .map(|&part| {
                places.get(part).map_or(Affine3A::IDENTITY, |it| from_the_world * it.affine())
            })
            .collect();
        mud_view::mark_the_bike(&mut mesh, &on_the_model);
        // Every part keeps its vertices in its own space, so nothing has to be undone.
        let poses = poses.add(vec![Mat4::IDENTITY; joints.len()]);
        let Some(material) = joints.first().and_then(|&part| materials.get(part).ok()) else {
            continue;
        };
        for &part in &joints {
            // Still visible for the rest of the game, but no camera draws it.
            commands.entity(part).insert((DrawnTogether, RenderLayers::none()));
        }
        commands.spawn((
            Name::new("Joined bike parts"),
            Joined,
            Mesh3d(meshes.add(mesh)),
            mud_view::of_the_bike(&material.0, &looks, &mut paints),
            SkinnedMesh { inverse_bindposes: poses, joints },
            // The player's bike is in nearly every picture, and its bounds change as it moves.
            NoFrustumCulling,
            // Visibility was worked out before this entity existed.
            InheritedVisibility::VISIBLE,
        ));
    }
}

/// Sorts the parts that show into groups. A part that matches no other stays by itself.
fn groups_in(
    entities: impl Iterator<Item = Entity>,
    parts: &Query<Part, OneByOne>,
    meshes: &Assets<Mesh>,
) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for entity in entities {
        let Ok((mesh, material, visibility)) = parts.get(entity) else { continue };
        let Some(shape) = meshes.get(mesh) else { continue };
        // A shape that is only on the graphics chip cannot be read.
        if !visibility.get() || !shape.try_indices().is_ok_and(|order| !order.is_empty()) {
            continue;
        }
        let attributes = shape.attributes().map(|(attribute, _)| attribute.id).collect();
        let kind = Kind { material: material.id(), attributes };
        let part = (entity, mesh.id());
        match groups.iter_mut().find(|group| group.kind == kind) {
            Some(group) => group.parts.push(part),
            None => groups.push(Group { kind, parts: vec![part] }),
        }
    }
    groups.retain(|group| group.parts.len() > 1);
    groups
}

/// One mesh with every part, where each vertex follows the part it came from.
pub(crate) fn joined_mesh(parts: &Parts, meshes: &Assets<Mesh>) -> Option<Mesh> {
    let mut all: Option<Mesh> = None;
    for (joint, &(_, mesh)) in (0_u16..).zip(parts) {
        let mut part = meshes.get(mesh)?.clone();
        let vertices = part.count_vertices();
        let joints = VertexAttributeValues::Uint16x4(vec![[joint, 0, 0, 0]; vertices]);
        part.insert_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, joints);
        part.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, vec![[1.0, 0.0, 0.0, 0.0]; vertices]);
        match &mut all {
            Some(all) => all.merge(&part).ok()?,
            None => all = Some(part),
        }
    }
    all
}
