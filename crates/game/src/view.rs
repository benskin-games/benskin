//! Everything the player sees and presses.

use std::{f32::consts::FRAC_PI_2, marker::PhantomData};

use benskin_sim::{
    comfort::Mood,
    relief::{Relief, Surface},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::VisibilityRange,
    input::touch::Touches,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    window::PrimaryWindow,
};

use crate::{
    bike::{self, Bike, Controls},
    client::{self, Client},
    ground::{COARSE, Detail, FINE, Grid, Ground, Shape},
    hazard::{self, Goat, Puddle},
    street::{self, Bump},
    touch,
};

const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 4.0, 8.0);
const CAMERA_STIFFNESS: f32 = 5.0;

// The approved colours, from `style/palette.toml` in the `benskin-assets` repository.
const RIPE_PLANTAIN: Color = Color::srgb_u8(0xe8, 0xb6, 0x2c);
const BIKE_RED: Color = Color::srgb_u8(0xc8, 0x36, 0x2b);
const CHARCOAL: Color = Color::srgb_u8(0x1e, 0x1b, 0x1a);
const CREAM: Color = Color::srgb_u8(0xea, 0xdf, 0xc8);

/// Taller than the client behind, so the camera sees both.
const DRIVER_SIZE: Vec3 = Vec3::new(0.45, 1.15, 0.4);

// Together, they show the ground and the bike in their approved colours, even in the shade.
const SUNLIGHT: f32 = 4_000.0;
const SKY_LIGHT: f32 = 400.0;

/// Up to this distance from the camera, in metres, a piece of ground shows all its detail.
const FINE_UNTIL: f32 = 45.0;
/// Further than the camera sees, in metres.
const OUT_OF_SIGHT: f32 = 2_000.0;
/// Height of the edge that hangs from both ends of a piece, in metres. It hides the gap between
/// two pieces that show a different amount of detail.
const SKIRT: f32 = 0.3;

/// Camera, light, grey-box shapes and keyboard.
pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.62, 0.78, 0.88)))
            .insert_resource(GlobalAmbientLight { brightness: SKY_LIGHT, ..default() })
            .add_systems(Startup, spawn_camera)
            .add_systems(PreUpdate, read_input.after(bevy::input::InputSystems))
            .add_systems(Update, (dress_clients, dress_the_ground, follow));

        let bump = Cylinder::new(street::BUMP_RADIUS, street::BUMP_LENGTH);
        let boxed = Cuboid::from_size;
        add_look::<Bike>(app, bike_mesh(), Color::WHITE);
        add_look::<Bump>(app, bump.mesh().resolution(96), Color::srgb(0.95, 0.8, 0.2));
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
        DirectionalLight { illuminance: SUNLIGHT, ..default() },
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

/// A yellow box with red side covers on two dark wheels, with its driver.
fn bike_mesh() -> Mesh {
    let radius = bike::SIZE.x / 2.0;
    let body = Vec3::new(bike::SIZE.x, bike::SIZE.y - radius, bike::SIZE.z);
    let mut mesh = painted(Cuboid::from_size(body).into(), RIPE_PLANTAIN)
        .translated_by(Vec3::Y * (radius / 2.0));
    let covers = Vec3::new(bike::SIZE.x + 0.04, body.y * 0.5, body.z * 0.3);
    let covers = painted(Cuboid::from_size(covers).into(), BIKE_RED);
    let seat = Vec3::Y * ((bike::SIZE.y + DRIVER_SIZE.y) / 2.0);
    let driver = painted(Cuboid::from_size(DRIVER_SIZE).into(), CREAM).translated_by(seat);
    let wheels = [-0.5, 0.5].map(|side| {
        let axle = Vec3::new(0.0, radius - bike::SIZE.y / 2.0, side * bike::WHEELBASE);
        painted(Cylinder::new(radius, bike::SIZE.x * 0.6).into(), CHARCOAL)
            .rotated_by(Quat::from_rotation_z(FRAC_PI_2))
            .translated_by(axle)
    });
    for part in [covers, driver].iter().chain(&wheels) {
        // All parts have the same attributes, so merging them cannot fail.
        let _ = mesh.merge(part);
    }
    mesh
}

