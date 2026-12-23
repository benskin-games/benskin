//! The model of the bike, with its driver.
//!
//! The model has one entity for each part, with a `Name`: the game can turn `wheel_front`,
//! `wheel_rear` and `handlebar`. `docs/reference/recipes.md` of `benskin-assets` lists them.

use std::f32::consts::FRAC_PI_2;

use bevy::{prelude::*, world_serialization::WorldInstanceReady};

use crate::{
    bike::{self, Bike},
    light,
    view::{CREAM, DRIVER_SIZE},
};

const BIKE_MODEL: &str = "models/bike.glb";

/// Middle of the two axles along the model, which looks towards `-x`, in metres.
const BETWEEN_THE_AXLES: f32 = -0.059;

/// Where the driver sits: above the ground, and behind the middle of the bike, in metres.
const DRIVER_SEAT: Vec3 = Vec3::new(0.0, 0.79, 0.35);

/// Holds the model of the bike.
#[derive(Component)]
pub struct BikeModel;

/// Shows the model of the bike. Until it is loaded, and when it is missing, the bike keeps the
/// boxes of `ViewPlugin`.
pub struct BikeViewPlugin;

impl Plugin for BikeViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, add_the_model);
    }
}

fn add_the_model(
    mut commands: Commands,
    assets: Res<AssetServer>,
    bikes: Query<Entity, Added<Bike>>,
) {
    for bike in &bikes {
        let model = assets.load(GltfAssetLabel::Scene(0).from_asset(BIKE_MODEL));
        // The origin of a bike is the middle of its body, and that of the model is on the ground.
        let place = Vec3::new(0.0, -bike::SIZE.y / 2.0, -BETWEEN_THE_AXLES);
        let model = (
            Name::new("Bike model"),
            BikeModel,
            WorldAssetRoot(model),
            Transform::from_translation(place).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
        );
        commands.entity(bike).with_children(|bike| {
            bike.spawn(model).observe(leave_only_the_driver);
        });
    }
}

/// Once the model shows, only the driver is still a box.
fn leave_only_the_driver(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    models: Query<&ChildOf, With<BikeModel>>,
) {
    let Ok(bike) = models.get(ready.entity) else { return };
    let middle = DRIVER_SEAT + Vec3::Y * (DRIVER_SIZE.y - bike::SIZE.y) / 2.0;
    let driver = Cuboid::from_size(DRIVER_SIZE).mesh().build().translated_by(middle);
    commands
        .entity(bike.parent())
        .insert((Mesh3d(meshes.add(driver)), MeshMaterial3d(materials.add(light::matte(CREAM)))));
}
