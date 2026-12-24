//! Everything the player sees and presses.

use std::collections::BTreeMap;
use std::{f32::consts::FRAC_PI_2, marker::PhantomData};

use avian3d::prelude::{
    LinearVelocity, RigidBody, Sensor, SpatialQuery, SpatialQueryFilter, TransformInterpolation,
};
use benskin_sim::{
    comfort::Mood,
    map::{Area, Map},
    on_foot::{Push, WALKS_UP_TO},
    relief::{Relief, Surface},
};
use benskin_streaming::plugin::{StreamingPlugin, StreamingViewer};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::VisibilityRange,
    ecs::system::SystemParam,
    input::{gamepad::Gamepad, mouse::AccumulatedMouseMotion, touch::Touches},
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::view::Tonemapping,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

use crate::{
    bike::{self, Bike, Controls, Motorbike},
    bike_motion::{Moving, Pose},
    breakage::HitAt,
    bumps,
    camera::{CameraMode, Shot},
    client::{self, Client},
    crossing::Crosser,
    edge::Bank,
    ground::{self, Grid, Ground, Piece, Road, Shape, Stretch, Town, Yards},
    ground_look::{self, surface_color},
    hazard::{self, Goat, Puddle},
    look::{self, Captured, Device, Look as CameraLook, LookInput, LookSettings, Pad},
    mirror::{Eye, not_mirrored, seen_by_the_player},
    on_foot::{self, OnFoot, Steps},
    passenger_view::Sits,
    photo,
    runaway::Runner,
    settings_page::{self, Page, PageInput},
    sky::SkyPlugin,
    soil_look,
    textures::{self, TextureTier},
    touch::{self, Halves, OnButtons},
    water::{self, Pool, WaterPlugin},
    way_home::WalksHome,
    wet::{self, Wet, WetPlugin},
    work::Work,
};

/// How fast the camera follows the bike and its turns, per second.
const CAMERA_STIFFNESS: f32 = 5.0;
/// How fast the camera follows the mouse or the stick, per second: it evens out a nervous hand.
const LOOK_STIFFNESS: f32 = 12.0;
/// The middle of the driver's chest on a bike at rest, as high as his hands: above the ground, and
/// behind the middle of the bike, in metres.
const CHEST: Vec3 = Vec3::new(0.0, 1.1, 0.2);
/// The middle of his head is this far above it, in metres.
const NECK: f32 = 0.38;
/// How far in front of it he sees from: far enough for his own face to stay out of the picture.
const EYES: f32 = 0.15;
/// How much of the lean of the bike his head follows: all of it would turn the horizon too much.
const HEAD_LEAN: f32 = 0.4;
/// He looks a little down, at the road and his handlebar, in radians.
const EYES_DOWN: f32 = 0.3;
/// The vertical angle of the picture, in radians, and the wider one from the eyes of the driver.
const FIELD: f32 = std::f32::consts::FRAC_PI_4;
const DRIVER_FIELD: f32 = 1.25;
/// How far the camera stays from a wall or the ground in its way, in metres.
const CAMERA_CLEARANCE: f32 = 0.35;
/// How far behind itself the camera looks for ground or a wall that it would come too close to, in
/// metres.
const CAMERA_FEELER: f32 = 3.0;
/// Closest the camera comes to the bike when something is in its way, in metres.
const CLOSEST_CAMERA: f32 = 0.05;
/// A bike slower than this is stopped, in metres per second.
const BIKE_STOPPED: f32 = 0.1;
/// Held with the throttle, it rides slowly.
const SLOW_KEY: KeyCode = KeyCode::ShiftLeft;
/// Slowly enough for a bump, a crowd or a police check: 18 km/h.
const SLOW_THROTTLE: f32 = 0.36;
/// Keys that ride, which make the keyboard the device in use.
const RIDING_KEYS: [KeyCode; 8] = [
    KeyCode::ArrowUp,
    KeyCode::ArrowDown,
    KeyCode::ArrowLeft,
    KeyCode::ArrowRight,
    KeyCode::KeyW,
    KeyCode::KeyS,
    KeyCode::KeyA,
    KeyCode::KeyD,
];

// The approved colours, from `style/palette.toml` in the `benskin-assets` repository.
pub(crate) const RIPE_PLANTAIN: Color = Color::srgb_u8(0xe8, 0xb6, 0x2c);
pub(crate) const BIKE_RED: Color = Color::srgb_u8(0xc8, 0x36, 0x2b);
/// The shirt of an officer, in boxes.
pub(crate) const UNIFORM: Color = Color::srgb_u8(0x2f, 0x62, 0xa8);
pub(crate) const SKIN: Color = Color::srgb_u8(0x5a, 0x3a, 0x28);
pub(crate) const SHEET_METAL: Color = Color::srgb_u8(0x9f, 0xa8, 0xab);
pub(crate) const CHARCOAL: Color = Color::srgb_u8(0x1e, 0x1b, 0x1a);
pub(crate) const CREAM: Color = Color::srgb_u8(0xea, 0xdf, 0xc8);

/// Taller than the client behind, so the camera sees both.
pub(crate) const DRIVER_SIZE: Vec3 = Vec3::new(0.45, 1.15, 0.4);

/// The light sees each slope of the ground this many times steeper than it is. The real slopes are
/// too gentle to show a hole.
const SHOWN_SLOPE: f32 = 8.0;
/// No slope looks steeper than this. A slope that turns away from the sun would look black.
const STEEPEST_SHOWN: f32 = 0.45;

/// Up to this distance from the camera, in metres, a piece of ground shows all its detail. This is
/// just under the length of a piece, so two pieces do at most.
const NEAR: f32 = 20.0;
/// Up to this distance, it shows its holes and bumps. Four pieces of a street do at most, with the
/// near ones.
const MIDDLE: f32 = 40.0;
/// Further than the camera sees, in metres.
const OUT_OF_SIGHT: f32 = 2_000.0;
/// The part of the road, on each side of the middle, that shows the triangles of the collider.
const NEAR_ROAD: f32 = 3.0;

// Where the corners of the drawn ground are: distances from the middle of the street, in metres.
const NEAR_SIDES: [f32; 9] = [NEAR_ROAD, 3.5, 4.0, 5.0, 6.0, 8.0, 12.0, 19.0, 30.0];
/// The near sides, where another street leaves the main one.
const NEAR_STREET: [f32; 13] =
    [NEAR_ROAD, 3.5, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0, 12.0, 15.0, 19.0, 24.0, 30.0];
const MIDDLE_COLUMNS: [f32; 14] =
    [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 12.0, 19.0, 30.0];
const MIDDLE_STREET: [f32; 16] =
    [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 12.0, 15.0, 19.0, 24.0, 30.0];
// The same across the other streets.
const NEAR_OTHER: [f32; 15] =
    [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
const MIDDLE_OTHER: [f32; 8] = [0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 10.0];
const FAR_OTHER: [f32; 3] = [0.0, 4.0, 10.0];
const FAR_COLUMNS: [f32; 4] = [0.0, 4.5, 12.0, 30.0];
// Rows of cells along a piece.
const NEAR_SIDE_ROWS: u16 = 40;
const MIDDLE_ROWS: u16 = 17;
const MIDDLE_OTHER_ROWS: u16 = 12;
/// Cells on each side of a piece where the road can lie anywhere.
const MIDDLE_CROSSING: u16 = 20;
const FAR_ROWS: u16 = 2;
/// Cells on each side of a block that needs only two triangles where the ground is level. The last
/// one is a cell.
const LEVEL_BLOCKS: [u32; 3] = [4, 2, 1];
/// Length of a cell of a stretch seen from far, in metres.
const FAR_STEP: f32 = 20.0;
// How far around a corner the light looks for the slope there: half a cell, in metres.
const NEAR_REACH: f32 = 0.125;
const MIDDLE_REACH: f32 = 0.33;
const FAR_REACH: f32 = 2.5;

/// Height of the edge that hangs all around a mesh of the ground, in metres. It hides the gap
/// between two meshes that show a different amount of detail.
const SKIRT: f32 = 0.6;

/// How rough dry ground is, from 0 for a mirror to 1.
pub(crate) const DRY_ROUGHNESS: f32 = 1.0;

/// What covers the ground: the weather makes it darker and shinier.
#[derive(Resource)]
pub(crate) struct Earth(pub(crate) Handle<Wet>);

/// How every puddle looks.
#[derive(Resource)]
pub(crate) struct Pools {
    mesh: Handle<Mesh>,
    pub(crate) material: Handle<Pool>,
}

/// Camera, grey-box shapes and the controls of keyboard, mouse and gamepad.
pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((WetPlugin, WaterPlugin));
        // The game moves these 64 times a second. In between, a fast screen would show them standing
        // still. Outside the fixed steps, their `Transform` is now where the player sees them, and
        // the next step may undo whatever is written to it there.
        app.register_required_components::<Motorbike, TransformInterpolation>()
            .register_required_components::<Crosser, TransformInterpolation>()
            .register_required_components::<Goat, TransformInterpolation>()
            .register_required_components::<HitAt, TransformInterpolation>()
            .register_required_components::<Runner, TransformInterpolation>()
            .register_required_components::<WalksHome, TransformInterpolation>();
        let world = app.world_mut();
        let earth = StandardMaterial { perceptual_roughness: DRY_ROUGHNESS, ..matte(Color::WHITE) };
        let earth = wet::dry(earth, ground_look::palette());
        let earth = world.resource_mut::<Assets<Wet>>().add(earth);
        let puddle = world.resource_mut::<Assets<Pool>>().add(water::pool());
        let pool = world.resource_mut::<Assets<Mesh>>().add(pool(hazard::PUDDLE_SIZE));
        app.insert_resource(Earth(earth))
            .insert_resource(Pools { mesh: pool, material: puddle })
            .add_plugins(StreamingPlugin::<StandardMaterial>::new(TextureTier::Low.config()))
            .init_resource::<CameraLook>()
            .init_resource::<CameraMode>()
            .init_resource::<LookInput>()
            .init_resource::<LookSettings>()
            .init_resource::<Device>()
            .init_resource::<Captured>()
            .init_resource::<WasUsed>()
            .add_plugins(SkyPlugin)
            .add_systems(Startup, spawn_camera)
            .add_systems(
                PreUpdate,
                read_input
                    .after(bevy::input::InputSystems)
                    .after(PageInput)
                    .run_if(settings_page::riding),
            )
            .add_systems(PostStartup, (dress_the_map, ground_look::cover_the_ground))
            .add_systems(
                Update,
                (
                    (prepare_the_ground, dress_the_ground, join_the_far_look).chain(),
                    (dress_clients, dress_puddles, bumps::dress),
                    ((look_around, follow.run_if(not(photo::takes_pictures))).chain(),),
                ),
            );

        let boxed = Cuboid::from_size;
        add_look::<Bank>(app, boxed(Vec3::ONE), surface_color(Surface::RedEarth));
    }
}

