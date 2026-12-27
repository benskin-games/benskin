//! What lights the road at night: street lamps, the bulbs of those who sell beside the road, and
//! the headlamp of the player's bike. All of them follow the hour.
//!
//! A real lamp spreads its light through its glass and off everything around it. Here each light
//! shines from a point, so close things would show one white spot. So the light starts further
//! away than the glass, and `glow.rs` shows the glass itself.

use avian3d::prelude::*;
use benskin_sim::map::{self, LAMP_SPACING};
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use crate::{
    daylight::STREET_LAMP,
    glow::{Glow, Hue, Surface},
    ground::Shape,
    lamp_post,
    mirror::Eye,
    quality::QualityChoice,
    sky::{self, StreetLight},
    town_look::Look,
    town_view,
};

mod fires;
mod vehicles;

pub(crate) use fires::fire;
use fires::{burn, light_the_fires};
pub use vehicles::Headlamp;
pub(crate) use vehicles::{
    BIKE_LAMPS, CAR_BEAM, FRONT_GLOW, TAIL_BEAM, TAIL_GLOW, VehicleLamp, facing_back,
};
#[cfg(test)]
pub(crate) use vehicles::{HEADLAMP_BEAM, HEADLAMP_GLASS, HEADLAMP_POWER, headlamp, power};
use vehicles::{
    fit_the_lamps, give_the_bike_a_headlamp, light_the_headlamp, light_the_vehicles,
    mount_the_lamps,
};

pub(crate) const POLE: Vec3 = Vec3::new(0.14, 5.4, 0.14);
/// From further, the glass is smaller than a pixel of a phone, in metres. Its glow still shows.
const GLASS_SHOWS: f32 = 90.0;
/// The frosted glass by day.
const FROSTED: Color = Color::srgb_u8(0xe9, 0xe4, 0xd2);
/// How much whiter the light on the ground is than the glass, from 0 to 1. The red earth would
/// turn the light of the glass into a bright orange.
const WHITER: f32 = 0.4;
/// The light of one street lamp, in lumens. The ground under it is as bright as by day.
const LAMP_POWER: f32 = 1_600_000.0;
/// How far a street lamp lights, in metres.
const LAMP_RANGE: f32 = 26.0;
/// How far above its glass the light of a street lamp starts, in metres.
const LAMP_ABOVE: f32 = 1.2;
/// Half the angle of the brightest part and of the whole light, in degrees. The head of the lamp
/// covers the rest: a bright pool on the ground fades slowly, and no wall above the lamp is lit.
const LAMP_BEAM: (f32, f32) = (35.0, 75.0);
const LAMP_GLOW: Glow =
    Glow { radius: 1.7, strength: 0.0, is_beam: false, hue: Hue::Warm, surface: Surface::Itself };
/// How much brighter than its colour the glass of a street lamp shines: it is white at night.
const GLASS_SHINES: f32 = 5.0;
/// A lamp lights up over this distance as the player comes closer, in metres.
const LIGHTS_UP_OVER: f32 = 12.0;
/// How many street lamps light at once when no tier says it.
const LAMPS_AT_ONCE: u8 = 4;
/// The light of one bulb of a shop or a stall, in lumens.
const BULB_POWER: f32 = 70_000.0;
/// How far such a bulb lights, in metres.
const BULB_RANGE: f32 = 11.0;
/// Where the light of a bulb starts, seen from the bulb, in metres: far enough from the wall behind
/// it, and low enough to leave the top of the roof dark. The brightest ground is under the bulb.
const FROM_THE_BULB: Vec3 = Vec3::new(0.0, -0.25, 0.6);
/// The same for a bulb under a parasol: its light starts under the canopy too.
const UNDER_THE_PARASOL: Vec3 = Vec3::new(0.0, -0.1, 0.35);
/// A bulb lights up over this distance as the player comes closer, in metres.
const BULB_LIGHTS_UP_OVER: f32 = 6.0;
/// No bulb lights anything farther away than this, in metres. Its glow still shows.
const BULB_REACH: f32 = 40.0;
/// How many bulbs light at once when no tier says it.
const BULBS_AT_ONCE: u8 = 6;
/// The player looks at what is this far ahead of the camera, in metres: those bulbs light first.
const LOOKS_AHEAD: f32 = 16.0;
const BULB_GLOW: Glow =
    Glow { radius: 1.0, strength: 0.0, is_beam: false, hue: Hue::Warm, surface: Surface::Point };
/// How much of its light the headlamp shows by day, beside its light at night.
const BY_DAY: f32 = 0.45;

