//! The fine models of the vehicles, for those that stand or drive right beside the player. The files
//! load only when a level shows them.

use bevy::{
    asset::RenderAssetUsages,
    gltf::{Gltf, GltfLoaderSettings},
};

use super::{
    Looks, Rolling, Wheel,
    dusty::dusty,
    parts::{BEFORE, Models},
    *,
};
use benskin_sim::cars::DRIVES;

use crate::{mirror::Eye, vehicle_look};

/// Up to here, the fine model shows, in metres: on the strong level, and on the full one.
const SHOWS: [f32; 2] = [12.0, 30.0];
/// A vehicle keeps its model until it is this share further away.
const KEEPS: f32 = 1.1;

/// The fine model of one look.
struct Fine {
    whole: Handle<Mesh>,
    /// Only for those that drive.
    rolling: Option<Rolling<Handle<Mesh>>>,
}

/// The fine models that are there, and the files that are still to read: one in each frame.
#[derive(Resource, Default)]
pub(super) struct FineVehicles {
    left: Vec<(Look, &'static str, Handle<Gltf>)>,
    models: HashMap<Look, Fine>,
}

/// Opens the files the first time that a level shows them.
pub(super) fn open(
    mut commands: Commands,
    assets: Res<AssetServer>,
    asked: Res<ModelDetail>,
    choice: Option<Res<QualityChoice>>,
) {
    if !asked.is_round(quality::now(choice)) {
        return;
    }
    let open = |look| {
        let Look::Vehicle(kind) = look else { return None };
        let name = vehicle_look::fine_model(kind);
        let file = assets
            .load_builder()
            .with_settings(|settings: &mut GltfLoaderSettings| {
                settings.load_meshes = RenderAssetUsages::MAIN_WORLD;
            })
            .load(format!("models/{name}.glb"));
        Some((look, name, file))
    };
    let left = Look::all().filter_map(open).collect();
    commands.insert_resource(FineVehicles { left, models: HashMap::new() });
}

pub(super) fn read(assets: Res<AssetServer>, models: Models, mut fine: ResMut<FineVehicles>) {
    let is_settled = |(.., file): &(Look, &str, Handle<Gltf>)| {
        let state = assets.recursive_dependency_load_state(file);
        state.is_loaded() || state.is_failed()
    };
    let Some(at) = fine.left.iter().position(is_settled) else { return };
    let (look, name, file) = fine.left.swap_remove(at);
    let Some(whole) = models.join(&file, |_| true) else {
        error!(
            "cannot load models/{name}.glb: the vehicle keeps its plain model. Install the game again, or restore the file from git."
        );
        return;
    };
    let drives = matches!(look, Look::Vehicle(kind) if DRIVES.contains(&kind));
    let rolling = models.rolling(&file, BEFORE[1]).filter(|_| drives);
    let rolling = rolling.map(|it| Rolling { frame: dusty(it.frame), ..it });
    let rolling = rolling.map(|it| it.kept(|part| assets.add(part)));
    let whole = dusty(whole.transformed_by(look.turned()));
    fine.models.insert(look, Fine { whole: assets.add(whole), rolling });
}

type Vehicles<'w, 's> = Query<
    'w,
    's,
    (&'static Look, &'static GlobalTransform, &'static Children, Has<Car>),
    With<Dressed>,
>;

type Shown<'w, 's> = Query<
    'w,
    's,
    (Option<&'static Detail>, &'static mut Mesh3d, Has<Wheel>, Has<InFront>, Has<LitGlass>),
>;

/// Gives a vehicle its fine model while the player is close to it.
pub(super) fn choose(
    (choice, asked): (Option<Res<QualityChoice>>, Res<ModelDetail>),
    (plain, fine): (Res<Looks>, Res<FineVehicles>),
    eye: Single<&GlobalTransform, Eye>,
    vehicles: Vehicles,
    mut parts: Shown,
) {
    let level = quality::now(choice);
    let shows = match level {
        _ if !asked.is_round(level) => 0.0,
        Level::Full => SHOWS[1],
        _ => SHOWS[0],
    };
    for (look, place, children, drives) in &vehicles {
        let Some(own) = fine.models.get(look) else { continue };
        let Some([whole, ..]) = plain.meshes.get(look) else { continue };
        let rolls = plain.rolling.get(look).filter(|_| drives);
        let away = eye.translation().distance(place.translation());
        for &child in children {
            let Ok((detail, mut mesh, is_wheel, is_in_front, is_glass)) = parts.get_mut(child)
            else {
                continue;
            };
            if !is_glass && detail.is_none_or(|it| it.0 > 0) {
                continue;
            }
            let pair = match (rolls, &own.rolling) {
                (Some(plain), Some(fine)) if is_glass => [&plain.glass, &fine.glass],
                (Some(plain), Some(fine)) if is_in_front => {
                    [&plain.front, &fine.front].map(|it| it.as_ref().unwrap_or(&plain.wheel))
                }
                (Some(plain), Some(fine)) if is_wheel => [&plain.wheel, &fine.wheel],
                (Some(plain), Some(fine)) => [&plain.frame, &fine.frame],
                _ => [whole, &own.whole],
            };
            let is_near = away < shows * if mesh.0 == *pair[1] { KEEPS } else { 1.0 };
            let right = pair[usize::from(is_near)];
            if mesh.0 != *right {
                mesh.0 = right.clone();
            }
        }
    }
}