fn spawn_camera(mut commands: Commands) {
    let shot = CameraMode::Behind.shot();
    let target = shot.target();
    let place = Transform::from_translation(target + shot.arm(0.0, Vec2::ZERO));
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection { fov: FIELD, ..default() }),
        Tonemapping::None,
        seen_by_the_player(),
        place.looking_at(target, Vec3::Y),
        StreamingViewer::new(textures::LOOKAHEAD),
    ));
}

/// What the pad sends, so a new push is told apart from a stick at rest that drifts.
const PAD_STEP: f32 = 0.02;

/// Which devices were used the previous frame, so a new push or key press is seen.
#[derive(Resource, Default)]
struct WasUsed {
    pad: Pad,
    keys: bool,
    touch: bool,
}

/// Whether the sticks or triggers moved enough to be the player using the pad.
fn pad_moved(pad: &Pad, before: &Pad) -> bool {
    let far = |now: f32, then: f32| (now - then).abs() > PAD_STEP;
    far(pad.left_stick.x, before.left_stick.x)
        || far(pad.left_stick.y, before.left_stick.y)
        || far(pad.right_stick.x, before.right_stick.x)
        || far(pad.right_stick.y, before.right_stick.y)
        || far(pad.right_trigger, before.right_trigger)
        || far(pad.left_trigger, before.left_trigger)
        || pad.look_back != before.look_back
}

#[allow(clippy::too_many_arguments)]
fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    touches: Res<Touches>,
    gamepads: Query<&Gamepad>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
    (halves, on_buttons): (Option<Res<Halves>>, Option<Res<OnButtons>>),
    mut controls: ResMut<Controls>,
    look_input: Option<ResMut<LookInput>>,
    (steps, walkers): (Option<ResMut<Steps>>, Query<(), With<OnFoot>>),
    device: Option<ResMut<Device>>,
    captured: Option<ResMut<Captured>>,
    was_used: Option<ResMut<WasUsed>>,
) {
    let keyboard = keyboard_controls(&keys);
    let halves = halves.map_or_else(Halves::default, |halves| *halves);
    let touching = touches.iter().next().is_some();
    let on_buttons = on_buttons.map(|on_buttons| on_buttons.clone()).unwrap_or_default();
    let fingers = || {
        let riding = touches.iter().filter(|touch| !on_buttons.fingers.contains(&touch.id()));
        riding.map(|touch| {
            let shift = halves.shift(touch.start_position(), window.width());
            (touch.id(), touch.start_position() + shift, touch.position() + shift)
        })
    };
    // A pad with a resting stick that drifts must not take over from the keyboard.
    let pad = gamepads.iter().map(Pad::read).find(Pad::used).unwrap_or_default();
    let pad_active = pad.used();
    let keys_active = keys.any_pressed(RIDING_KEYS);

    let mut captured_now = captured.as_ref().is_some_and(|it| it.0);
    let clicked = window.focused && buttons.just_pressed(MouseButton::Left) && !on_buttons.mouse;
    if captured_now && (keys.just_pressed(KeyCode::Escape) || !window.focused) {
        captured_now = false;
        if let Ok(mut options) = cursor.single_mut() {
            options.grab_mode = CursorGrabMode::None;
            options.visible = true;
        }
    } else if clicked {
        captured_now = true;
        if let Ok(mut options) = cursor.single_mut() {
            options.grab_mode = CursorGrabMode::Locked;
            options.visible = false;
        }
    }
    if let Some(mut captured) = captured {
        captured.0 = captured_now;
    }

    let prev_pad = was_used.as_ref().map_or(pad, |it| it.pad);
    let prev_keys = was_used.as_ref().is_some_and(|it| it.keys);
    let prev_touch = was_used.as_ref().is_some_and(|it| it.touch);
    let pad_new = pad_active && pad_moved(&pad, &prev_pad);
    let keys_new = keys_active && !prev_keys;
    let mouse_moved = captured_now && motion.delta != Vec2::ZERO;
    let current = device.as_ref().map_or(Device::Touch, |device| **device);
    let next = if touching {
        Device::Touch
    } else if pad_new {
        Device::Gamepad
    } else if keys_new || clicked || mouse_moved {
        Device::Keys
    } else if current == Device::Touch && prev_touch && pad_active && !keys_active {
        Device::Gamepad
    } else if keys_active
        && !pad_active
        && (current == Device::Gamepad || (current == Device::Touch && prev_touch))
    {
        Device::Keys
    } else {
        current
    };
    if let Some(mut device) = device
        && *device != next
    {
        *device = next;
    }
    if let Some(mut was_used) = was_used {
        was_used.pad = pad;
        was_used.keys = keys_active;
        was_used.touch = touching;
    }

    let on_foot = !walkers.is_empty();
    if let Some(mut steps) = steps {
        let push = if !on_foot {
            Push::default()
        } else if touching {
            touch::steps(fingers(), window.size())
        } else if next == Device::Gamepad {
            pad.steps()
        } else {
            keyboard_steps(&keys)
        };
        steps.set_if_neq(Steps(push));
    }
    *controls = if on_foot {
        Controls::default()
    } else if touching {
        touch::controls(fingers(), window.size()).unwrap_or(keyboard)
    } else if next == Device::Gamepad {
        pad.controls()
    } else {
        keyboard
    };

    let mouse = if captured_now && motion.delta.is_finite() { motion.delta } else { Vec2::ZERO };
    let pad_looks = next == Device::Gamepad;
    let back =
        (captured_now && buttons.pressed(MouseButton::Middle)) || (pad_looks && pad.look_back);
    if let Some(mut input) = look_input {
        let stick = if pad_looks { pad.right_stick } else { Vec2::ZERO };
        *input = LookInput { mouse, stick, back };
    }
}

fn keyboard_controls(keys: &ButtonInput<KeyCode>) -> Controls {
    let axis = |positive: [KeyCode; 2], negative: [KeyCode; 2]| {
        f32::from(i8::from(keys.any_pressed(positive)) - i8::from(keys.any_pressed(negative)))
    };
    let throttle = axis([KeyCode::ArrowUp, KeyCode::KeyW], [KeyCode::ArrowDown, KeyCode::KeyS]);
    let slowly = throttle > 0.0 && keys.pressed(SLOW_KEY);
    Controls {
        throttle: if slowly { SLOW_THROTTLE } else { throttle },
        steer: axis([KeyCode::ArrowLeft, KeyCode::KeyA], [KeyCode::ArrowRight, KeyCode::KeyD]),
    }
}

/// The same keys walk. Shift, which rides slowly, also keeps him from running.
fn keyboard_steps(keys: &ButtonInput<KeyCode>) -> Push {
    let Controls { throttle, steer } = keyboard_controls(keys);
    let push = Vec2::new(-steer, if throttle > 0.0 { 1.0 } else { throttle });
    let most = if keys.pressed(SLOW_KEY) { WALKS_UP_TO } else { 1.0 };
    let push = push.normalize_or_zero() * most;
    Push { right: push.x, ahead: push.y }
}

/// The grey-box shape and colour of every `Body`.
#[derive(Resource)]
struct Look<Body> {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    body: PhantomData<Body>,
}

/// A material without any shine: a shine lays a white haze over the approved colours, and over the
/// dark side of a bump or a hole.
pub(crate) fn matte(color: Color) -> StandardMaterial {
    StandardMaterial { base_color: color, reflectance: 0.0, ..default() }
}

