//! Everything the player sees and presses.

use std::marker::PhantomData;

use benskin_sim::comfort::Mood;
use bevy::prelude::*;

use crate::{
    bike::{self, Bike, Controls},
    client::{self, Client},
    hazard::{self, Goat, Pothole, Puddle},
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
            .add_systems(Update, (dress_clients, follow));

        let ground = Vec3::new(street::WIDTH, 1.0, street::HALF_LENGTH * 2.0);
        let bump = Cylinder::new(street::BUMP_RADIUS, street::BUMP_LENGTH);
        let boxed = Cuboid::from_size;
        add_look::<Bike>(app, boxed(bike::SIZE), Color::srgb(0.85, 0.2, 0.15));
        add_look::<Ground>(app, boxed(ground), Color::srgb(0.55, 0.4, 0.3));
        add_look::<Bump>(app, bump.mesh().resolution(96), Color::srgb(0.95, 0.8, 0.2));
        add_look::<Pothole>(app, flat(hazard::POTHOLE_SIZE), Color::srgb(0.05, 0.05, 0.06));
        add_look::<Puddle>(app, flat(hazard::PUDDLE_SIZE), Color::srgb(0.25, 0.4, 0.55));
        add_look::<Goat>(app, boxed(hazard::GOAT_SIZE), Color::srgb(0.93, 0.9, 0.82));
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

/// The grey-box shape and colour of every `Body`.
#[derive(Resource)]
struct Look<Body> {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    body: PhantomData<Body>,
}

fn add_look<Body: Component>(app: &mut App, shape: impl Into<Mesh>, color: Color) {
    let world = app.world_mut();
    let mesh = world.resource_mut::<Assets<Mesh>>().add(shape);
    let material = world.resource_mut::<Assets<StandardMaterial>>().add(color);
    app.insert_resource(Look::<Body> { mesh, material, body: PhantomData })
        .add_systems(Update, dress::<Body>);
}

fn dress<Body: Component>(
    mut commands: Commands,
    look: Res<Look<Body>>,
    bodies: Query<Entity, (With<Body>, Without<Mesh3d>)>,
) {
    for body in &bodies {
        commands
            .entity(body)
            .insert((Mesh3d(look.mesh.clone()), MeshMaterial3d(look.material.clone())));
    }
}

/// Something lying on the road: its top is 1 cm above the ground, so the two never flicker.
fn flat(size: Vec3) -> Cuboid {
    Cuboid::from_size(size.with_y(0.02))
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
