//! Everything the player sees and presses.

use benskin_sim::comfort::Mood;
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Controls},
    client::{self, Client},
    street::{self, Bump, Ground},
};

const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 4.0, 8.0);
const CAMERA_STIFFNESS: f32 = 5.0;

/// Camera, light, grey-box shapes and keyboard.
pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.62, 0.78, 0.88)))
            .add_systems(Startup, spawn_camera)
            .add_systems(PreUpdate, read_keyboard.after(bevy::input::InputSystems))
            .add_systems(Update, (dress, dress_clients, follow));
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(CAMERA_OFFSET).looking_at(Vec3::Y, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(20.0, 40.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn read_keyboard(keys: Res<ButtonInput<KeyCode>>, mut controls: ResMut<Controls>) {
    let axis = |positive: [KeyCode; 2], negative: [KeyCode; 2]| {
        f32::from(i8::from(keys.any_pressed(positive)) - i8::from(keys.any_pressed(negative)))
    };
    controls.throttle =
        axis([KeyCode::ArrowUp, KeyCode::KeyW], [KeyCode::ArrowDown, KeyCode::KeyS]);
    controls.steer =
        axis([KeyCode::ArrowLeft, KeyCode::KeyA], [KeyCode::ArrowRight, KeyCode::KeyD]);
}

type Undressed = (Or<(With<Bike>, With<Ground>, With<Bump>)>, Without<Mesh3d>);

fn dress(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    bodies: Query<(Entity, Has<Bike>, Has<Ground>), Undressed>,
) {
    for (entity, is_bike, is_ground) in &bodies {
        let (mesh, color): (Mesh, _) = if is_bike {
            (Cuboid::from_size(bike::SIZE).into(), Color::srgb(0.85, 0.2, 0.15))
        } else if is_ground {
            let size = Vec3::new(street::WIDTH, 1.0, street::HALF_LENGTH * 2.0);
            (Cuboid::from_size(size).into(), Color::srgb(0.55, 0.4, 0.3))
        } else {
            let bump = Cylinder::new(street::BUMP_RADIUS, street::BUMP_LENGTH);
            (bump.mesh().resolution(96).into(), Color::srgb(0.95, 0.8, 0.2))
        };
        commands
            .entity(entity)
            .insert((Mesh3d(meshes.add(mesh)), MeshMaterial3d(materials.add(color))));
    }
}

/// The mood a client's colour shows.
#[derive(Component, PartialEq)]
struct ShownMood(Mood);

fn dress_clients(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    clients: Query<(Entity, &Client, Option<&ShownMood>), Changed<Client>>,
) {
    for (entity, client, shown) in &clients {
        let mood = client.mood();
        if shown == Some(&ShownMood(mood)) {
            continue;
        }
        let color = match mood {
            Mood::Calm => Color::srgb(0.18, 0.38, 0.66),
            Mood::Worried | Mood::WantsOff => Color::srgb(0.95, 0.55, 0.1),
        };
        commands.entity(entity).insert((
            ShownMood(mood),
            Mesh3d(meshes.add(Cuboid::from_size(client::SIZE))),
            MeshMaterial3d(materials.add(color)),
        ));
    }
}

fn follow(
    time: Res<Time>,
    bike: Single<&Transform, (With<Bike>, Without<Camera3d>)>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
) {
    let wanted = bike.translation + bike.rotation * CAMERA_OFFSET;
    let blend = 1.0 - (-CAMERA_STIFFNESS * time.delta_secs()).exp();
    camera.translation = camera.translation.lerp(wanted, blend);
    camera.look_at(bike.translation + Vec3::Y, Vec3::Y);
}
