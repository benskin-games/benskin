//! A bike of the player that no other rider has, with a thief on it: one mesh, made from its light
//! file when the first one is stolen.

use benskin_sim::bike_kind::BikeKind;
use bevy::{gltf::Gltf, prelude::*};

use crate::{
    bike_view::BikeFile,
    rider_models::{BIKE_TURNS, Bikes, Shapes},
    soup::Soup,
};

/// Nobody rides with the stand down.
const STAND: &str = "stand";

/// The bike whose mesh is not there yet.
#[derive(Component)]
pub(super) struct ToMake(Handle<Gltf>);

/// The bike below something that looks towards `z`. [`make`] gives it its mesh.
pub(super) fn of(kind: BikeKind, assets: &AssetServer) -> impl Bundle + use<> {
    let light = BikeFile { kind, is_light: true }.path();
    let turned = Transform::from_rotation(Quat::from_rotation_y(BIKE_TURNS));
    (ToMake(assets.load(light)), turned, Visibility::default())
}

pub(super) fn make(
    mut commands: Commands,
    assets: Res<AssetServer>,
    bikes: Res<Bikes>,
    shapes: Shapes,
    waiting: Query<(Entity, &ToMake)>,
) {
    for (bike, ToMake(file)) in &waiting {
        if !assets.is_loaded_with_dependencies(file) {
            continue;
        }
        let mut whole = Soup::default();
        for part in shapes.parts(file, |color| color).iter().filter(|part| part.name != STAND) {
            whole.add(&part.soup, Transform::IDENTITY);
        }
        let look = (Mesh3d(assets.add(whole.mesh())), MeshMaterial3d(bikes.painted.clone()));
        commands.entity(bike).remove::<ToMake>().insert(look);
    }
}