fn add_look<Body: Component>(
    app: &mut App,
    shape: impl Into<Mesh>,
    material: impl Into<StandardMaterial>,
) {
    let world = app.world_mut();
    let mesh = world.resource_mut::<Assets<Mesh>>().add(shape);
    let material = world.resource_mut::<Assets<StandardMaterial>>().add(material);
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

/// Things of this kind that nobody sees yet.
type Bare<Kind> = (With<Kind>, Without<Mesh3d>);

fn dress_puddles(
    mut commands: Commands,
    pools: Res<Pools>,
    town: Res<Town>,
    puddles: Query<(Entity, &Transform), Bare<Puddle>>,
) {
    for (puddle, place) in &puddles {
        let at = place.translation.xz();
        let soils = town.0.soils();
        // Sand sinks, so water on earth that drinks well stays clear. Clay floats.
        let earth = water::made_of(soil_look::mud(&soils, at), soils.drinks(at.x, at.y));
        let look = (Mesh3d(pools.mesh.clone()), MeshMaterial3d(pools.material.clone()));
        commands.entity(puddle).insert((look, earth, not_mirrored()));
    }
}

/// A box of this colour with red side covers, without wheels.
pub(crate) fn body_mesh(color: Color) -> Mesh {
    let radius = bike::SIZE.x / 2.0;
    let body = Vec3::new(bike::SIZE.x, bike::SIZE.y - radius, bike::SIZE.z);
    let mut mesh =
        painted(Cuboid::from_size(body).into(), color).translated_by(Vec3::Y * (radius / 2.0));
    let covers = Vec3::new(bike::SIZE.x + 0.04, body.y * 0.5, body.z * 0.3);
    // Both have the same attributes, so merging them cannot fail.
    let _ = mesh.merge(&painted(Cuboid::from_size(covers).into(), BIKE_RED));
    mesh
}

/// The same box on two dark wheels, with its driver.
pub(crate) fn bike_mesh_in(color: Color) -> Mesh {
    let mut mesh = parked_bike_mesh_in(color);
    let seat = Vec3::Y * ((bike::SIZE.y + DRIVER_SIZE.y) / 2.0);
    // All parts have the same attributes, so merging them cannot fail.
    let _ = mesh.merge(&painted(Cuboid::from_size(DRIVER_SIZE).into(), CREAM).translated_by(seat));
    mesh
}

/// The same without its driver.
pub(crate) fn parked_bike_mesh_in(color: Color) -> Mesh {
    let radius = bike::SIZE.x / 2.0;
    let mut mesh = body_mesh(color);
    let wheels = [-0.5, 0.5].map(|side| {
        let axle = Vec3::new(0.0, radius - bike::SIZE.y / 2.0, side * bike::WHEELBASE);
        painted(Cylinder::new(radius, bike::SIZE.x * 0.6).into(), CHARCOAL)
            .rotated_by(Quat::from_rotation_z(FRAC_PI_2))
            .translated_by(axle)
    });
    for part in &wheels {
        // All parts have the same attributes, so merging them cannot fail.
        let _ = mesh.merge(part);
    }
    mesh
}

pub(crate) fn painted(mesh: Mesh, color: Color) -> Mesh {
    let colors = vec![color.to_linear().to_f32_array(); mesh.count_vertices()];
    mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

/// Which corners a mesh of the ground has, and how it looks.
struct Detail {
    /// Places along `x` around the middle of the mesh, in metres.
    columns: Vec<f32>,
    /// The same along `z`.
    rows: Vec<f32>,
    /// How far around a corner the light looks for the slope there.
    reach: f32,
    /// From how far the camera sees it, and up to how far.
    seen: (f32, f32),
}

/// The ground around `middle`. The shader draws what covers it.
fn ground_mesh(relief: &Relief, middle: (f32, f32), detail: &Detail) -> Mesh {
    let &Detail { ref columns, ref rows, reach, .. } = detail;
    let Grid { mut corners, triangles, columns } = Grid::over(relief, middle, columns, rows);
    let mut triangles = without_level_cells(&corners, triangles, columns);
    let last_row = corners.len() as u32 - columns;
    let last_column = columns - 1;
    // Counter-clockwise from above.
    let edge: Vec<u32> = (0..last_row)
        .step_by(columns as usize)
        .chain(last_row..last_row + last_column)
        .chain((0..last_row).step_by(columns as usize).map(|row| last_row + last_column - row))
        .chain((1..=last_column).rev())
        .collect();
    let hanging = corners.len() as u32;
    let length = edge.len() as u32;
    corners.extend(
        edge.iter().map(|&top| corners[top as usize] - Vec3::Y * SKIRT).collect::<Vec<_>>(),
    );
    for (at, &top) in (0..length).zip(&edge) {
        let after = (at + 1) % length;
        let (next, low, next_low) = (edge[after as usize], hanging + at, hanging + after);
        triangles.extend([[top, low, next], [next, low, next_low]]);
    }

    let normals: Vec<_> = corners
        .iter()
        .map(|at| shown_normal(relief, middle.0 + at.x, middle.1 + at.z, reach))
        .collect();
    let marks: Vec<_> = corners
        .iter()
        .map(|at| ground_look::marks(relief, middle.0 + at.x, middle.1 + at.z))
        .collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, marks)
        .with_inserted_indices(Indices::U32(triangles.into_flattened()))
}

/// The same triangles, but two for each block of cells that is level, the largest blocks first.
/// The corners between them stay on straight lines, so no gap opens.
fn without_level_cells(corners: &[Vec3], triangles: Vec<[u32; 3]>, columns: u32) -> Vec<[u32; 3]> {
    let cells = (columns - 1, corners.len() as u32 / columns - 1);
    let fits = |cells: u32| cells.is_multiple_of(LEVEL_BLOCKS[0]);
    if !fits(cells.0) || !fits(cells.1) {
        return triangles;
    }
    let is_level = |first: u32, side: u32| {
        let mut rows = (0..=side).map(|row| (first + row * columns) as usize);
        rows.all(|at| corners[at..=at + side as usize].iter().all(|it| it.y == 0.0))
    };
    let mut left = Vec::with_capacity(triangles.len());
    let mut done = vec![false; corners.len()];
    for side in LEVEL_BLOCKS {
        for row in (0..cells.1).step_by(side as usize) {
            for column in (0..cells.0).step_by(side as usize) {
                let corner = row * columns + column;
                if done[corner as usize] || !(side == 1 || is_level(corner, side)) {
                    continue;
                }
                for row in 0..side {
                    let from = (corner + row * columns) as usize;
                    done[from..from + side as usize].fill(true);
                }
                let (beside, next) = (corner + side, corner + side * columns);
                left.extend([[corner, next, beside], [beside, next, next + side]]);
            }
        }
    }
    left
}

/// Which way the ground seems to face, from its heights at `reach` metres on each side. It comes
/// from the shape and not from the triangles, so two meshes with the same reach meet without a
/// visible line.
fn shown_normal(relief: &Relief, x: f32, z: f32, reach: f32) -> Vec3 {
    let across = relief.height(x - reach, z) - relief.height(x + reach, z);
    let along = relief.height(x, z - reach) - relief.height(x, z + reach);
    show_slope(Vec2::new(across, along) / (2.0 * reach))
}

/// Which way ground seems to face, when it falls by `slope` towards `+x` and `+z` for each metre.
pub(crate) fn show_slope(slope: Vec2) -> Vec3 {
    let slope = slope * SHOWN_SLOPE;
    let shown = slope / (1.0 + (slope / STEEPEST_SHOWN).length_squared()).sqrt();
    Vec3::new(shown.x, 1.0, shown.y).normalize()
}

/// The same places on the left of the middle, from left to right.
fn left_of(right: &[f32]) -> Vec<f32> {
    right.iter().rev().map(|x| -x).collect()
}

/// The same places on both sides of the middle, from left to right.
fn on_both_sides(left: &[f32], right: &[f32]) -> Vec<f32> {
    let mut places = left_of(left);
    places.extend(right.iter().filter(|x| **x != 0.0));
    places
}

/// Rows of the same length, and one more at each end where the collider has one.
fn with_a_row_next_to_the_ends(cells: u16) -> Vec<f32> {
    let mut rows = ground::even(cells);
    let fine = ground::even(ground::ROWS);
    rows.insert(rows.len() - 1, fine[fine.len() - 2]);
    rows.insert(1, fine[1]);
    rows
}

/// The meshes of a piece, with less and less detail. The camera sees the ones for its distance.
fn details(road: Road) -> Vec<Detail> {
    let detail =
        |columns, rows, reach, from, until| Detail { columns, rows, reach, seen: (from, until) };
    let Road::Main { left, right } = road else {
        // The corners of the near mesh are corners of the collider.
        let along = |cells| ground::even(cells);
        let near = on_both_sides(&NEAR_OTHER, &NEAR_OTHER);
        let middle = on_both_sides(&MIDDLE_OTHER, &MIDDLE_OTHER);
        let far = on_both_sides(&FAR_OTHER, &FAR_OTHER);
        let turned = |columns, rows| {
            if road == Road::Across { (rows, columns) } else { (columns, rows) }
        };
        let (near, near_rows) = if road == Road::Crossing {
            (along(ground::SIDE_CELLS), along(ground::SIDE_CELLS))
        } else {
            turned(near, along(ground::SIDE_CELLS))
        };
        let (middle, middle_rows) = if road == Road::Crossing {
            (along(MIDDLE_CROSSING), along(MIDDLE_CROSSING))
        } else {
            turned(middle, along(MIDDLE_OTHER_ROWS))
        };
        let (far, far_rows) = if road == Road::Crossing {
            (along(FAR_ROWS), along(FAR_ROWS))
        } else {
            turned(far, along(FAR_ROWS))
        };
        return vec![
            detail(near, near_rows, NEAR_REACH, 0.0, NEAR),
            detail(middle, middle_rows, MIDDLE_REACH, NEAR, MIDDLE),
            detail(far, far_rows, FAR_REACH, MIDDLE, OUT_OF_SIGHT),
        ];
    };
    let near_road = ground::columns().into_iter().filter(|x| x.abs() <= NEAR_ROAD).collect();
    let near = |street| if street { &NEAR_STREET[..] } else { &NEAR_SIDES[..] };
    let near_rows = ground::even(NEAR_SIDE_ROWS);
    let middle = |street| if street { &MIDDLE_STREET[..] } else { &MIDDLE_COLUMNS[..] };
    vec![
        detail(near_road, ground::even(ground::ROWS), NEAR_REACH, 0.0, NEAR),
        detail(left_of(near(left)), near_rows.clone(), NEAR_REACH, 0.0, NEAR),
        detail(near(right).to_vec(), near_rows, NEAR_REACH, 0.0, NEAR),
        detail(
            on_both_sides(middle(left), middle(right)),
            // The heights of the last row fit the next piece, and only there.
            with_a_row_next_to_the_ends(MIDDLE_ROWS),
            MIDDLE_REACH,
            NEAR,
            MIDDLE,
        ),
        detail(
            on_both_sides(&FAR_COLUMNS, &FAR_COLUMNS),
            ground::even(FAR_ROWS),
            FAR_REACH,
            MIDDLE,
            OUT_OF_SIGHT,
        ),
    ]
}

/// The meshes of a piece of ground, in the order of its details.
fn piece_meshes(relief: &Relief, piece: Piece) -> Vec<(Mesh, VisibilityRange)> {
    details(piece.road)
        .iter()
        .map(|detail| {
            let (from, until) = detail.seen;
            (ground_mesh(relief, piece.middle, detail), VisibilityRange::abrupt(from, until))
        })
        .collect()
}

/// A stretch as the camera sees it before its pieces exist: one mesh with little detail.
fn far_mesh(relief: &Relief, stretch: &Stretch) -> Mesh {
    let area = stretch.area();
    let (width, length) = area.size();
    let middle = area.middle();
    let ends = |length: f32| vec![-length / 2.0, length / 2.0];
    if !stretch.is_main() {
        // The other streets are never shown like this near the bike, and houses hide most of
        // them: from there, nobody sees that they are not level.
        let detail = Detail {
            columns: ends(width),
            rows: ends(length),
            reach: FAR_REACH,
            seen: (0.0, OUT_OF_SIGHT),
        };
        return ground_mesh(&Relief::flat(), middle, &detail);
    }
    let cells = (length / FAR_STEP).round().max(1.0) as u16;
    let rows =
        (0..=cells).map(|cell| length * (f32::from(cell) / f32::from(cells) - 0.5)).collect();
    let columns = on_both_sides(&FAR_COLUMNS, &FAR_COLUMNS);
    let detail = Detail { columns, rows, reach: FAR_REACH, seen: (0.0, OUT_OF_SIGHT) };
    ground_mesh(&relief.within(&area), middle, &detail)
}

/// The meshes of a piece that another thread makes.
#[derive(Component)]
struct Dressing(Option<Work<Vec<(Mesh, VisibilityRange)>>>);

/// A piece that the camera can see.
#[derive(Component)]
struct Dressed;

/// Starts to make the meshes of each new piece.
fn prepare_the_ground(
    mut commands: Commands,
    shape: Res<Shape>,
    pieces: Query<(Entity, &Ground), Added<Ground>>,
) {
    for (entity, &Ground(piece)) in &pieces {
        let relief = shape.0.within(&piece.area());
        let work = Work::start(move || piece_meshes(&relief, piece));
        commands.entity(entity).insert(Dressing(Some(work)));
    }
}

/// Shows the pieces whose meshes are ready. The camera waits only for the ones next to it: the
/// others still look right from far. One piece in each frame, so that no frame is late.
fn dress_the_ground(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    earth: Res<Earth>,
    camera: Single<&Transform, Eye>,
    mut pieces: Query<(Entity, &Ground, &mut Dressing)>,
) {
    let Vec3 { x, z, .. } = camera.translation;
    let mut left = 1;
    for (entity, ground, mut dressing) in &mut pieces {
        let urgent = ground.0.area().distance(x, z) < NEAR;
        if !urgent && (left == 0 || !dressing.0.as_ref().is_some_and(Work::is_ready)) {
            continue;
        }
        let Some(work) = dressing.0.take() else { continue };
        left -= i32::from(!urgent);
        let mut looks = work.finish().into_iter().map(|(mesh, range)| {
            let material = MeshMaterial3d(earth.0.clone());
            (Mesh3d(meshes.add(mesh)), material, range, NotShadowCaster, not_mirrored())
        });
        let mut piece = commands.entity(entity);
        piece.remove::<Dressing>().insert((Dressed, Visibility::default()));
        if let Some(own) = looks.next() {
            piece.insert(own);
        }
        for look in looks {
            piece.with_child(look);
        }
    }
}

/// The far look of each stretch, and the yards. They never go away.
fn dress_the_map(
    mut commands: Commands,
    shape: Res<Shape>,
    mut meshes: ResMut<Assets<Mesh>>,
    earth: Res<Earth>,
    stretches: Query<(Entity, &Stretch)>,
    yards: Query<Entity, With<Yards>>,
    town: Res<Town>,
) {
    for (entity, stretch) in &stretches {
        let (x, z) = stretch.area().middle();
        let look = FarLook {
            hanging: far_mesh(&shape.0, stretch).translated_by(Vec3::new(x, 0.0, z)),
            level: (!stretch.is_main()).then(|| level_mesh(&shape.0, &stretch.area())),
            part: (x / FAR_PART).round() as i32,
        };
        commands.entity(entity).insert(look);
    }
    for entity in &yards {
        let look = Mesh3d(meshes.add(yards_mesh(&shape.0, &town.0)));
        commands.entity(entity).insert((
            look,
            MeshMaterial3d(earth.0.clone()),
            NotShadowCaster,
            not_mirrored(),
        ));
    }
}

fn yards_mesh(relief: &Relief, map: &Map) -> Mesh {
    let (corners, triangles) = ground::yards_grid(map);
    level(relief, corners, triangles)
}

/// Two triangles, without a hanging edge.
fn level_mesh(relief: &Relief, area: &Area) -> Mesh {
    let (low, high) = (area.low, area.high);
    let corners = [(low.0, low.1), (high.0, low.1), (low.0, high.1), (high.0, high.1)];
    let corners = corners.map(|(x, z)| Vec3::new(x, 0.0, z)).to_vec();
    level(relief, corners, vec![[0, 2, 1], [1, 2, 3]])
}

fn level(relief: &Relief, corners: Vec<Vec3>, triangles: Vec<[u32; 3]>) -> Mesh {
    let marks: Vec<_> = corners.iter().map(|at| ground_look::marks(relief, at.x, at.z)).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; corners.len()])
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, marks)
        .with_inserted_indices(Indices::U32(triangles.into_flattened()))
}

