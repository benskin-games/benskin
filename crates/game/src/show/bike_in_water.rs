//! The water shows the light copy of the player's bike on the level with simple copies.
//!
//! The whole bike has 39,000 triangles, and the water moves too much to show them. The two files have
//! parts with the same names and the same axes, so the copy follows the parts of the whole bike: it
//! turns, bends and loses a part with them.

use std::collections::HashMap;

use bevy::{
    camera::visibility::NoFrustumCulling,
    gltf::{Gltf, GltfMesh, GltfNode},
    light::NotShadowCaster,
    mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    prelude::*,
};

use crate::{
    bike_joined::{Groups, Joined, joined_mesh},
    bike_view::LIGHT_MODEL,
    mirror::{Mirror, only_mirrored},
    mirror_copies::{Mirrored, WaterCopy},
};

/// The one material of the light bike, as the game shows it.
const PAINT: &str = "Material0/std";

type Files<'w> = (Res<'w, Assets<Gltf>>, Res<'w, Assets<GltfNode>>, Res<'w, Assets<GltfMesh>>);

type WithoutACopy = (With<Joined>, Without<Mirrored>, Without<WaterCopy>);

/// Makes the copy, once the parts are joined and its file is there. Until then, the water shows the
/// whole bike.
pub(crate) fn show(
    mut commands: Commands,
    (mirror, groups): (Option<Res<Mirror>>, Res<Groups>),
    (mut light, assets): (Local<Option<Handle<Gltf>>>, Res<AssetServer>),
    (files, nodes, shapes): Files,
    (mut meshes, mut poses): (ResMut<Assets<Mesh>>, ResMut<Assets<SkinnedMeshInverseBindposes>>),
    (names, parents): (Query<&Name>, Query<&ChildOf>),
    whole: Query<Entity, WithoutACopy>,
) {
    if whole.is_empty() || !mirror.is_some_and(|it| it.is_on && it.shows_copies) {
        return;
    }
    let file = light.get_or_insert_with(|| assets.load(LIGHT_MODEL));
    if !assets.is_loaded_with_dependencies(&*file) {
        return;
    }
    let Some(file) = files.get(&*file) else { return };
    let own: HashMap<_, _> = file
        .nodes
        .iter()
        .filter_map(|node| {
            let node = nodes.get(node)?;
            Some((node.name.as_str(), shapes.get(node.mesh.as_ref()?)?.primitives.first()?))
        })
        .collect();
    // The entity of a node has its name, and the one below it shows its mesh.
    let copy_of = |part| {
        let name = names.get(parents.get(part).ok()?.parent()).ok()?;
        Some((part, own.get(name.as_str())?.mesh.id()))
    };
    let parts: Vec<_> = groups.parts().filter_map(copy_of).collect();
    let Some(mesh) = joined_mesh(&parts, &meshes) else { return };
    let joints: Vec<_> = parts.into_iter().map(|(part, _)| part).collect();
    let copy = commands.spawn((
        Name::new("Bike in the water"),
        // It goes with the joined parts, when they are joined again.
        Joined,
        WaterCopy,
        only_mirrored(),
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(assets.load::<StandardMaterial>(format!("{LIGHT_MODEL}#{PAINT}"))),
        SkinnedMesh { inverse_bindposes: poses.add(vec![Mat4::IDENTITY; joints.len()]), joints },
        NoFrustumCulling,
        NotShadowCaster,
        InheritedVisibility::VISIBLE,
    ));
    let copy = copy.id();
    for whole in &whole {
        commands.entity(whole).insert(Mirrored(Some(copy)));
    }
}
