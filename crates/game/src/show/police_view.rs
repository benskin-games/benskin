//! What the player sees of a police check, around the officers and the
//! bandit of `officers`. Any of them can wear the uniform of any force: what is around the officer
//! tells who they are: see `scene`.
//!
//! - An honest officer has a service car and cones.
//! - A corrupt one sits in the shade of a parasol, and has no car.
//! - A thief in uniform has a branch on the road, and an accomplice ready on a bike.
//!
//! Long before that, a colleague beside the road flashes their headlamp at the player. Nobody warns
//! about a second officer on the way around, and nobody warns a player whom the riders call a rival.

mod scene;

use benskin_sim::{
    checkpoint::{Officer, WARNED},
    spots::{COLLEAGUE_BESIDE, SEEN_FROM},
};
use bevy::prelude::*;

use crate::{
    bike::{self, Bike},
    bike_view::BETWEEN_THE_AXLES,
    figure::bike_and_rider,
    ground::Shape,
    officers::OfficersPlugin,
    police::{BESIDE, Check},
    rider_models::{Bikes, NEAR, RiderKind, STRAIGHT},
    riders_view::{BIKE_COLORS, LIGHT, SIGNAL_GLOW, round_light},
    view::CREAM,
    walking::{DrawnNear, Going, Keeps, Model, STEER, StandIn},
};

/// How often the headlamp flashes, per second.
const FLASHES: f32 = 3.0;
/// The glass of the headlamp of a bike, seen from the middle of its body, in metres.
const HEADLAMP: Vec3 = Vec3::new(0.0, 0.34, -0.62);
/// How large the light of the flash is, beside that of a rider who keeps their line.
const LAMP: f32 = 0.5;
/// Where the bike of the accomplice stands, before the line, in metres.
const GETAWAY: f32 = -3.0;

/// Shows the checks and the colleague.
pub struct PoliceViewPlugin;

impl Plugin for PoliceViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((OfficersPlugin, scene::ScenePlugin)).add_systems(
            Update,
            (greet, (mount, park).run_if(resource_exists::<Bikes>), flash).chain(),
        );
    }
}

/// The headlamp of the colleague.
#[derive(Component)]
struct Flash;

/// The colleague of this check, without a model yet. The number says who it is.
#[derive(Component)]
struct Colleague(u32);

/// Puts a colleague beside the road, in soft shapes until their model is there.
fn greet(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    shape: Res<Shape>,
    checks: Query<(Entity, &Check, &Transform), Added<Check>>,
    mut number: Local<u32>,
) {
    for (entity, check, line) in checks.iter().filter(|(_, check, _)| check.is_warned()) {
        let x = -COLLEAGUE_BESIDE * check.side();
        let ground = height(&shape, line, x, WARNED);
        // They look at the player.
        let place = Transform::from_xyz(x, ground + bike::SIZE.y / 2.0, WARNED)
            .looking_to(Vec3::Z, Vec3::Y);
        let color = BIKE_COLORS[*number as usize % BIKE_COLORS.len()];
        let shapes = (
            StandIn,
            Mesh3d(meshes.add(bike_and_rider(color, CREAM))),
            MeshMaterial3d(materials.add(Color::WHITE)),
        );
        let lamp = (
            Flash,
            SIGNAL_GLOW,
            Mesh3d(meshes.add(round_light())),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: LIGHT,
                unlit: true,
                ..default()
            })),
            Transform::from_translation(HEADLAMP).with_scale(Vec3::splat(LAMP)),
            Visibility::Hidden,
        );
        let body = (Name::new("Colleague"), Colleague(*number), place, Visibility::default());
        commands
            .spawn((body, Going::default(), DrawnNear(NEAR), ChildOf(entity)))
            .with_child(shapes)
            .with_child(lamp);
        *number = number.wrapping_add(1);
    }
}

/// Gives each colleague the model of a rider, on a bike.
fn mount(mut commands: Commands, bikes: Res<Bikes>, colleagues: Query<(Entity, &Colleague)>) {
    for (entity, &Colleague(number)) in &colleagues {
        let Some(bike) = bikes.painted(number as usize) else { continue };
        let who = Model::Rider(RiderKind::of(number));
        let ground = Transform::from_xyz(0.0, -bike::SIZE.y / 2.0, -BETWEEN_THE_AXLES);
        let keeps = Keeps { clip: STEER, at: Some(STRAIGHT) };
        // Hidden until everything is there.
        let rider = (who, keeps, ground.with_rotation(who.ahead()), Visibility::Hidden);
        commands.entity(entity).remove::<Colleague>().with_child((rider, children![bike]));
    }
}

/// The bike of the accomplice waits behind a thief in uniform, ready to leave.
#[derive(Component)]
struct Parked;

fn park(
    mut commands: Commands,
    bikes: Res<Bikes>,
    shape: Res<Shape>,
    checks: Query<(Entity, &Check, &Transform), Without<Parked>>,
) {
    for (entity, check, line) in &checks {
        commands.entity(entity).insert(Parked);
        if check.officer() != Officer::Impostor {
            continue;
        }
        let Some(bike) = bikes.painted(entity.index_u32() as usize) else { continue };
        let x = BESIDE * check.side();
        let place = Transform::from_xyz(x, height(&shape, line, x, GETAWAY), GETAWAY)
            .with_rotation(Model::Accomplice.ahead());
        let bike = (Name::new("Getaway bike"), place, Visibility::default(), children![bike]);
        commands.entity(entity).with_child(bike);
    }
}

/// How high the ground is at a place of the scene, above the middle of the line.
fn height(shape: &Shape, line: &Transform, x: f32, z: f32) -> f32 {
    let there = line.transform_point(Vec3::new(x, 0.0, z));
    shape.0.height(there.x, there.z) - line.translation.y
}

fn flash(
    time: Res<Time>,
    bike: Single<&Transform, With<Bike>>,
    checks: Query<(&Check, &Transform), Without<Flash>>,
    parents: Query<&ChildOf>,
    mut lamps: Query<(Entity, &GlobalTransform, &mut Visibility), With<Flash>>,
) {
    for (lamp, place, mut visibility) in &mut lamps {
        let check = parents.iter_ancestors(lamp).find_map(|parent| checks.get(parent).ok());
        let Some((check, line)) = check else { continue };
        let ahead = (bike.translation - place.translation()).dot(line.rotation * Vec3::Z);
        let warns = check.answer().is_none() && (0.0..SEEN_FROM).contains(&ahead);
        let on = warns && (time.elapsed_secs_wrapped() * FLASHES).fract() < 0.5;
        visibility.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
    }
}