/// A stretch as it looks from far, where it is on the map, and the part of the map that it is in.
#[derive(Component)]
struct FarLook {
    /// With an edge that hangs all around it.
    hanging: Mesh,
    /// For a stretch that looks level: without that edge, where all ground around it is level too.
    level: Option<Mesh>,
    part: i32,
}

/// The far looks of all stretches in one part of the map together: one draw call for all of them.
#[derive(Component)]
struct FarGround(i32);

/// How wide a part of the map is, along `x`, in metres: about a neighbourhood. The camera leaves
/// out the parts that it does not see.
const FAR_PART: f32 = 340.0;

/// Shows the far look of a stretch until all its pieces are dressed. The mesh is only made again
/// when that changes: it has few triangles.
fn join_the_far_look(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    earth: Res<Earth>,
    stretches: Query<(Entity, &Stretch, &FarLook)>,
    dressed: Query<(), With<Dressed>>,
    ground: Query<(Entity, &FarGround)>,
    mut before: Local<BTreeMap<i32, Vec<(Entity, bool)>>>,
) {
    let is_far = |stretch: &Stretch| {
        let here = stretch.here();
        here.is_empty() || !here.iter().all(|&piece| dressed.contains(piece))
    };
    let uneven = stretches.iter().filter(|(_, stretch, _)| stretch.is_main() || !is_far(stretch));
    let uneven: Vec<Area> = uneven.map(|(_, stretch, _)| stretch.area().grown(1.0)).collect();
    let mut now: BTreeMap<i32, Vec<(Entity, bool)>> = BTreeMap::new();
    for (entity, stretch, look) in &stretches {
        let part = now.entry(look.part).or_default();
        if is_far(stretch) {
            part.push((entity, uneven.iter().any(|area| area.overlaps(&stretch.area()))));
        }
    }
    for (&part, far) in now.iter().filter(|(part, far)| before.get(part) != Some(far)) {
        let looks = far.iter().filter_map(|&(stretch, hangs)| {
            let (.., look) = stretches.get(stretch).ok()?;
            Some(if hangs { &look.hanging } else { look.level.as_ref().unwrap_or(&look.hanging) })
        });
        let joined = looks.cloned().reduce(|mut all, look| {
            // All of them have the same attributes, so merging them cannot fail.
            let _ = all.merge(&look);
            all
        });
        for (old, _) in ground.iter().filter(|(_, ground)| ground.0 == part) {
            commands.entity(old).despawn();
        }
        if let Some(joined) = joined {
            commands.spawn((
                Name::new("Far ground"),
                FarGround(part),
                Mesh3d(meshes.add(joined)),
                MeshMaterial3d(earth.0.clone()),
                NotShadowCaster,
                not_mirrored(),
            ));
        }
    }
    *before = now;
}

/// How far the mesh of a puddle reaches beyond its usual shore. `water.wesl` cuts an uneven shore
/// out of it, which is as large as the puddle on average.
const SHORE: f32 = 1.28;

