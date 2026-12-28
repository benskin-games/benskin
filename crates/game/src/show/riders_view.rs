//! How other riders look until [`rider_models`](crate::rider_models) has their models, in the soft shapes
//! of [`figure`](crate::figure): their bike and its load, and the arm, the head and the light that show what
//! they are about to do. The arm and the light also serve far away. Also the people who wave at them.

use std::f32::consts::FRAC_PI_2;

use benskin_sim::traffic::{Manner, Side, Signals};
use bevy::{platform::collections::HashMap, prelude::*};

use crate::{
    bike, client,
    figure::{self, on_a_body, ridden_bike},
    glow::{Glow, Hue, Surface},
    headlamp::HeadlampSwitch,
    lamps::BIKE_LAMPS,
    riders::{OtherRider, TaxiLook, Waving, load_behind},
    soup::Soup,
    view::{CREAM, DRIVER_SIZE},
    walking::{Going, StandIn},
};

// The approved colours, from `style/palette.toml` in the `benskin-assets` repository. None is the
// yellow of the player's bike.
pub(crate) const BIKE_COLORS: [Color; 4] = [
    Color::srgb_u8(0x2f, 0x62, 0xa8),
    Color::srgb_u8(0x9f, 0xa8, 0xab),
    Color::srgb_u8(0x3f, 0x7d, 0x3a),
    Color::srgb_u8(0xea, 0xdf, 0xc8),
];
const CLOTH: Color = Color::srgb_u8(0x2f, 0x62, 0xa8);
const GREEN: Color = Color::srgb_u8(0x3f, 0x7d, 0x3a);
pub(crate) const LIGHT: Color = Color::srgb_u8(0xff, 0xc8, 0x70);

/// How high the shoulders of a rider are, above the middle of the bike, in metres.
const SHOULDERS: f32 = 0.84;
/// How far the three clients sit behind the middle of the bike, in metres.
const CLIENTS: [f32; 3] = [0.62, 0.86, 1.1];
/// Height of a mattress, in metres.
const MATTRESS: f32 = 0.62;
/// Length of an arm, in metres.
const ARM: f32 = 0.9;
/// Radius and thickness of the light in front, in metres.
const LIGHT_SIZE: Vec2 = Vec2::new(0.24, 0.1);
/// How far a rider turns their head to look at the side where they overtake, in radians.
pub(crate) const LOOKS_ASIDE: f32 = 1.2;
/// How fast and how far a waving arm swings: in radians per second, and in radians.
const WAVE: Vec2 = Vec2::new(7.0, 0.5);

/// How many times a rider flashes the headlamp in a second.
const FLASHES: f32 = 4.0;

/// Shows the other riders and their signals.
pub struct RidersViewPlugin;

impl Plugin for RidersViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare)
            .add_systems(Update, (dress, show_signals).chain())
            .add_systems(Update, (dress_the_waving, wave).chain());
    }
}

/// The part of a rider that shows a signal.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Head,
    Arm(Side),
    Light,
}

/// The soft shape of a rider gave way to a still copy of their models, which has a head of its own.
#[derive(Component)]
pub(crate) struct Alike;

/// Around the light in front of a rider who keeps their line, by day too.
pub(crate) const SIGNAL_GLOW: Glow =
    Glow { radius: 1.1, strength: 0.7, is_beam: true, hue: Hue::Warm, surface: Surface::Point };

/// The meshes and materials that all riders share.
#[derive(Resource)]
struct Looks {
    /// Riders on bikes of the same colour with the same load share a mesh, and so a draw call.
    bikes: HashMap<(usize, Manner), Handle<Mesh>>,
    person: Handle<Mesh>,
    head: Handle<Mesh>,
    arm: Handle<Mesh>,
    light: Handle<Mesh>,
    /// White: the colours are in the corners of each mesh.
    painted: Handle<StandardMaterial>,
    glowing: Handle<StandardMaterial>,
}

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Looks {
        bikes: HashMap::default(),
        person: meshes.add(waiting()),
        head: meshes.add(figure::turning_head()),
        arm: meshes.add(figure::arm(ARM)),
        light: meshes.add(round_light()),
        painted: materials.add(Color::WHITE),
        glowing: materials.add(StandardMaterial { base_color: LIGHT, unlit: true, ..default() }),
    });
}

/// A round lamp that shines along `-z`.
pub(crate) fn round_light() -> Mesh {
    let lamp = Cylinder::new(LIGHT_SIZE.x, LIGHT_SIZE.y).mesh().resolution(16).build();
    lamp.rotated_by(Quat::from_rotation_x(FRAC_PI_2))
}

/// Someone who waits, with their middle at half their height.
fn waiting() -> Mesh {
    figure::someone_who_waves(CLOTH).translated_by(Vec3::NEG_Y * client::SIZE.y / 2.0)
}

/// What sits or lies on the bike of a rider, in the space of the model of the bike.
fn load_of(manner: Manner) -> Soup {
    let (wide, behind) = (2.0 * manner.half_width(), load_behind(manner));
    let mut load = Soup::default();
    match manner {
        Manner::ThreeClients => {
            for (behind, cloth) in CLIENTS.into_iter().zip([CLOTH, GREEN, CREAM]) {
                load.join(figure::client(cloth, behind));
            }
        }
        Manner::WithGoat => load.join(figure::goat(behind, wide)),
        Manner::WithMattress => load.join(figure::mattress(behind, wide, MATTRESS)),
        Manner::Ordinary | Manner::Hurried => {}
    }
    load
}

/// A rider on their bike, with what they carry.
fn loaded_bike(color: Color, manner: Manner) -> Mesh {
    let mut bike = ridden_bike(color, CREAM);
    bike.join(load_of(manner));
    on_a_body(&bike)
}

