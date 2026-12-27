//! The model of the driver. He sits on the bike, his hands follow the handlebar, and his back bends
//! under the brakes.
//!
//! Until the model is loaded, and when it is missing, the box of [`bike_view`](crate::bike_view)
//! stands in for him.

use std::f32::consts::PI;

use bevy::{
    gltf::Gltf, mesh::skinning::SkinnedMesh, prelude::*, world_serialization::WorldInstanceReady,
};

use crate::{
    bike_motion::{Moving, Pose},
    bike_view::{BETWEEN_THE_AXLES, Driver, Seated},
    drenched::Drenched,
    duck::bent_on_the_bike,
    walking::{Body, Model},
};

const DRIVER_MODEL: &str = "models/driver.glb";

/// How far his origin is behind that of the model of the bike when he sits on it, in metres:
/// `docs/reference/recipes.md` of `benskin-assets` says so.
const BEHIND: f32 = 0.17;

/// He sits, and the handlebar goes from its right end to its left end.
const STEER: &str = "steer";
/// The same, thrown forward by the brakes.
const STEER_BENT: &str = "steer_bent";
/// Angle of the handlebar at each end of these clips, in radians.
const MOST_STEERED: f32 = 0.5;
/// How much further his back is bent in the second clip, in radians.
const BENT: f32 = 0.35;

/// A driver whose model sits on the bike, in place of his box.
#[derive(Component, Debug, Clone, Copy)]
pub struct Astride {
    player: Entity,
    clips: [AnimationNodeIndex; 2],
}

/// The model of a driver is on its way.
#[derive(Component)]
struct Dressed;

#[derive(Resource)]
struct DriverFile(Handle<Gltf>);

/// Shows the driver of the player's bike.
pub struct DriverViewPlugin;

impl Plugin for DriverViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load).add_systems(Update, (dress, ride).chain());
    }
}

fn load(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(DriverFile(assets.load(DRIVER_MODEL)));
}

fn dress(
    mut commands: Commands,
    file: Res<DriverFile>,
    files: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    drivers: Query<Entity, (With<Driver>, Without<Dressed>)>,
) {
    for driver in &drivers {
        let Some(model) = files.get(&file.0) else { return };
        commands.entity(driver).insert(Dressed);
        let clips = [STEER, STEER_BENT].map(|name| model.named_animations.get(name).cloned());
        let ([Some(upright), Some(bent)], Some(scene)) = (clips, model.default_scene.clone())
        else {
            error!("{DRIVER_MODEL} has no clip {STEER} or {STEER_BENT}: a box stands in for him");
            continue;
        };
        let mut graph = AnimationGraph::new();
        let clips = [upright, bent].map(|clip| graph.add_clip(clip, 1.0, graph.root));
        let graph = AnimationGraphHandle(graphs.add(graph));
        commands.entity(driver).with_children(|driver| {
            driver.spawn((Name::new("Driver model"), WorldAssetRoot(scene))).observe(
                move |there: On<WorldInstanceReady>,
                      mut commands: Commands,
                      parents: Query<&ChildOf>,
                      children: Query<&Children>,
                      skins: Query<&Mesh3d, With<SkinnedMesh>>,
                      players: Query<(), With<AnimationPlayer>>| {
                    for part in children.iter_descendants(there.entity) {
                        if let Ok(mesh) = skins.get(part) {
                            let body = Body::new(Model::Driver, None, mesh.0.clone());
                            commands.entity(part).insert(body);
                        }
                    }
                    let player = children
                        .iter_descendants(there.entity)
                        .find(|&part| players.contains(part));
                    let driver = parents.get(there.entity).map(ChildOf::parent);
                    if let (Some(player), Ok(driver)) = (player, driver) {
                        take_the_seat(commands, driver, graph.clone(), Astride { player, clips });
                    }
                },
            );
        });
    }
}

/// The model takes the place of the box.
fn take_the_seat(
    mut commands: Commands,
    driver: Entity,
    graph: AnimationGraphHandle,
    astride: Astride,
) {
    let mut player = AnimationPlayer::default();
    for clip in astride.clips {
        // The handlebar moves the clips, and not the time.
        player.play(clip).set_speed(0.0);
    }
    commands.entity(astride.player).insert((player, graph));
    commands
        .entity(driver)
        .remove::<(Seated, Mesh3d, MeshMaterial3d<StandardMaterial>)>()
        .insert(astride);
}

/// Where the model is on a bike in this pose, how far into its clips, and how bent.
fn seat(pose: &Pose) -> (Transform, f32, f32) {
    let on_the_bike = Vec3::new(0.0, pose.hop - pose.frame.lowers, BEHIND - BETWEEN_THE_AXLES);
    // He looks towards `+z` in his file, and the bike towards `-z`.
    let place = Transform::from_translation(on_the_bike).with_rotation(Quat::from_rotation_y(PI));
    let steered = (pose.handlebar / MOST_STEERED).clamp(-1.0, 1.0);
    (pose.look() * place, (steered + 1.0) / 2.0, (pose.sway / BENT).clamp(0.0, 1.0))
}

pub(crate) fn ride(
    time: Res<Time<Fixed>>,
    bikes: Query<(&Moving, Option<&Drenched>)>,
    mut drivers: Query<(&Astride, &ChildOf, &mut Transform)>,
    mut players: Query<&mut AnimationPlayer>,
) {
    for (astride, bike, mut place) in &mut drivers {
        let bike = bikes.get(bike.parent()).ok();
        let shown = |(moving, _): (&Moving, _)| moving.shown(time.overstep_fraction());
        let (at, seconds, bent) = seat(&bike.map_or_else(Pose::default, shown));
        // He ducks in the rain as he does under the brakes: his hands stay on the handlebar.
        let bent = bent.max(bent_on_the_bike(bike.and_then(|it| it.1)));
        *place = at;
        let Ok(mut player) = players.get_mut(astride.player) else { continue };
        for (clip, weight) in astride.clips.into_iter().zip([1.0 - bent, bent]) {
            if let Some(clip) = player.animation_mut(clip) {
                clip.seek_to(seconds).set_weight(weight);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clip_is_in_its_middle_when_the_handlebar_is_straight() {
        assert_eq!(seat(&Pose::default()).1, 0.5);
    }

    #[test]
    fn a_handlebar_turned_further_than_the_clip_stops_at_its_end() {
        let turned = |handlebar| seat(&Pose { handlebar, ..Pose::default() }).1;
        assert_eq!((turned(-2.0), turned(2.0)), (0.0, 1.0));
    }

    #[test]
    fn his_back_bends_under_the_brakes_and_never_backwards() {
        let bent = |sway| seat(&Pose { sway, ..Pose::default() }).2;
        assert_eq!((bent(-0.3), bent(0.0), bent(1.0)), (0.0, 0.0, 1.0));
    }
}