/// Water lying on the road: it is 1 cm above its level, so the water and the
/// ground never flicker.
fn pool(size: Vec3) -> Mesh {
    Circle::new(0.5)
        .mesh()
        .resolution(24)
        .build()
        .rotated_by(Quat::from_rotation_x(-FRAC_PI_2))
        .scaled_by((size * SHORE).with_y(1.0))
        .translated_by(Vec3::Y * 0.01)
}

/// The mood a client's colour shows.
#[derive(Component, PartialEq)]
struct ShownMood(Mood);

/// Once the model of a client is there, only the sign shows their mood.
type IsABox = (Changed<Client>, Without<Sits>);

fn dress_clients(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    clients: Query<(Entity, &Client, Option<&ShownMood>), IsABox>,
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

fn look_around(
    time: Res<Time>,
    input: Res<LookInput>,
    settings: Res<LookSettings>,
    bike: Option<Single<&LinearVelocity, With<Bike>>>,
    mut look: ResMut<CameraLook>,
) {
    // On foot the bike stands still, so the view stays where the player turned it: that is ahead.
    let moving = bike.is_some_and(|speed| speed.length() > BIKE_STOPPED);
    let next = look::step(*look, *input, *settings, moving, time.delta_secs());
    if *look != next {
        *look = next;
    }
}

/// The bike with its place and how it leans, without the camera.
type BikePlace<'w, 's> = Single<
    'w,
    's,
    (Entity, &'static Transform, Option<&'static Moving>),
    (With<Bike>, Without<Camera3d>),
>;

/// The driver off the bike.
type Walker = (Entity, &'static OnFoot, &'static Transform);

/// Where the camera is on its way around the bike. It moves along a circle: a straight way to the
/// other side would pass through the bike.
pub(crate) struct Orbit {
    /// The place of the bike that the camera has caught up with.
    bike: Vec3,
    /// Direction of the bike that the camera has caught up with, in radians.
    heading: f32,
    look: Vec2,
    looks_back: bool,
    /// Share of its distance that the camera has, less than 1 after a wall in its way.
    reach: f32,
    /// On its way to the shot of the mode that the player chose.
    shot: Shot,
    /// How far the picture turns aside to show the bike beside the settings page, in radians.
    aside: f32,
}

impl Orbit {
    /// Follows a bike at `bike` for `seconds`.
    fn follow(&mut self, bike: Vec3, heading: f32, look: &CameraLook, shot: Shot, seconds: f32) {
        let blend = |stiffness: f32| 1.0 - (-stiffness * seconds).exp();
        let bike_blend = blend(CAMERA_STIFFNESS);
        self.bike = self.bike.lerp(bike, bike_blend);
        self.heading += look::wrap_half_turn(heading - self.heading) * bike_blend;
        self.reach += (1.0 - self.reach) * bike_blend;
        self.shot = self.shot.towards(shot, bike_blend);
        let asked = Vec2::new(look.yaw(), look.pitch());
        // Looking back is a glance: the camera cuts there and back.
        if self.looks_back == look.back() {
            let way = Vec2::new(look::wrap_half_turn(asked.x - self.look.x), asked.y - self.look.y);
            self.look += way * blend(LOOK_STIFFNESS);
        } else {
            self.look = asked;
            self.looks_back = look.back();
        }
    }
}

/// Time for the camera. It still moves behind the settings page, which stops the ride, so that the
/// player sees each camera there.
#[derive(SystemParam)]
pub(crate) struct CameraClock<'w> {
    ride: Res<'w, Time<Virtual>>,
    game: Res<'w, Time>,
    real: Res<'w, Time<Real>>,
    steps: Res<'w, Time<Fixed>>,
}

impl CameraClock<'_> {
    fn seconds(&self) -> f32 {
        if self.ride.is_paused() {
            self.real.delta_secs().min(self.ride.max_delta().as_secs_f32())
        } else {
            self.game.delta_secs()
        }
    }
}

pub(crate) fn follow(
    clock: CameraClock,
    (look, mode, page): (Res<CameraLook>, Res<CameraMode>, Option<Res<Page>>),
    bike: BikePlace,
    walker: Option<Single<Walker, Without<Camera3d>>>,
    camera: Single<(&mut Transform, &mut Projection), Eye>,
    mut orbit: Local<Option<Orbit>>,
    (spatial, solids): (SpatialQuery, Solids),
) {
    let (bike_entity, bike, moving) = *bike;
    let (mut camera, mut projection) = camera.into_inner();
    let walker = walker.map(|walker| *walker);
    let (place, heading) = match walker {
        // As high above the ground as the middle of the bike.
        Some((_, driver, place)) => {
            let down = Vec3::Y * (on_foot::HEIGHT - bike::SIZE.y) / 2.0;
            (place.translation - down, driver.view)
        }
        // Without the pitch of the bike, or each bump would swing the camera.
        None => {
            let ahead = bike::heading(bike);
            (bike.translation, (-ahead.x).atan2(-ahead.z))
        }
    };
    let from_his_eyes = *mode == CameraMode::Driver && walker.is_none();
    let orbit = orbit.get_or_insert_with(|| {
        let look = Vec2::new(look.yaw(), look.pitch());
        let shot = CameraMode::Behind.shot();
        let bike = camera.translation - shot.target() - shot.arm(heading, look);
        Orbit { bike, heading, look, looks_back: false, reach: 1.0, shot, aside: 0.0 }
    });
    let seconds = clock.seconds();
    orbit.follow(place, heading, &look, mode.shot(), seconds);

    let field = if from_his_eyes { DRIVER_FIELD } else { FIELD };
    let mut aspect = 1.0;
    if let Projection::Perspective(lens) = &*projection {
        aspect = lens.aspect_ratio;
        if lens.fov != field {
            *projection =
                Projection::Perspective(PerspectiveProjection { fov: field, ..lens.clone() });
        }
    }

    if from_his_eyes {
        // His chest leans with the bike, or a corner would take the handlebar from him.
        let pose =
            moving.map_or_else(Pose::default, |it| it.shown(clock.steps.overstep_fraction()));
        let leans = Quat::from_rotation_z(pose.lean * HEAD_LEAN);
        let neck = Quat::from_rotation_y(heading) * leans * Vec3::Y * NECK;
        let turned = Quat::from_rotation_y(heading - orbit.look.x);
        camera.translation = *bike * pose.look() * CHEST + neck + turned * Vec3::NEG_Z * EYES;
        camera.rotation = turned * leans * Quat::from_rotation_x(orbit.look.y - EYES_DOWN);
    } else {
        let target = place + orbit.shot.target();
        let own = walker.map(|walker| walker.0).into_iter().chain([bike_entity]);
        let filter = SpatialQueryFilter::default().with_excluded_entities(own);
        let free = orbit.bike + orbit.shot.target() + orbit.shot.arm(orbit.heading, orbit.look);
        let cleared = clear_camera(&spatial, &solids, &filter, target, free);
        let distance = free.distance(target).max(CLOSEST_CAMERA);
        let room = cleared.distance(target) / distance;
        // The camera comes closer at once, and goes back to its distance little by little.
        orbit.reach = orbit.reach.min(room);
        camera.translation = target.lerp(cleared, (orbit.reach / room).min(1.0));
        camera.look_at(target, Vec3::Y);
    }

    // The bike goes to the middle of what the settings page leaves free.
    let covered = page.map_or(0.0, |page| page.covers());
    let aside = (covered * aspect * (field / 2.0).tan()).atan();
    orbit.aside += (aside - orbit.aside) * (1.0 - (-LOOK_STIFFNESS * seconds).exp());
    if orbit.aside.abs() > 1e-4 {
        camera.rotate_local_y(orbit.aside);
    }
}

/// What the camera may not pass through, with how it moves.
type Solids<'w, 's> = Query<'w, 's, &'static RigidBody, Without<Sensor>>;

