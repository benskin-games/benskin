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
    bike::{Bike, Fitted},
    bike_joined::{Groups, Joined, joined_mesh},
    bike_view::BikeFile,
    mirror::{Mirror, only_mirrored},
    mirror_copies::{Mirrored, WaterCopy},
};

/// The one material of each light bike, as the game shows it.
const PAINT: &str = "Material0/std";

type Files<'w> = (Res<'w, Assets<Gltf>>, Res<'w, Assets<GltfNode>>, Res<'w, Assets<GltfMesh>>);

/// The bike of the player, its light file and what loads it.
type Light<'w, 's> =
    (Query<'w, 's, &'static Fitted, With<Bike>>, Local<'s, Handle<Gltf>>, Res<'w, AssetServer>);

type WithoutACopy = (With<Joined>, Without<Mirrored>, Without<WaterCopy>);

/// Makes the copy, once the parts are joined and its file is there. Until then, the water shows the
/// whole bike.
pub(crate) fn show(
    mut commands: Commands,
    (mirror, groups): (Option<Res<Mirror>>, Res<Groups>),
    (bike, mut light, assets): Light,
    (files, nodes, shapes): Files,
    (mut meshes, mut poses): (ResMut<Assets<Mesh>>, ResMut<Assets<SkinnedMeshInverseBindposes>>),
    (names, parents): (Query<&Name>, Query<&ChildOf>),
    whole: Query<Entity, WithoutACopy>,
) {
    if whole.is_empty() || !mirror.is_some_and(|it| it.is_on && it.shows_copies) {
        return;
    }
    let kind = bike.iter().next().map(|fitted| fitted.0.rides()).unwrap_or_default();
    let light_model = BikeFile { kind, is_light: true }.path();
    *light = assets.load(light_model);
    if !assets.is_loaded_with_dependencies(&*light) {
        return;
    }
    let Some(file) = files.get(&*light) else { return };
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
        MeshMaterial3d(assets.load::<StandardMaterial>(format!("{light_model}#{PAINT}"))),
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
