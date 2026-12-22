//! Everything the player sees and presses.

use std::marker::PhantomData;

use benskin_sim::comfort::Mood;
use bevy::{input::touch::Touches, prelude::*, window::PrimaryWindow};

use crate::{
    bike::{self, Bike, Controls},
    client::{self, Client},
    ground::Ground,
    hazard::{self, Goat, Pothole, Puddle},
    street::{self, Bump},
    touch,
};

const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 4.0, 8.0);
const CAMERA_STIFFNESS: f32 = 5.0;

/// Camera, light, grey-box shapes and keyboard.
pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.62, 0.78, 0.88)))
            .add_systems(Startup, spawn_camera)
            .add_systems(PreUpdate, read_input.after(bevy::input::InputSystems))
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

fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut controls: ResMut<Controls>,
) {
    let keyboard = keyboard_controls(&keys);
    let fingers =
        touches.iter().map(|touch| (touch.id(), touch.start_position(), touch.position()));
    *controls = touch::controls(fingers, window.size()).unwrap_or(keyboard);
}

fn keyboard_controls(keys: &ButtonInput<KeyCode>) -> Controls {
    let axis = |positive: [KeyCode; 2], negative: [KeyCode; 2]| {
        f32::from(i8::from(keys.any_pressed(positive)) - i8::from(keys.any_pressed(negative)))
    };
    Controls {
        throttle: axis([KeyCode::ArrowUp, KeyCode::KeyW], [KeyCode::ArrowDown, KeyCode::KeyS]),
        steer: axis([KeyCode::ArrowLeft, KeyCode::KeyA], [KeyCode::ArrowRight, KeyCode::KeyD]),
    }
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

#[cfg(test)]
fn dress_the_ground() {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ground;
    use avian3d::prelude::Collider;
    use bevy::camera::visibility::VisibilityRange;
    use bevy::{
        input::touch::{TouchInput, TouchPhase},
        window::WindowResolution,
    };

    #[test]
    fn keyboard_steers_and_accelerates() {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::ArrowUp);
        keys.press(KeyCode::KeyA);
        assert_eq!(keyboard_controls(&keys), Controls { throttle: 1.0, steer: 1.0 });
    }

    #[test]
    fn keyboard_brakes_and_steers_right() {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::ArrowDown);
        keys.press(KeyCode::KeyD);
        assert_eq!(keyboard_controls(&keys), Controls { throttle: -1.0, steer: -1.0 });
    }

    #[test]
    fn no_key_means_no_input() {
        assert_eq!(keyboard_controls(&ButtonInput::default()), Controls::default());
    }

    fn input_app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin))
            .init_resource::<Controls>()
            .add_systems(PreUpdate, read_input.after(bevy::input::InputSystems));
        let window = app
            .world_mut()
            .spawn((
                PrimaryWindow,
                Window { resolution: WindowResolution::new(800, 400), ..default() },
            ))
            .id();
        (app, window)
    }

    fn touch(phase: TouchPhase, position: Vec2, window: Entity) -> TouchInput {
        TouchInput { phase, position, window, force: None, id: 1 }
    }

    #[test]
    fn touch_overrides_the_keyboard_until_the_finger_lifts() {
        let (mut app, window) = input_app();
        let keys = &mut app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::ArrowUp);
        keys.press(KeyCode::KeyA);

        let at = Vec2::new(680.0, 320.0);
        app.world_mut().write_message(touch(TouchPhase::Started, at, window));
        app.update();
        assert_eq!(*app.world().resource::<Controls>(), Controls { throttle: 1.0, steer: 0.0 });

        app.world_mut().write_message(touch(TouchPhase::Ended, at, window));
        app.update();
        assert_eq!(*app.world().resource::<Controls>(), Controls { throttle: 1.0, steer: 1.0 });
    }

    /// The street with the ground that the player sees.
    fn dressed_street() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin, crate::SimulationPlugin))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Update, dress_the_ground);
        app.finish();
        app.cleanup();
        app.update();
        app
    }

    fn triangles(mesh: &Mesh) -> Vec<Triangle3d> {
        mesh.triangles().unwrap().collect()
    }

    #[test]
    fn the_player_sees_the_ground_that_the_bike_rides_on() {
        let mut app = dressed_street();
        let world = app.world_mut();
        let mut pieces = world.query_filtered::<(&Collider, &Mesh3d), With<Ground>>();
        let meshes = world.resource::<Assets<Mesh>>();
        let mut compared = 0;
        for (collider, mesh) in pieces.iter(world) {
            let seen = triangles(meshes.get(&mesh.0).unwrap());
            // The hanging edges are the only triangles that do not face up.
            let top = seen.iter().filter(|triangle| triangle.normal().unwrap().y > 0.5);
            for triangle in top.step_by(11) {
                let at = triangle.centroid();
                let from = at + Vec3::Y;
                let hit =
                    collider.cast_ray(Vec3::ZERO, Quat::IDENTITY, from, Vec3::NEG_Y, 2.0, true);
                let height = from.y - hit.unwrap().0;
                assert!((height - at.y).abs() < 1e-3, "{height} is not {} at {at}", at.y);
                compared += 1;
            }
        }
        assert!(compared > 10_000, "only {compared} triangles compared");
    }

    #[test]
    fn the_ground_stays_inside_the_triangle_budget() {
        const BUDGET: usize = 60_000;
        let mut app = dressed_street();
        let world = app.world_mut();
        let mut looks = world.query::<(&GlobalTransform, &Mesh3d, &VisibilityRange)>();
        let meshes = world.resource::<Assets<Mesh>>();
        let looks: Vec<_> = looks
            .iter(world)
            .map(|(place, mesh, range)| {
                let count = triangles(meshes.get(&mesh.0).unwrap()).len();
                (place.translation(), range, count)
            })
            .collect();
        // The camera looks towards -z, and a piece reaches half its length around its middle.
        let count = |camera: Vec3, all_around: bool| {
            let near = looks.iter().filter(|(place, range, _)| {
                let ahead = place.z - ground::PIECE_LENGTH / 2.0 < camera.z;
                range.is_visible_at_all(camera.distance(*place)) && (ahead || all_around)
            });
            near.map(|(_, _, count)| count).sum::<usize>()
        };
        let most = |all_around| {
            let cameras = (-300..=300i16).map(|z| Vec3::new(0.0, CAMERA_OFFSET.y, f32::from(z)));
            cameras.map(|camera| count(camera, all_around)).max().unwrap()
        };
        println!("ground: {} triangles all around, {} ahead", most(true), most(false));
        assert!((1..=BUDGET).contains(&most(true)), "{} triangles", most(true));
    }
}