/// Brings the camera in front of the wall or ground between it and the point it looks at. Whatever
/// moves, such as another moto-taxi, passes without a jump of the camera.
fn clear_camera(
    spatial: &SpatialQuery,
    solids: &Solids,
    filter: &SpatialQueryFilter,
    target: Vec3,
    camera: Vec3,
) -> Vec3 {
    let offset = camera - target;
    let Ok(direction) = Dir3::new(offset) else { return camera };
    let distance = offset.length();
    let stands = |entity| solids.get(entity).is_ok_and(RigidBody::is_static);
    let feeler = distance + CAMERA_FEELER;
    spatial.cast_ray_predicate(target, direction, feeler, true, filter, &stands).map_or(
        camera,
        |hit| {
            let hit_point = target + *direction * hit.distance;
            let before_it = (camera - hit_point).dot(hit.normal);
            if hit.distance > distance && before_it >= CAMERA_CLEARANCE {
                return camera;
            }
            let (nearest, gap) =
                if hit.distance > distance { (camera, before_it) } else { (hit_point, 0.0) };
            let cleared = nearest + hit.normal * (CAMERA_CLEARANCE - gap);
            // Keep the camera in front of the target, and not straight above or below it, where
            // looking at the target with up `Y` has no direction.
            let offset = cleared - target;
            let flat = Vec2::new(offset.x, offset.z).length();
            if offset.dot(*direction) < CLOSEST_CAMERA || flat < CLOSEST_CAMERA {
                target + *direction * CLOSEST_CAMERA
            } else {
                cleared
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::{
        bounce,
        bumps::Bump,
        daylight::{MORNING, NIGHT},
        lamps::{self, HEADLAMP_POWER},
        street,
        weather::Day,
    };
    use avian3d::prelude::Collider;
    use benskin_sim::{
        map::BumpKind,
        parts::{Broken, Part},
        relief::Hole,
        riding::{ACCELERATION, TOP_SPEED},
        weather::{Sky, Weather},
    };
    use bevy::{
        camera::Exposure,
        input::{
            InputPlugin,
            touch::{TouchInput, TouchPhase},
        },
        mesh::VertexAttributeValues,
        time::TimeUpdateStrategy,
        window::WindowResolution,
    };
    use std::{f32::consts::PI, time::Duration};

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
    fn shift_rides_slowly_and_leaves_the_brake_alone() {
        let throttle = |key| {
            let mut keys = ButtonInput::default();
            keys.press(SLOW_KEY);
            keys.press(key);
            keyboard_controls(&keys).throttle
        };
        assert_eq!(throttle(KeyCode::ArrowUp), SLOW_THROTTLE);
        assert_eq!(throttle(KeyCode::ArrowDown), -1.0);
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

    #[test]
    fn a_player_who_swapped_the_halves_accelerates_on_the_left() {
        let (mut app, window) = input_app();
        app.insert_resource(Halves { swapped: true });
        let at = Vec2::new(120.0, 320.0);
        app.world_mut().write_message(touch(TouchPhase::Started, at, window));
        app.update();
        assert_eq!(*app.world().resource::<Controls>(), Controls { throttle: 1.0, steer: 0.0 });
    }

    /// The street with everything that the player sees, in the morning.
    fn dressed_street() -> App {
        dressed_street_at(MORNING)
    }

    fn dressed_street_at(hour: f32) -> App {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>().init_resource::<Assets<StandardMaterial>>();
        app.add_plugins((MinimalPlugins, TransformPlugin, InputPlugin))
            .add_plugins((crate::SimulationPlugin, ViewPlugin))
            .insert_resource(Day::under(Sky::always(Weather::Dry)).at_hour(hour))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)));
        app.finish();
        app.cleanup();
        go_to(&mut app, 0.0, 0.0);
        app
    }

    /// Places all over the map: streets, crossings, a yard and the road out.
    const PLACES: [(f32, f32); 18] = [
        (0.0, 0.0),
        (0.0, 90.0),
        (0.0, -30.0),
        (3.0, -68.0),
        (0.0, -150.0),
        (0.0, -161.0),
        (0.0, -320.0),
        (0.0, -850.0),
        (24.0, -150.0),
        (60.0, 90.0),
        (120.0, -70.0),
        (-120.0, 90.0),
        (-180.0, -150.0),
        (60.0, 20.0),
        // Between the winding lanes, and in the grid.
        (-306.0, -10.0),
        (-374.0, 100.0),
        (320.0, -30.0),
        (360.0, 30.0),
    ];

    /// Puts the bike there, and waits until the ground around it shows itself.
    fn go_to(app: &mut App, x: f32, z: f32) {
        app.update();
        for _ in 0..3 {
            let height = app.world().resource::<Shape>().0.height(x, z) + 0.6;
            let world = app.world_mut();
            let bike = world.query_filtered::<Entity, With<Bike>>().single(world).unwrap();
            // The smoothing may take it back to where the physics left it.
            let mut bike = world.entity_mut(bike);
            bike.remove_with_requires::<TransformInterpolation>();
            bike.get_mut::<Transform>().unwrap().translation = Vec3::new(x, height, z);
            app.update();
        }
        let world = app.world_mut();
        let mut waiting = world.query::<&Dressing>();
        for _ in 0..5_000 {
            if waiting.iter(app.world()).count() == 0 {
                app.update();
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
            app.update();
        }
        panic!("the ground around {x}, {z} never shows itself");
    }

    fn triangles(mesh: &Mesh) -> Vec<Triangle3d> {
        mesh.triangles().unwrap().collect()
    }

    #[test]
    fn the_player_sees_the_ground_that_the_bike_rides_on() {
        let mut app = dressed_street();
        let mut compared = 0;
        for (x, z) in PLACES {
            go_to(&mut app, x, z);
            let world = app.world_mut();
            let mut pieces = world.query::<(&Collider, &Mesh3d, &Ground)>();
            let meshes = world.resource::<Assets<Mesh>>();
            for (collider, mesh, ground) in pieces.iter(world) {
                let seen = triangles(meshes.get(&mesh.0).unwrap());
                // The hanging edges are the only triangles that do not face up. Beside the road,
                // the player sees less detail.
                let on_the_road = |at: Vec3| match ground.0.road {
                    Road::Across => at.z.abs() < 4.0,
                    Road::Along => at.x.abs() < 4.0,
                    Road::Main { .. } | Road::Crossing => true,
                };
                let top = seen.iter().filter(|it| it.normal().unwrap().y > 0.5);
                for triangle in top.filter(|it| on_the_road(it.centroid())).step_by(37) {
                    let at = triangle.centroid();
                    let from = at + Vec3::Y;
                    let hit =
                        collider.cast_ray(Vec3::ZERO, Quat::IDENTITY, from, Vec3::NEG_Y, 2.0, true);
                    let height = from.y - hit.unwrap().0;
                    assert!((height - at.y).abs() < 1e-3, "{height} is not {} at {at}", at.y);
                    compared += 1;
                }
            }
        }
        assert!(compared > 10_000, "only {compared} triangles compared");
    }

    #[test]
    fn the_bike_is_yellow_with_red_covers_and_dark_wheels() {
        let mesh = bike_mesh_in(RIPE_PLANTAIN);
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
        let app = dressed_street();
        let earth = &app.world().resource::<Earth>().0;
        let land = app.world().resource::<Assets<Wet>>().get(earth).unwrap().extension.land;
        let red = soil_look::look(benskin_sim::soil::Soil::Laterite);
        let shown = [land.asphalt.to_vec4(), red.mud, red.firm, red.loose].map(|color| {
            Srgba::from(LinearRgba::from_vec3(color.truncate())).to_hex().to_lowercase()
        });
        assert_eq!(shown, ["#4a4a4f", "#6b3219", "#a8532b", "#c98b5e"]);
    }

    #[test]
    fn the_street_stays_inside_the_triangle_budget() {
        const BUDGET: usize = 60_000;
        let mut app = dressed_street();
        let mut worst = 0;
        for (x, z) in PLACES {
            go_to(&mut app, x, z);
            let everything = drawn(&mut app, false);
            assert!(everything.iter().any(|(_, range, _)| range.is_none()), "only the ground");
            let most = cameras_around(x, z).map(|camera| {
                let shown = everything.iter().filter(|look| is_shown(look, camera));
                shown.map(|(.., mesh)| mesh.len()).sum::<usize>()
            });
            worst = worst.max(most.max().unwrap());
        }
        println!("{worst} triangles all around");
        assert!((1..=BUDGET).contains(&worst), "{worst} triangles");
    }

    /// A mesh, where it is, and from how far the camera sees it. Without a range, it always does.
    type Drawn = (Vec3, Option<VisibilityRange>, Vec<Triangle3d>);

    /// Every mesh that is not hidden, or only the ones of the ground.
    fn drawn(app: &mut App, only_ground: bool) -> Vec<Drawn> {
        let world = app.world_mut();
        let mut looks = world.query::<(
            &GlobalTransform,
            &Mesh3d,
            Option<&MeshMaterial3d<Wet>>,
            Option<&VisibilityRange>,
            Option<&Visibility>,
            Has<Bump>,
        )>();
        let meshes = world.resource::<Assets<Mesh>>();
        let earth = &world.resource::<Earth>().0;
        looks
            .iter(world)
            .filter(|(.., visibility, _)| *visibility != Some(&Visibility::Hidden))
            // A hump of asphalt has the material of the ground, and stands on it.
            .filter(|(_, _, material, .., is_bump)| {
                !only_ground || (!is_bump && material.is_some_and(|it| it.0 == *earth))
            })
            .map(|(place, mesh, _, range, ..)| {
                (place.translation(), range.cloned(), triangles(meshes.get(&mesh.0).unwrap()))
            })
            .collect()
    }

    fn drawn_ground(app: &mut App) -> Vec<Drawn> {
        drawn(app, true)
    }

    fn is_shown((place, range, _): &Drawn, camera: Vec3) -> bool {
        range.as_ref().is_none_or(|range| range.is_visible_at_all(camera.distance(*place)))
    }

    /// The first camera, from the middle of the bike.
    const CAMERA_OFFSET: Vec3 = Vec3::new(0.0, 4.0, 8.0);

    #[test]
    fn the_first_camera_is_where_the_street_was_drawn_for() {
        let shot = CameraMode::default().shot();
        assert!((shot.target() + shot.arm(0.0, Vec2::ZERO)).distance(CAMERA_OFFSET) < 1e-4);
    }

    /// Where the camera can be while the bike is around `x`, `z`.
    fn cameras_around(x: f32, z: f32) -> impl Iterator<Item = Vec3> {
        (-14..=14i16).flat_map(move |back| {
            [-10.0, -4.0, 0.0, 4.0, 10.0]
                .map(|aside| Vec3::new(x + aside, CAMERA_OFFSET.y, z + f32::from(back)))
        })
    }

    /// Where the camera is when the bike stands at `x`, `z` and heads along the street.
    fn camera_behind(x: f32, z: f32) -> Vec3 {
        Vec3::new(x, 0.0, z) + CAMERA_OFFSET
    }

    #[test]
    fn the_ground_takes_a_third_of_the_triangle_budget() {
        const LIMIT: usize = 20_000;
        let mut app = dressed_street();
        let mut worst = (0, 0, Vec3::ZERO);
        for (x, z) in PLACES {
            go_to(&mut app, x, z);
            let ground = drawn_ground(&mut app);
            for camera in cameras_around(x, z) {
                let shown = ground.iter().filter(|look| is_shown(look, camera));
                let (most, meshes) =
                    shown.fold((0, 0), |(all, meshes), (.., mesh)| (all + mesh.len(), meshes + 1));
                if most > worst.0 {
                    worst = (most, meshes, camera);
                }
            }
        }
        let (most, meshes, camera) = worst;
        println!("ground alone: {most} triangles all around, in {meshes} meshes, at {camera}");
        assert!((1..=LIMIT).contains(&most), "{most} triangles at {camera}");
    }

    #[test]
    fn the_bike_rides_on_more_detail_than_the_player_sees() {
        let mut app = dressed_street();
        let world = app.world_mut();
        let mut pieces = world.query::<(&Collider, &Ground)>();
        for (collider, ground) in pieces.iter(world) {
            let triangles = collider.shape().as_trimesh().unwrap().indices().len();
            match ground.0.road {
                Road::Main { left: false, right: false } => {
                    assert_eq!(triangles, 8_960, "cells of 25 cm on the road");
                }
                Road::Main { .. } => assert!(triangles > 8_960, "a street needs more cells"),
                _ => assert_eq!(triangles, 3_200, "cells of 50 cm on the other streets"),
            }
        }
    }

    #[test]
    fn every_camera_sees_the_whole_street_once() {
        let mut app = dressed_street();
        let from_above = |mesh: &[Triangle3d]| -> f32 {
            mesh.iter().map(|it| it.area() * it.normal().unwrap().y.max(0.0)).sum()
        };
        // The neighbourhoods, then the rest of the road.
        let whole = 1020.0 * 400.0 + 60.0 * (100.0 + 660.0);
        for (x, z) in PLACES {
            go_to(&mut app, x, z);
            let ground: Vec<_> = drawn_ground(&mut app)
                .into_iter()
                .map(|look| {
                    let area = from_above(&look.2);
                    (look, area)
                })
                .collect();
            for camera in cameras_around(x, z) {
                let shown = ground.iter().filter(|(look, _)| is_shown(look, camera));
                let area: f32 = shown.map(|(_, area)| area).sum();
                assert!((area - whole).abs() < 20.0, "{area} of {whole} square metres at {camera}");
            }
        }
    }

    /// The hanging edge hides the gap between two meshes, seen from inside or outside.
    #[test]
    fn an_edge_hides_the_gap_around_each_mesh_of_the_ground() {
        let mut app = dressed_street();
        let relief = app.world().resource::<Shape>().0.clone();
        // By the distance up to which the camera sees the mesh.
        let mut off = [NEAR, MIDDLE, OUT_OF_SIGHT].map(|until| (until, 0.0f32));
        for (place, range, mesh) in drawn_ground(&mut app) {
            // The far looks and the yards have no range.
            let Some(range) = range else { continue };
            let (top, edge): (Vec<&Triangle3d>, Vec<&Triangle3d>) =
                mesh.iter().partition(|it| it.normal().unwrap().y > 0.5);
            let corners: Vec<Vec3> = top.iter().flat_map(|it| it.vertices).collect();
            let low = corners.iter().copied().reduce(Vec3::min).unwrap();
            let high = corners.iter().copied().reduce(Vec3::max).unwrap();
            let outwards = |it: &&Triangle3d| {
                it.normal().unwrap().dot(it.centroid() - (low + high) / 2.0) > 0.0
            };
            assert!(edge.iter().all(outwards), "an edge faces inwards");
            let around = 2.0 * (high.x - low.x + high.z - low.z);
            let hanging: f32 = edge.iter().map(|it| it.area()).sum();
            assert!((hanging / (around * SKIRT) - 1.0).abs() < 0.01, "{hanging} m² for {around} m");

            // How far each border is from the real height, halfway between two corners.
            for (along, across, end) in [(2, 0, low), (2, 0, high), (0, 2, low), (0, 2, high)] {
                let on_border = |at: &&Vec3| (at[across] - end[across]).abs() < 1e-3;
                let mut border: Vec<Vec3> = corners.iter().filter(on_border).copied().collect();
                border.sort_by(|one, other| one[along].total_cmp(&other[along]));
                let detail = off.iter_mut().find(|(until, _)| *until == range.end_margin.end);
                let widest = &mut detail.unwrap().1;
                for pair in border.windows(2) {
                    let middle = pair[0].midpoint(pair[1]) + place;
                    *widest = widest.max((middle.y - relief.height(middle.x, middle.z)).abs());
                }
            }
        }
        println!("borders off by up to {off:?}");
        let [near, middle, far] = off.map(|(_, widest)| widest);
        let gap = (near + near).max(near + middle).max(middle + far);
        assert!(gap < SKIRT, "two meshes can be {gap} m apart");
    }

    /// Otherwise the bike would seem to float or to sink.
    #[test]
    fn the_ground_around_the_bike_looks_as_high_as_it_is() {
        const AROUND: f32 = 2.0;
        let mut app = dressed_street();
        let map = app.world().resource::<Town>().0.clone();
        let mut widest: f32 = 0.0;
        for (x, z) in PLACES {
            go_to(&mut app, x, z);
            let ground = drawn_ground(&mut app);
            let world = app.world_mut();
            let mut pieces =
                world.query_filtered::<(&Transform, &Collider), Or<(With<Ground>, With<Yards>)>>();
            let pieces: Vec<_> = pieces.iter(world).collect();
            let height = |at: Vec3| {
                let from = at + Vec3::Y;
                pieces.iter().find_map(|(piece, collider)| {
                    let (at, turned) = (piece.translation, piece.rotation);
                    let hit = collider.cast_ray(at, turned, from, Vec3::NEG_Y, 2.0, true);
                    hit.map(|(distance, _)| from.y - distance)
                })
            };
            let steps = (-3..=3i16).map(|step| f32::from(step) * 3.7);
            for (x, z) in steps.flat_map(|dz| [-9.0, 0.0, 4.0, 15.0].map(|dx| (x + dx, z + dz))) {
                if !map.has_ground(x, z) {
                    continue;
                }
                let camera = camera_behind(x, z);
                let around: Vec<_> = ground
                    .iter()
                    .filter(|look| is_shown(look, camera))
                    .flat_map(|(place, _, mesh)| {
                        mesh.iter().map(|it| it.vertices.map(|at| at + *place))
                    })
                    .filter(|corners| {
                        let low = corners.iter().copied().reduce(Vec3::min).unwrap();
                        let high = corners.iter().copied().reduce(Vec3::max).unwrap();
                        let at = Vec3::new(x, 0.0, z);
                        (low - at).xz().max_element() < AROUND
                            && (at - high).xz().max_element() < AROUND
                    })
                    .collect();
                for spot in 0..25i16 {
                    let aside = Vec2::new(f32::from(spot % 5 - 2), f32::from(spot / 5 - 2)) * 0.49;
                    let at = Vec3::new(x + aside.x * AROUND, 0.0, z + aside.y * AROUND);
                    if !map.has_ground(at.x, at.z) {
                        continue;
                    }
                    let seen =
                        around.iter().find_map(|corners| height_in(corners, at.xz())).unwrap();
                    let real = height(at.with_y(seen)).unwrap();
                    // The middle of the road shows the very triangles that the bike rides on.
                    let allowed = if at.x.abs() < NEAR_ROAD { 0.001 } else { 0.04 };
                    assert!((seen - real).abs() < allowed, "{seen} is not {real} at {at}");
                    widest = widest.max((seen - real).abs());
                }
            }
        }
        println!("around the bike, the drawn ground is off by up to {widest} m");
    }

    /// Height of this triangle at `at`, if it lies above or below it.
    fn height_in(corners: &[Vec3; 3], at: Vec2) -> Option<f32> {
        let [a, b, c] = corners.map(|corner| corner.xz());
        let whole = (b - a).perp_dot(c - a);
        if whole.abs() < 1e-6 {
            return None;
        }
        let shares =
            [(b - at).perp_dot(c - at), (c - at).perp_dot(a - at), (a - at).perp_dot(b - at)]
                .map(|share| share / whole);
        let inside = shares.iter().all(|share| *share > -1e-4);
        inside.then(|| shares.iter().zip(corners).map(|(share, corner)| share * corner.y).sum())
    }

    #[test]
    fn the_road_meets_its_sides_without_a_visible_line() {
        let mut app = dressed_street();
        let world = app.world_mut();
        let mut looks = world.query::<(&GlobalTransform, &Mesh3d, &VisibilityRange)>();
        let meshes = world.resource::<Assets<Mesh>>();
        let mut normals: HashMap<(i32, i32), Vec3> = HashMap::new();
        let mut met = 0;
        for (place, mesh, _) in looks.iter(world).filter(|(.., it)| it.end_margin.end == NEAR) {
            let mesh = meshes.get(&mesh.0).unwrap();
            let read = |id| mesh.attribute(id).unwrap().as_float3().unwrap();
            let places = read(Mesh::ATTRIBUTE_POSITION).iter();
            for (at, normal) in places.zip(read(Mesh::ATTRIBUTE_NORMAL)) {
                let at = (Vec3::from(*at) + place.translation()) * 1_000.0;
                let normal = Vec3::from(*normal);
                let key = (at.x.round() as i32, at.z.round() as i32);
                if let Some(other) = normals.insert(key, normal) {
                    assert!(other.distance(normal) < 0.01, "a line shows at {at} mm");
                    met += 1;
                }
            }
        }
        assert!(met > 1_000, "only {met} corners meet");
    }

    /// How bright the camera sees ground that faces along `normal`: at 1, in its own colour.
    fn brightness(app: &mut App, normal: Vec3) -> f32 {
        let world = app.world_mut();
        let sky = world.resource::<GlobalAmbientLight>().brightness;
        let mut suns = world.query::<(&DirectionalLight, &Transform)>();
        let (sun, at) = suns.single(world).unwrap();
        let sunlight = sun.illuminance * normal.dot(-*at.forward()).max(0.0) / PI;
        let level = (sun.illuminance * -at.forward().y / PI + sky) * Exposure::default().exposure();
        (sunlight + sky) * Exposure::default().exposure() + bounce::share(normal) * level
    }

    /// Which way the nearby ground seems to face at `x`, `z`.
    fn seen_normal(app: &mut App, x: f32, z: f32) -> Vec3 {
        let world = app.world_mut();
        let mut pieces = world.query_filtered::<(&Transform, &Mesh3d), With<Ground>>();
        let meshes = world.resource::<Assets<Mesh>>();
        let at = Vec2::new(x, z);
        let corners = pieces.iter(world).flat_map(|(piece, mesh)| {
            let mesh = meshes.get(&mesh.0).unwrap();
            let read = |id| mesh.attribute(id).unwrap().as_float3().unwrap();
            let places = read(Mesh::ATTRIBUTE_POSITION).iter();
            places.zip(read(Mesh::ATTRIBUTE_NORMAL)).map(|(place, normal)| {
                let place = Vec3::from(*place) + piece.translation;
                (place.xz().distance(at), Vec3::from(*normal))
            })
        });
        corners.min_by(|(near, _), (far, _)| near.total_cmp(far)).unwrap().1
    }

    #[test]
    fn light_and_shade_show_a_pothole() {
        let mut app = dressed_street();
        // The first pothole of the street, as the player comes from +z.
        let hole = street::hole(1.6, -35.0);
        let mut wall = |towards: f32| {
            let normal = seen_normal(&mut app, hole.x, hole.z + towards * hole.half_length / 2.0);
            brightness(&mut app, normal)
        };
        let (near, far) = (wall(1.0), wall(-1.0));
        println!("near wall {near}, far wall {far}");
        assert!(far > 1.5 * near, "{near} looks like {far}");
    }

    #[test]
    fn level_ground_shows_its_colours_as_approved() {
        let mut app = dressed_street();
        let level = brightness(&mut app, Vec3::Y);
        assert!((level - 1.0).abs() < 0.05, "level ground is {level} as bright");
        let world = app.world_mut();
        let mut cameras = world.query::<&Tonemapping>();
        assert_eq!(*cameras.single(world).unwrap(), Tonemapping::None);
    }

    /// Black ground would hide what lies on it.
    #[test]
    fn no_slope_turns_black() {
        let mut app = dressed_street();
        let relief = app.world().resource::<Shape>().0.clone();
        let places = (-2_400..=2_400i16).flat_map(|along| {
            (-24..=24i16).map(move |across| (f32::from(across) * 0.25, f32::from(along) * 0.125))
        });
        let normals: Vec<_> =
            places.map(|(x, z)| shown_normal(&relief, x, z, NEAR_REACH)).collect();
        let darkest = normals.into_iter().map(|normal| brightness(&mut app, normal));
        let darkest = darkest.min_by(f32::total_cmp).unwrap();
        println!("darkest slope {darkest}");
        assert!(darkest > 0.35, "{darkest}");
    }

    /// Every half hour from the morning to the moment when the lamps are up.
    fn hours() -> impl Iterator<Item = f32> {
        (0..=26u8).map(|half| MORNING + f32::from(half) / 2.0)
    }

    /// The walls of a hole that face the player who comes from +z, one who comes from -z, and the
    /// two sides of the street.
    fn walls(app: &mut App, hole: &Hole) -> [Vec3; 4] {
        let (x, z) = (hole.half_width / 2.0, hole.half_length / 2.0);
        [(0.0, -z), (0.0, z), (-x, 0.0), (x, 0.0)]
            .map(|(aside, along)| seen_normal(app, hole.x + aside, hole.z + along))
    }

    #[test]
    fn a_pothole_has_a_light_and_a_dark_side_until_the_sun_sets() {
        let hole = street::hole(1.6, -35.0);
        for hour in hours().filter(|hour| *hour <= 18.0) {
            let mut app = dressed_street_at(hour);
            let seen = walls(&mut app, &hole).map(|normal| brightness(&mut app, normal));
            let light = seen.into_iter().fold(f32::MIN, f32::max);
            let dark = seen.into_iter().fold(f32::MAX, f32::min);
            println!("at {hour}: {seen:?}");
            assert!(light > 1.4 * dark, "at {hour}: {light} looks like {dark}");
        }
    }

    /// The first potholes are the gentlest: a player saw them least of all.
    #[test]
    fn the_light_shows_a_pothole_well_by_day_and_by_night() {
        for hour in [9.0, 13.0, 17.0, NIGHT] {
            let mut app = dressed_street_at(hour);
            for hole in [street::hole(1.6, -35.0), street::hole(-1.6, -78.0)] {
                let seen = walls(&mut app, &hole).map(|normal| brightness(&mut app, normal));
                let light = seen.into_iter().fold(f32::MIN, f32::max);
                let dark = seen.into_iter().fold(f32::MAX, f32::min);
                println!("at {hour}, hole at {}: {}", hole.z, light / dark);
                assert!(light > 1.55 * dark, "at {hour}: {light} looks like {dark}");
            }
        }
    }

    #[test]
    fn a_speed_bump_has_a_light_and_a_dark_side() {
        for hour in [9.0, 13.0, 17.0, NIGHT] {
            let mut app = dressed_street_at(hour);
            let world = app.world_mut();
            let mut bumps = world.query::<(&Bump, &Mesh3d)>();
            let built = |(bump, _): &(&Bump, &Mesh3d)| bump.0 == BumpKind::Built;
            let (_, mesh) = bumps.iter(world).find(built).unwrap();
            let mesh = world.resource::<Assets<Mesh>>().get(&mesh.0).unwrap();
            let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap().as_float3().unwrap();
            let normals: Vec<Vec3> = normals.iter().map(|&normal| Vec3::from(normal)).collect();
            assert!(!normals.is_empty());
            let seen: Vec<_> =
                normals.into_iter().map(|normal| brightness(&mut app, normal)).collect();
            let light = seen.iter().copied().fold(f32::MIN, f32::max);
            let dark = seen.iter().copied().fold(f32::MAX, f32::min);
            println!("at {hour}: {}", light / dark);
            assert!(light > 2.0 * dark, "at {hour}: {light} looks like {dark}");
        }
    }

    #[test]
    fn at_no_hour_does_a_slope_turn_black() {
        let steepest = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z]
            .map(|side| (Vec3::Y + side * STEEPEST_SHOWN).normalize());
        for hour in hours() {
            let darkest = if hour <= 18.0 { 0.35 } else { 0.15 };
            let mut app = dressed_street_at(hour);
            for normal in steepest {
                let seen = brightness(&mut app, normal);
                println!("at {hour}: {seen}");
                assert!(seen > darkest, "{seen} at {hour}");
            }
        }
    }

    /// How bright the headlamp makes ground that lies `ahead` of the bike and faces along
    /// `normal`, by the formula of Bevy for a spot light.
    fn headlamp_on(ahead: f32, normal: Vec3) -> f32 {
        let (beam, place) = lamps::headlamp();
        let away = Vec3::new(0.0, 0.0, -ahead) - place.translation;
        let distance = away.length();
        let towards = away / distance;
        let (inner, outer) = (beam.inner_angle.cos(), beam.outer_angle.cos());
        let cone = ((place.forward().dot(towards) - outer) / (inner - outer)).clamp(0.0, 1.0);
        let fades = (1.0 - (distance / beam.range).powi(4)).clamp(0.0, 1.0);
        let strength = (cone * fades / distance).powi(2) * HEADLAMP_POWER / (4.0 * PI);
        strength * normal.dot(-towards).max(0.0) / PI * Exposure::default().exposure()
    }

    /// Without any street lamp, as between two of them on the lowest tier.
    #[test]
    fn at_night_a_pothole_shows_early_enough_to_brake() {
        const REACTION: f32 = 1.0;
        let speed = 0.3 * TOP_SPEED;
        let stops_in = speed * REACTION + speed * speed / (2.0 * ACCELERATION);
        let hole = street::hole(1.6, -35.0);
        let mut app = dressed_street_at(NIGHT);
        let [facing, away, ..] = walls(&mut app, &hole);
        let whole = lamps::power(Broken::default());
        let broken = lamps::power(Broken::default().with(Part::Headlamp));
        for (facing, away, side, power) in
            [(facing, away, 1.0, whole), (away, facing, -1.0, whole), (facing, away, 1.0, broken)]
        {
            // The headlamp always looks towards -z here, so turn the ground instead.
            let turned = |normal: Vec3| normal * Vec3::new(1.0, 1.0, side);
            for ahead in [stops_in + 1.0, 8.0, 12.0] {
                let mut seen = |normal| {
                    brightness(&mut app, normal) + power * headlamp_on(ahead, turned(normal))
                };
                let (light, dark) = (seen(facing), seen(away));
                println!("{ahead} m ahead: {light} beside {dark}");
                assert!(light > 1.4 * dark, "{ahead} m ahead: {light} looks like {dark}");
            }
        }
    }
}