fn painted(mesh: Mesh, color: Color) -> Mesh {
    let colors = vec![color.to_linear().to_f32_array(); mesh.count_vertices()];
    mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

fn surface_color(surface: Surface) -> Color {
    match surface {
        Surface::Dust => Color::srgb_u8(0xc9, 0x8b, 0x5e),
        Surface::RedEarth => Color::srgb_u8(0xa8, 0x53, 0x2b),
        Surface::WetEarth => Color::srgb_u8(0x6b, 0x32, 0x19),
        Surface::Asphalt => Color::srgb_u8(0x4a, 0x4a, 0x4f),
    }
}

/// The piece of ground centred at `z` along the street, with its colours in its corners.
fn ground_mesh(relief: &Relief, z: f32, detail: Detail) -> Mesh {
    let Grid { mut corners, mut triangles, columns } = Grid::new(relief, z, detail);
    let first_of_last_row = corners.len() as u32 - columns;
    for (row, outwards) in [(0, false), (first_of_last_row, true)] {
        let hanging = corners.len() as u32;
        for column in 0..columns {
            let corner = corners[(row + column) as usize];
            corners.push(corner - Vec3::Y * SKIRT);
        }
        for column in 0..columns - 1 {
            let (top, low) = (row + column, hanging + column);
            let faces = [[top, low, top + 1], [top + 1, low, low + 1]];
            triangles.extend(faces.map(|[a, b, c]| if outwards { [a, b, c] } else { [a, c, b] }));
        }
    }

    let normals: Vec<_> = corners.iter().map(|at| normal(relief, at.x, z + at.z)).collect();
    let colors: Vec<_> = corners
        .iter()
        .map(|at| surface_color(relief.surface(at.x, z + at.z)).to_linear().to_f32_array())
        .collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(triangles.into_flattened()))
}

/// Read from the shape, not from the triangles: two pieces then meet without a visible line.
fn normal(relief: &Relief, x: f32, z: f32) -> Vec3 {
    const STEP: f32 = 0.125;
    let across = relief.height(x - STEP, z) - relief.height(x + STEP, z);
    let along = relief.height(x, z - STEP) - relief.height(x, z + STEP);
    Vec3::new(across, 2.0 * STEP, along).normalize()
}