fn dress(
    mut commands: Commands,
    mut looks: ResMut<Looks>,
    mut meshes: ResMut<Assets<Mesh>>,
    riders: Query<(Entity, &TaxiLook), Without<Going>>,
) {
    for (entity, rider) in &riders {
        let color = rider.number as usize % BIKE_COLORS.len();
        // Whoever hurries looks like the others.
        let load = if rider.manner == Manner::Hurried { Manner::Ordinary } else { rider.manner };
        let bike = looks.bikes.entry((color, load));
        let bike =
            bike.or_insert_with(|| meshes.add(loaded_bike(BIKE_COLORS[color], load))).clone();
        let part = |part, mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>| {
            (
                part,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                pose(part, Signals::default()),
                Visibility::Hidden,
            )
        };
        let boxes = (
            StandIn,
            Mesh3d(bike),
            MeshMaterial3d(looks.painted.clone()),
            children![
                part(Part::Head, &looks.head, &looks.painted),
                part(Part::Arm(Side::Left), &looks.arm, &looks.painted),
                part(Part::Arm(Side::Right), &looks.arm, &looks.painted),
                (part(Part::Light, &looks.light, &looks.glowing), SIGNAL_GLOW),
            ],
        );
        commands.entity(entity).insert((Going::default(), BIKE_LAMPS)).with_child(boxes);
    }
}

/// The arm of someone who waves.
#[derive(Component)]
struct WavingArm;

fn dress_the_waving(
    mut commands: Commands,
    looks: Res<Looks>,
    clients: Query<Entity, Added<Waving>>,
) {
    for client in &clients {
        let look =
            |mesh: &Handle<Mesh>| (Mesh3d(mesh.clone()), MeshMaterial3d(looks.painted.clone()));
        let arm = (WavingArm, look(&looks.arm), waving_arm(0.0));
        commands.entity(client).with_child((StandIn, look(&looks.person), children![arm]));
    }
}

/// Where the arm is after some seconds: above the head, swinging from side to side.
fn waving_arm(seconds: f32) -> Transform {
    let swing = Quat::from_rotation_z(FRAC_PI_2 + WAVE.y * (WAVE.x * seconds).sin());
    let shoulder = Vec3::new(0.18, 1.38 - client::SIZE.y / 2.0, 0.0);
    Transform::from_translation(shoulder + swing * Vec3::X * ARM / 2.0).with_rotation(swing)
}

fn wave(time: Res<Time>, mut arms: Query<&mut Transform, With<WavingArm>>) {
    for mut arm in &mut arms {
        *arm = waving_arm(time.elapsed_secs());
    }
}

/// The arm that a rider holds up: the one they do not hold out.
pub(crate) fn arm_up(signals: Signals) -> Option<Side> {
    let free = if signals.arm_out == Some(Side::Right) { Side::Left } else { Side::Right };
    signals.arm_up.then_some(free)
}

fn is_shown(part: Part, signals: Signals) -> bool {
    match part {
        Part::Head => true,
        Part::Arm(side) => signals.arm_out == Some(side) || arm_up(signals) == Some(side),
        Part::Light => signals.light,
    }
}

/// Where a part is on the bike, which points towards -z.
fn pose(part: Part, signals: Signals) -> Transform {
    let to_the = |side| if side == Side::Right { 1.0 } else { -1.0 };
    let shoulders = figure::head_on_the_body().with_y(SHOULDERS);
    match part {
        Part::Head => {
            let turned = signals.head.map_or(0.0, |side| -to_the(side) * LOOKS_ASIDE);
            Transform::from_translation(figure::head_on_the_body())
                .with_rotation(Quat::from_rotation_y(turned))
        }
        Part::Arm(side) if arm_up(signals) == Some(side) => {
            let above = Vec3::new(to_the(side) * DRIVER_SIZE.x / 2.0, ARM / 2.0, 0.0);
            Transform::from_translation(shoulders + above)
                .with_rotation(Quat::from_rotation_z(FRAC_PI_2))
        }
        Part::Arm(side) => {
            let beside = Vec3::X * to_the(side) * (DRIVER_SIZE.x + ARM) / 2.0;
            Transform::from_translation(shoulders + beside)
        }
        Part::Light => Transform::from_xyz(0.0, 0.35, -(bike::SIZE.z + LIGHT_SIZE.y) / 2.0),
    }
}

/// Whether the light that says "I keep my line" shows now. A rider whose headlamp is already on
/// flashes it, as drivers do, or nobody could tell the two apart.
pub(crate) fn flashes(headlamp: bool, seconds: f32) -> bool {
    !headlamp || (seconds * FLASHES).fract() < 0.5
}

fn show_signals(
    time: Res<Time>,
    riders: Query<(Option<&OtherRider>, &HeadlampSwitch), With<TaxiLook>>,
    (parents, alike): (Query<&ChildOf>, Query<(), With<Alike>>),
    mut parts: Query<(Entity, &Part, &ChildOf, &mut Transform, &mut Visibility)>,
) {
    for (entity, &part, shape, mut place, mut visibility) in &mut parts {
        let mut above = parents.iter_ancestors(entity);
        let Some((rider, headlamp)) = above.find_map(|it| riders.get(it).ok()) else {
            continue;
        };
        // A bike that follows the player shows nothing.
        let signals = rider.map(OtherRider::signals).unwrap_or_default();
        let steady = part != Part::Light || flashes(headlamp.0, time.elapsed_secs());
        let has_its_own = part == Part::Head && alike.contains(shape.parent());
        let shown = steady && !has_its_own && is_shown(part, signals);
        // Hidden boxes hide their parts too.
        visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        place.set_if_neq(pose(part, signals));
    }
}

#[cfg(test)]
mod tests;