/// A street lamp. Its origin is on the ground, at the foot of the pole.
#[derive(Component)]
pub struct StreetLamp;

/// Where the light of a street lamp starts.
#[derive(Component)]
struct LampLight;

/// Where the light of a bulb starts.
#[derive(Component)]
struct BulbLight;

/// The glass of a street lamp or of a bulb.
#[derive(Component)]
struct Glass;

/// Something that has its lights.
#[derive(Component)]
struct HasLights;

/// Shows the street lamps, and lights them and the headlamp at night.
pub(crate) struct LampsViewPlugin;

impl Plugin for LampsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare).add_systems(
            Update,
            (
                (
                    dress,
                    hang_the_bulbs,
                    light_the_fires,
                    (give_the_bike_a_headlamp, mount_the_lamps).chain(),
                    fit_the_lamps,
                ),
                (
                    light_the_glass,
                    light_the_lamps,
                    light_the_bulbs,
                    burn,
                    light_the_headlamp,
                    light_the_vehicles,
                ),
            )
                .chain()
                .after(sky::light_the_street),
        );
    }
}

/// A street lamp of the map.
pub(crate) fn street_lamp(lamp: &map::StreetLamp, shape: &Shape) -> impl Bundle + use<> {
    let pole = Collider::cuboid(POLE.x, POLE.y, POLE.z);
    (
        Name::new("Street lamp"),
        StreetLamp,
        RigidBody::Static,
        Collider::compound(vec![(Vec3::Y * POLE.y / 2.0, Quat::IDENTITY, pole)]),
        place_of(lamp, shape),
        Visibility::default(),
    )
}

/// Without a turn, the arm reaches towards `+x`.
pub(crate) fn place_of(lamp: &map::StreetLamp, shape: &Shape) -> Transform {
    let ((x, z), (right, back)) = (lamp.at, lamp.towards);
    Transform::from_xyz(x, shape.0.height(x, z), z)
        .with_rotation(Quat::from_rotation_y(f32::atan2(-back, right)))
}

/// The meshes and materials that all lamps share.
#[derive(Resource)]
struct Looks {
    head: Handle<Mesh>,
    glass: Handle<StandardMaterial>,
}

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Looks {
        head: meshes.add(lamp_post::glass()),
        glass: materials.add(StandardMaterial {
            base_color: FROSTED,
            perceptual_roughness: 0.35,
            ..default()
        }),
    });
}

fn dress(
    mut commands: Commands,
    looks: Res<Looks>,
    lamps: Query<Entity, (With<StreetLamp>, Without<HasLights>)>,
) {
    for lamp in &lamps {
        let head = lamp_post::GLASS;
        commands.entity(lamp).insert(HasLights).with_children(|lamp| {
            lamp.spawn((
                Mesh3d(looks.head.clone()),
                MeshMaterial3d(looks.glass.clone()),
                VisibilityRange::abrupt(0.0, GLASS_SHOWS),
                NotShadowCaster,
                Transform::from_translation(head),
                Glass,
                LAMP_GLOW,
            ));
            let (inner, outer) = LAMP_BEAM;
            let down = SpotLight {
                color: on_the_ground().into(),
                intensity: 0.0,
                range: LAMP_RANGE,
                inner_angle: inner.to_radians(),
                outer_angle: outer.to_radians(),
                ..default()
            };
            let start = Transform::from_translation(head + Vec3::Y * LAMP_ABOVE);
            lamp.spawn((
                LampLight,
                down,
                start.looking_to(Vec3::NEG_Y, Vec3::X),
                Visibility::Hidden,
            ));
        });
    }
}

/// The colour that the light of a lamp has on what it shines on.
pub(crate) fn on_the_ground() -> LinearRgba {
    STREET_LAMP.mix(&Color::WHITE, WHITER).to_linear()
}

/// Gives each shop, kiosk and stall the light of its bulbs. The bulbs are parts of the models.
fn hang_the_bulbs(mut commands: Commands, looks: Query<(Entity, &Look), Without<HasLights>>) {
    for (entity, &look) in &looks {
        // A street lamp has its own light.
        if look.bulbs().is_empty() {
            continue;
        }
        let model = town_view::place_of(look);
        let from_the_bulb = if look.is_goods() { UNDER_THE_PARASOL } else { FROM_THE_BULB };
        commands.entity(entity).insert(HasLights).with_children(|thing| {
            for &bulb in look.bulbs() {
                let glass = Transform::from_translation(model * bulb);
                thing.spawn((Glass, BULB_GLOW, glass, Visibility::default()));
                let start = model * (bulb + from_the_bulb);
                thing.spawn((
                    BulbLight,
                    PointLight {
                        color: on_the_ground().into(),
                        intensity: 0.0,
                        range: BULB_RANGE,
                        ..default()
                    },
                    Transform::from_translation(start),
                    Visibility::Hidden,
                ));
            }
        });
    }
}

