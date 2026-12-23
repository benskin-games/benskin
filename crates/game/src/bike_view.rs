//! The model of the bike, with its driver.
//!
//! The model has one entity for each part, with a `Name`: the game can turn `wheel_front`,
//! `wheel_rear` and `handlebar`. `docs/reference/recipes.md` of `benskin-assets` lists them.

use std::f32::consts::FRAC_PI_2;

use bevy::{asset::AssetLoadFailedEvent, prelude::*};

use crate::{
    bike::{self, Bike},
    props::report_missing_model,
    view::{CREAM, DRIVER_SIZE, bike_mesh},
};

const BIKE_MODEL: &str = "models/bike.glb";

/// Middle of the two axles along the model, which looks towards `-x`, in metres.
const BETWEEN_THE_AXLES: f32 = -0.059;

/// Where the driver sits: above the ground, and behind the middle of the bike, in metres.
const DRIVER_SEAT: Vec3 = Vec3::new(0.0, 0.79, 0.27);

/// Holds the model of the bike.
#[derive(Component)]
pub struct BikeModel;

/// A box that stands for the driver, until the driver has a model.
#[derive(Component)]
pub struct Driver;

/// Shows the model of the bike, or a bike made of boxes when the model is missing.
pub struct BikeViewPlugin;

impl Plugin for BikeViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (dress, replace_a_missing_model));
    }
}

fn dress(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    bikes: Query<Entity, Added<Bike>>,
) {
    // The origin of a bike is the middle of its body, and that of the model is on the ground.
    let ground = Vec3::NEG_Y * bike::SIZE.y / 2.0;
    for bike in &bikes {
        let model = assets.load(GltfAssetLabel::Scene(0).from_asset(BIKE_MODEL));
        commands.entity(bike).with_child((
            Name::new("Bike model"),
            BikeModel,
            WorldAssetRoot(model),
            Transform::from_translation(ground + Vec3::NEG_Z * BETWEEN_THE_AXLES)
                .with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
        ));
        commands.entity(bike).with_child((
            Name::new("Driver"),
            Driver,
            Mesh3d(meshes.add(Cuboid::from_size(DRIVER_SIZE))),
            MeshMaterial3d(materials.add(CREAM)),
            Transform::from_translation(ground + DRIVER_SEAT + Vec3::Y * DRIVER_SIZE.y / 2.0),
        ));
    }
}

fn replace_a_missing_model(
    mut commands: Commands,
    mut failures: MessageReader<AssetLoadFailedEvent<WorldAsset>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    models: Query<(Entity, &WorldAssetRoot), With<BikeModel>>,
    drivers: Query<Entity, With<Driver>>,
) {
    for failure in failures.read() {
        for (model, _) in models.iter().filter(|(_, model)| model.id() == failure.id) {
            report_missing_model(failure);
            commands.entity(model).insert((
                Mesh3d(meshes.add(bike_mesh())),
                MeshMaterial3d(materials.add(Color::WHITE)),
                Transform::IDENTITY,
            ));
            // The bike made of boxes has its own driver.
            for driver in &drivers {
                commands.entity(driver).despawn();
            }
        }
    }
}