/// Each piece has two meshes, and the camera sees one of them, depending on its distance.
fn dress_the_ground(
    mut commands: Commands,
    shape: Res<Shape>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    pieces: Query<(Entity, &Transform), Added<Ground>>,
) {
    if pieces.is_empty() {
        return;
    }
    let material = materials.add(StandardMaterial { perceptual_roughness: 1.0, ..default() });
    for (piece, transform) in &pieces {
        let mut look = |detail, from, until| {
            (
                Mesh3d(meshes.add(ground_mesh(&shape.0, transform.translation.z, detail))),
                MeshMaterial3d(material.clone()),
                VisibilityRange::abrupt(from, until),
            )
        };
        let nearby = look(FINE, 0.0, FINE_UNTIL);
        let far_away = look(COARSE, FINE_UNTIL, OUT_OF_SIGHT);
        commands.entity(piece).insert(nearby).with_child(far_away);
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
    // Without the pitch of the bike, or each bump would swing the camera.
    let wanted =
        bike.translation + Vec3::Y * CAMERA_OFFSET.y - bike::heading(&bike) * CAMERA_OFFSET.z;
    let blend = 1.0 - (-CAMERA_STIFFNESS * time.delta_secs()).exp();
    camera.translation = camera.translation.lerp(wanted, blend);
    camera.look_at(bike.translation + Vec3::Y, Vec3::Y);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ground;
    use avian3d::prelude::Collider;
    use bevy::{
        input::{
            InputPlugin,
            touch::{TouchInput, TouchPhase},
        },
        mesh::VertexAttributeValues,
        window::WindowResolution,
    };
    use std::collections::BTreeSet;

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

    /// The street with everything that the player sees.
    fn dressed_street() -> App {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>();
        app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin))
            .add_plugins((crate::SimulationPlugin, ViewPlugin));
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
    fn the_bike_is_yellow_with_red_covers_and_dark_wheels() {
        let mesh = bike_mesh();
        let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            unreachable!()
        };
        for part in [RIPE_PLANTAIN, BIKE_RED, CREAM, CHARCOAL] {
            assert!(colors.contains(&part.to_linear().to_f32_array()), "no {part:?} on the bike");
        }
        // The camera follows the bike, so it sees the back most of the time.
        let yellow = RIPE_PLANTAIN.to_linear().to_f32_array();
        let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let back = positions.iter().zip(colors).filter(|(at, _)| {
            let above_the_wheels = at[1] > 0.0;
            above_the_wheels && (at[2] - bike::SIZE.z / 2.0).abs() < 1e-3
        });
        assert!(back.clone().count() > 0);
        assert!(back.map(|(_, color)| color).all(|color| *color == yellow));
    }

    #[test]
    fn the_ground_shows_its_four_approved_colours() {
        let mut app = dressed_street();
        let world = app.world_mut();
        let mut pieces = world.query_filtered::<&Mesh3d, With<Ground>>();
        let meshes = world.resource::<Assets<Mesh>>();
        let mut shown = BTreeSet::new();
        for piece in pieces.iter(world) {
            let colors = meshes.get(&piece.0).unwrap().attribute(Mesh::ATTRIBUTE_COLOR);
            let Some(VertexAttributeValues::Float32x4(colors)) = colors else { unreachable!() };
            shown.extend(colors.iter().map(|&[red, green, blue, _]| {
                Srgba::from(LinearRgba::rgb(red, green, blue)).to_hex().to_lowercase()
            }));
        }
        let approved = ["#4a4a4f", "#6b3219", "#a8532b", "#c98b5e"].map(String::from);
        assert_eq!(shown, BTreeSet::from(approved));
    }

    #[test]
    fn the_street_stays_inside_the_triangle_budget() {
        const BUDGET: usize = 60_000;
        let mut app = dressed_street();
        let world = app.world_mut();
        let mut looks = world.query::<(&GlobalTransform, &Mesh3d, Option<&VisibilityRange>)>();
        let meshes = world.resource::<Assets<Mesh>>();
        let looks: Vec<_> = looks
            .iter(world)
            .map(|(place, mesh, range)| {
                let count = triangles(meshes.get(&mesh.0).unwrap()).len();
                (place.translation(), range, count)
            })
            .collect();
        assert!(looks.iter().any(|(_, range, _)| range.is_none()), "nothing but the ground");
        // The camera looks towards -z, and a piece reaches half its length around its middle.
        let count = |camera: Vec3, all_around: bool| {
            let near = looks.iter().filter(|(place, range, _)| {
                let ahead = place.z - ground::PIECE_LENGTH / 2.0 < camera.z;
                let shown = range.is_none_or(|it| it.is_visible_at_all(camera.distance(*place)));
                shown && (ahead || all_around)
            });
            near.map(|(_, _, count)| count).sum::<usize>()
        };
        let most = |all_around| {
            let cameras = (-300..=300i16).map(|z| Vec3::new(0.0, CAMERA_OFFSET.y, f32::from(z)));
            cameras.map(|camera| count(camera, all_around)).max().unwrap()
        };
        println!("{} triangles all around, {} ahead", most(true), most(false));
        assert!((1..=BUDGET).contains(&most(true)), "{} triangles", most(true));
    }

    /// A mesh of the ground, where it is, and from how far the camera sees it.
    type Drawn = (Vec3, VisibilityRange, Vec<Triangle3d>);

    fn drawn_ground(app: &mut App) -> Vec<Drawn> {
        let world = app.world_mut();
        let mut looks = world.query::<(&GlobalTransform, &Mesh3d, &VisibilityRange)>();
        let meshes = world.resource::<Assets<Mesh>>();
        let looks = looks.iter(world);
        looks
            .map(|(place, mesh, range)| {
                (place.translation(), range.clone(), triangles(meshes.get(&mesh.0).unwrap()))
            })
            .collect()
    }

    /// Where the camera is when the bike stands at `x`, `z` and heads along the street.
    fn camera_behind(x: f32, z: f32) -> Vec3 {
        Vec3::new(x, 0.0, z) + CAMERA_OFFSET
    }

    #[test]
    fn the_ground_takes_a_third_of_the_triangle_budget() {
        const LIMIT: usize = 20_000;
        let ground = drawn_ground(&mut dressed_street());
        let count = |camera: Vec3| -> usize {
            ground
                .iter()
                .filter(|(place, range, _)| range.is_visible_at_all(camera.distance(*place)))
                .map(|(.., triangles)| triangles.len())
                .sum()
        };
        let cameras = (-1_240..=1_240i16).flat_map(|step| {
            [0.0, 4.0, 15.0].map(|x| Vec3::new(x, CAMERA_OFFSET.y, f32::from(step) * 0.25))
        });
        let most = cameras.map(count).max().unwrap();
        println!("ground alone: {most} triangles all around");
        assert!((1..=LIMIT).contains(&most), "{most} triangles");
    }

    /// Otherwise the bike would seem to float or to sink.
    #[test]
    fn the_ground_around_the_bike_looks_as_high_as_it_is() {
        const AROUND: f32 = 2.0;
        let mut app = dressed_street();
        let ground = drawn_ground(&mut app);
        let world = app.world_mut();
        let mut pieces = world.query_filtered::<(&Transform, &Collider), With<Ground>>();
        let pieces: Vec<_> = pieces.iter(world).collect();
        let height = |at: Vec3| {
            let from = at + Vec3::Y;
            pieces.iter().find_map(|(piece, collider)| {
                let near = (piece.translation.z - at.z).abs() <= ground::PIECE_LENGTH / 2.0;
                let hit = near.then(|| {
                    collider.cast_ray(
                        piece.translation,
                        piece.rotation,
                        from,
                        Vec3::NEG_Y,
                        2.0,
                        true,
                    )
                });
                hit.flatten().map(|(distance, _)| from.y - distance)
            })
        };
        let mut compared = 0;
        for step in 0..=70i16 {
            let z = 280.0 - f32::from(step) * 8.0;
            for x in [0.0, 4.0, 11.0, 20.0] {
                let camera = camera_behind(x, z);
                let shown = ground
                    .iter()
                    .filter(|(place, range, _)| range.is_visible_at_all(camera.distance(*place)));
                for (place, _, triangles) in shown {
                    let tops = triangles.iter().filter(|it| it.normal().unwrap().y > 0.5);
                    for at in tops.map(|triangle| triangle.centroid() + *place) {
                        if (at.x - x).abs().max((at.z - z).abs()) < AROUND {
                            let height = height(at).unwrap();
                            assert!((at.y - height).abs() < 0.04, "{at} is not at {height}");
                            compared += 1;
                        }
                    }
                }
            }
        }
        assert!(compared > 10_000, "only {compared} triangles compared");
    }

    /// How much sunlight falls on the ground at `x`, `z`, next to that on level ground.
    fn sunlight(app: &mut App, x: f32, z: f32) -> f32 {
        let world = app.world_mut();
        let mut suns = world.query_filtered::<&Transform, With<DirectionalLight>>();
        let to_the_sun = -*suns.single(world).unwrap().forward();
        let mut pieces = world.query_filtered::<(&Transform, &Mesh3d), With<Ground>>();
        let meshes = world.resource::<Assets<Mesh>>();
        let at = Vec2::new(x, z);
        let (_, normal) = pieces
            .iter(world)
            .flat_map(|(piece, mesh)| {
                let mesh = meshes.get(&mesh.0).unwrap();
                let read = |id| mesh.attribute(id).unwrap().as_float3().unwrap();
                let places = read(Mesh::ATTRIBUTE_POSITION).iter();
                places.zip(read(Mesh::ATTRIBUTE_NORMAL)).map(|(place, normal)| {
                    let place = Vec3::from(*place) + piece.translation;
                    (place.xz().distance(at), Vec3::from(*normal))
                })
            })
            .min_by(|(near, _), (far, _)| near.total_cmp(far))
            .unwrap();
        normal.dot(to_the_sun).max(0.0) / to_the_sun.y
    }

    #[test]
    fn light_and_shade_show_a_pothole() {
        let mut app = dressed_street();
        // The first pothole of the street, as the player comes from +z.
        let hole = street::hole(1.6, -35.0);
        let halfway = hole.half_length / 2.0;
        let near_wall = sunlight(&mut app, hole.x, hole.z + halfway);
        let far_wall = sunlight(&mut app, hole.x, hole.z - halfway);
        println!("near wall {near_wall}, far wall {far_wall}");
        assert!((near_wall - far_wall).abs() > 0.5, "{near_wall} looks like {far_wall}");
    }
}