/// How far away a light goes out, so that at most `at_once` of them light: at the one after them,
/// or sooner, at `most`.
pub(crate) fn reach(distances: impl Iterator<Item = f32>, at_once: u8, most: f32) -> f32 {
    let mut distances: Vec<f32> = distances.collect();
    distances.sort_by(f32::total_cmp);
    let next = distances.get(usize::from(at_once)).copied();
    next.map_or(most, |next| next.min(most))
}

/// Where the street lamps go out, for a street where they follow each other.
fn reach_of_lamps(distances: impl Iterator<Item = f32>, at_once: u8) -> f32 {
    reach(distances, at_once, f32::from(at_once) * LAMP_SPACING / 2.0)
}

/// How bright a light is at this distance, from 0 to 1. None lights up at once.
pub(crate) fn share_at(distance: f32, reach: f32, over: f32) -> f32 {
    ((reach - distance) / over).clamp(0.0, 1.0)
}

fn light_the_glass(
    light: Res<StreetLight>,
    looks: Res<Looks>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut glasses: Query<&mut Glow, With<Glass>>,
) {
    let shines = STREET_LAMP.to_linear() * (GLASS_SHINES * light.lamps);
    // By day the light changes too, but not the lamps. Each new look of the glass takes time.
    if materials.get(&looks.glass).is_some_and(|glass| glass.emissive != shines)
        && let Some(mut glass) = materials.get_mut(&looks.glass)
    {
        glass.emissive = shines;
    }
    for mut glow in &mut glasses {
        glow.strength = light.lamps;
    }
}

fn light_the_lamps(
    light: Res<StreetLight>,
    tier: Option<Res<QualityChoice>>,
    camera: Single<&GlobalTransform, Eye>,
    mut lamps: Query<(&GlobalTransform, &mut SpotLight, &mut Visibility), With<LampLight>>,
) {
    let at_once = tier.map_or(LAMPS_AT_ONCE, |tier| tier.level().settings().street_lamps);
    let here = camera.translation().xz();
    let away = |place: &GlobalTransform| place.translation().xz().distance(here);
    let reach = reach_of_lamps(lamps.iter().map(|(place, ..)| away(place)), at_once);
    for (place, mut lamp, mut visibility) in &mut lamps {
        let share = light.lamps * share_at(away(place), reach, LIGHTS_UP_OVER);
        shine(&mut visibility, share);
        if share > 0.0 {
            lamp.intensity = LAMP_POWER * share;
        }
    }
}

fn light_the_bulbs(
    light: Res<StreetLight>,
    tier: Option<Res<QualityChoice>>,
    camera: Single<&GlobalTransform, Eye>,
    mut bulbs: Query<(&GlobalTransform, &mut PointLight, &mut Visibility), With<BulbLight>>,
) {
    let at_once = tier.map_or(BULBS_AT_ONCE, |tier| tier.level().settings().bulbs);
    let ahead = camera.forward().xz().normalize_or_zero() * LOOKS_AHEAD;
    let looks_at = camera.translation().xz() + ahead;
    let away = |place: &GlobalTransform| place.translation().xz().distance(looks_at);
    // By day no bulb shines, so nobody asks which ones are near.
    let is_day = light.lamps == 0.0;
    let near = bulbs.iter().filter(|_| !is_day).map(|(place, ..)| away(place));
    let reach = reach(near, at_once, BULB_REACH);
    for (place, mut bulb, mut visibility) in &mut bulbs {
        if is_day {
            shine(&mut visibility, 0.0);
            continue;
        }
        let share = light.lamps * share_at(away(place), reach, BULB_LIGHTS_UP_OVER);
        shine(&mut visibility, share);
        if share > 0.0 {
            bulb.intensity = BULB_POWER * share;
        }
    }
}

/// How bright the beam on the ground is, when the lamp is on. The sun outshines most of it.
fn beam(lamps: f32) -> f32 {
    BY_DAY + (1.0 - BY_DAY) * lamps
}

/// A light that is out costs nothing.
fn shine(visibility: &mut Mut<Visibility>, share: f32) {
    let shown = if share > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
    visibility.set_if_neq(shown);
}

#[cfg(test)]
mod tests;
