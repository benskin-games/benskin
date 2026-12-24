//! What lights the road at night: street lamps, the bulbs of those who sell beside the road, and
//! the headlamp of the player's bike. All of them follow the hour.
//!
//! A real lamp spreads its light through its glass and off everything around it. Here each light
//! shines from a point, so close things would show one white spot. So the light starts further
//! away than the glass, and `glow.rs` shows the glass itself.

use std::f32::consts::PI;

use avian3d::prelude::*;
use benskin_sim::{
    map::{self, BuildingKind, LAMP_SPACING},
    parts::Broken,
};
use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    bike::Bike,
    bike_view::BikeLook,
    daylight::STREET_LAMP,
    glow::{Glow, Hue},
    ground::Shape,
    headlamp::HeadlampSwitch,
    mirror::Eye,
    parts::Damage,
    quality::QualityChoice,
    sky::{self, StreetLight},
    town_look::Look,
    town_view,
};

pub(crate) const POLE: Vec3 = Vec3::new(0.14, 5.4, 0.14);
/// The model is a lamp of a large road, 7.2 metres high. Here it is as high as the pole.
const MODEL_SIZE: f32 = POLE.y / 7.21;
/// The foot of the pole in the model, which has its origin under its middle. Its arm reaches
/// towards `+x`.
pub(crate) const MODEL_PLACE: Transform =
    Transform::from_xyz(0.88 * MODEL_SIZE, 0.0, 0.0).with_scale(Vec3::splat(MODEL_SIZE));
/// How far the arm holds the lamp over the road, in metres.
const ARM: f32 = (0.88 + 0.78) * MODEL_SIZE;
/// The glass under the head of the lamp.
const GLASS: Vec3 = Vec3::new(0.38, 0.05, 0.17);
// The approved colour, from `style/palette.toml` in the `benskin-assets` repository.
const SHEET_METAL: Color = Color::srgb_u8(0x9f, 0xa8, 0xab);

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
const LAMP_GLOW: Glow = Glow { radius: 1.7, strength: 0.0, is_beam: false, hue: Hue::Warm };
/// A lamp lights up over this distance as the player comes closer, in metres.
const LIGHTS_UP_OVER: f32 = 12.0;
/// How many street lamps light at once when no tier says it.
const LAMPS_AT_ONCE: u8 = 4;

/// The light of one bulb of a shop or a stall, in lumens.
const BULB_POWER: f32 = 90_000.0;
/// How far such a bulb lights, in metres.
const BULB_RANGE: f32 = 11.0;
/// Where the light of a bulb starts, seen from the bulb, in metres: in front of the wall, and low
/// enough to leave the top of the roof dark.
const FROM_THE_BULB: Vec3 = Vec3::new(0.0, -0.5, 1.3);
/// The same for a bulb under a parasol: its light starts under the canopy too.
const UNDER_THE_PARASOL: Vec3 = Vec3::new(0.0, -0.1, 0.6);
/// A bulb lights up over this distance as the player comes closer, in metres.
const BULB_LIGHTS_UP_OVER: f32 = 6.0;
/// No bulb lights anything farther away than this, in metres. Its glow still shows.
const BULB_REACH: f32 = 40.0;
/// How many bulbs light at once when no tier says it.
const BULBS_AT_ONCE: u8 = 6;
/// The player looks at what is this far ahead of the camera, in metres: those bulbs light first.
const LOOKS_AHEAD: f32 = 16.0;
const BULB_GLOW: Glow = Glow { radius: 1.0, strength: 0.0, is_beam: false, hue: Hue::Warm };

/// The light of the headlamp, in lumens.
pub(crate) const HEADLAMP_POWER: f32 = 6_000_000.0;
/// How far the headlamp lights, in metres.
const HEADLAMP_RANGE: f32 = 60.0;
/// Where the headlamp shines from: above the ground, and ahead of the middle of the bike, in
/// metres. From as low as the glass, it would brush the road and turn everyone ahead white. From
/// higher up, holes would lose their shadows.
const HEADLAMP: Vec3 = Vec3::new(0.0, 3.8, -0.8);
/// Half the angle of the whole beam, in degrees. It points straight ahead and fades all the way
/// from its middle: the road close to the bike gets its weak edge, and looks like the road ahead.
const HEADLAMP_BEAM: f32 = 58.0;
/// The glass of the model, seen from the ground under the middle of the bike, in metres.
const HEADLAMP_GLASS: Vec3 = Vec3::new(0.0, 0.85, -0.57);
const HEADLAMP_GLOW: Glow = Glow { radius: 0.9, strength: 0.0, is_beam: true, hue: Hue::Warm };
/// How much of its light the headlamp shows by day, beside its light at night.
const BY_DAY: f32 = 0.45;

/// The lamps of the bike of another rider, in front and behind, seen from its middle.
pub(crate) const BIKE_LAMPS: LampPlaces = LampPlaces {
    front: &[Vec3::new(0.0, 0.35, -1.0)],
    back: &[Vec3::new(0.0, 0.05, 1.0)],
    glow: 1.0,
};
const FRONT_GLOW: Glow = Glow { radius: 1.3, strength: 0.0, is_beam: true, hue: Hue::Warm };
const TAIL_GLOW: Glow = Glow { radius: 0.8, strength: 0.0, is_beam: true, hue: Hue::Red };
/// The red lamp behind the player's bike, seen from the ground under its middle.
const PLAYER_TAIL: Vec3 = Vec3::new(0.0, 0.72, 0.8);

/// Where the lamps of a vehicle are, seen from its origin. It points towards `-z`. They shine while
/// its [`HeadlampSwitch`] is on.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct LampPlaces {
    pub(crate) front: &'static [Vec3],
    pub(crate) back: &'static [Vec3],
    /// How wide their glow is, beside the one of a bike. The road cuts a wide glow of a low lamp.
    pub(crate) glow: f32,
}

/// One lamp of such a vehicle.
#[derive(Component)]
struct VehicleLamp;

/// The red lamp behind the player's bike.
#[derive(Component)]
struct PlayerTail;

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

/// The headlamp of the player's bike.
#[derive(Component)]
pub struct Headlamp;

/// The glass of that headlamp.
#[derive(Component)]
struct HeadlampGlass;

/// Shows the street lamps, and lights them and the headlamp at night.
pub(crate) struct LampsViewPlugin;

impl Plugin for LampsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare).add_systems(
            Update,
            (
                (dress, hang_the_bulbs, give_the_bike_a_headlamp, fit_the_lamps),
                (
                    light_the_glass,
                    light_the_lamps,
                    light_the_bulbs,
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
        head: meshes.add(Cuboid::from_size(GLASS)),
        glass: materials.add(SHEET_METAL),
    });
}

fn dress(
    mut commands: Commands,
    looks: Res<Looks>,
    lamps: Query<Entity, (With<StreetLamp>, Without<HasLights>)>,
) {
    for lamp in &lamps {
        let head = Vec3::new(ARM, 7.08 * MODEL_SIZE, 0.0);
        commands.entity(lamp).insert(HasLights).with_children(|lamp| {
            lamp.spawn((
                Mesh3d(looks.head.clone()),
                MeshMaterial3d(looks.glass.clone()),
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
        let is_a_stall = matches!(look, Look::Building(BuildingKind::Goods, _));
        let from_the_bulb = if is_a_stall { UNDER_THE_PARASOL } else { FROM_THE_BULB };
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

fn give_the_bike_a_headlamp(mut commands: Commands, bikes: Query<Entity, Added<BikeLook>>) {
    for bike in &bikes {
        commands.entity(bike).with_children(|bike| {
            bike.spawn((Name::new("Headlamp"), Headlamp, headlamp(), Visibility::Hidden));
            let glass = Transform::from_translation(HEADLAMP_GLASS);
            bike.spawn((HeadlampGlass, HEADLAMP_GLOW, glass, Visibility::default()));
            let tail = Glow { radius: 0.5, ..TAIL_GLOW };
            bike.spawn((PlayerTail, tail, facing_back(PLAYER_TAIL), Visibility::default()));
        });
    }
}

/// A lamp here that shines towards `+z`.
fn facing_back(at: Vec3) -> Transform {
    Transform::from_translation(at).with_rotation(Quat::from_rotation_y(PI))
}

fn fit_the_lamps(
    mut commands: Commands,
    vehicles: Query<(Entity, &LampPlaces), Added<LampPlaces>>,
) {
    for (vehicle, places) in &vehicles {
        let sized = |glow: Glow| Glow { radius: glow.radius * places.glow, ..glow };
        commands.entity(vehicle).with_children(|vehicle| {
            for &at in places.front {
                let place = Transform::from_translation(at);
                vehicle.spawn((VehicleLamp, sized(FRONT_GLOW), place, Visibility::default()));
            }
            for &at in places.back {
                vehicle.spawn((
                    VehicleLamp,
                    sized(TAIL_GLOW),
                    facing_back(at),
                    Visibility::default(),
                ));
            }
        });
    }
}

/// Only the glow: a light on the ground for each vehicle would cost too much.
fn light_the_vehicles(
    vehicles: Query<&HeadlampSwitch>,
    mut lamps: Query<(&mut Glow, &ChildOf), With<VehicleLamp>>,
) {
    for (mut glow, vehicle) in &mut lamps {
        let is_on = vehicles.get(vehicle.parent()).is_ok_and(|switch| switch.0);
        glow.strength = if is_on { 1.0 } else { 0.0 };
    }
}

/// The beam at full power, seen from the bike. It is still out.
pub(crate) fn headlamp() -> (SpotLight, Transform) {
    let light = SpotLight {
        color: STREET_LAMP.mix(&Color::WHITE, 0.5),
        intensity: 0.0,
        range: HEADLAMP_RANGE,
        inner_angle: 0.0,
        outer_angle: HEADLAMP_BEAM.to_radians(),
        ..default()
    };
    (light, Transform::from_translation(HEADLAMP))
}

/// How far away a light goes out, so that at most `at_once` of them light: at the one after them,
/// or sooner, at `most`.
fn reach(distances: impl Iterator<Item = f32>, at_once: u8, most: f32) -> f32 {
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
fn share_at(distance: f32, reach: f32, over: f32) -> f32 {
    ((reach - distance) / over).clamp(0.0, 1.0)
}

fn light_the_glass(
    light: Res<StreetLight>,
    looks: Res<Looks>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut glasses: Query<&mut Glow, With<Glass>>,
) {
    if light.is_changed()
        && let Some(mut glass) = materials.get_mut(&looks.glass)
    {
        glass.emissive = STREET_LAMP.to_linear() * light.lamps;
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
    let reach = reach(bulbs.iter().map(|(place, ..)| away(place)), at_once, BULB_REACH);
    for (place, mut bulb, mut visibility) in &mut bulbs {
        let share = light.lamps * share_at(away(place), reach, BULB_LIGHTS_UP_OVER);
        shine(&mut visibility, share);
        if share > 0.0 {
            bulb.intensity = BULB_POWER * share;
        }
    }
}

/// Share of its light that the headlamp of this bike still gives. Light fades with the square of the
/// distance, so the rule of how far the driver sees sets it.
pub(crate) fn power(broken: Broken) -> f32 {
    (broken.sees_at_night() / Broken::default().sees_at_night()).powi(2)
}

/// How bright the beam on the ground is, when the lamp is on. The sun outshines most of it.
fn beam(lamps: f32) -> f32 {
    BY_DAY + (1.0 - BY_DAY) * lamps
}

type HeadlampGlasses = (With<HeadlampGlass>, Without<PlayerTail>);

fn light_the_headlamp(
    light: Res<StreetLight>,
    bike: Option<Single<(&Damage, &HeadlampSwitch), With<Bike>>>,
    mut headlamps: Query<(&mut SpotLight, &mut Visibility), With<Headlamp>>,
    mut glasses: Query<&mut Glow, HeadlampGlasses>,
    mut tails: Query<&mut Glow, With<PlayerTail>>,
) {
    let (power, is_on) = bike.map_or((1.0, false), |bike| (power(bike.0.0), bike.1.0));
    let is_on = f32::from(u8::from(is_on));
    for mut glow in &mut glasses {
        glow.strength = is_on * power;
    }
    for mut glow in &mut tails {
        glow.strength = is_on * 0.6;
    }
    for (mut lamp, mut visibility) in &mut headlamps {
        let share = is_on * power * beam(light.lamps);
        shine(&mut visibility, share);
        if share > 0.0 {
            lamp.intensity = HEADLAMP_POWER * share;
        }
    }
}

/// A light that is out costs nothing.
fn shine(visibility: &mut Mut<Visibility>, share: f32) {
    let shown = if share > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
    visibility.set_if_neq(shown);
}

#[cfg(test)]
mod tests {
    use benskin_sim::quality::Level;

    use super::*;
    use crate::{street, town};

    /// How bright each lamp of the map is for a camera at `x`, `z`.
    fn shares(x: f32, z: f32, at_once: u8) -> Vec<f32> {
        let lamps = street::map().lamps();
        let away = |lamp: &map::StreetLamp| (lamp.at.0 - x).hypot(lamp.at.1 - z);
        let reach = reach_of_lamps(lamps.iter().map(away), at_once);
        lamps.iter().map(|lamp| share_at(away(lamp), reach, LIGHTS_UP_OVER)).collect()
    }

    #[test]
    fn no_level_lights_more_lamps_than_it_can_pay_for() {
        for level in Level::ALL {
            let at_once = level.settings().street_lamps;
            for metre in -300..=300i16 {
                let metre = f32::from(metre);
                for (x, z) in [(0.0, metre), (metre, -150.0), (metre, 90.0), (120.0, metre)] {
                    let lit = shares(x, z, at_once).into_iter().filter(|share| *share > 0.0);
                    assert!(lit.count() <= usize::from(at_once), "{level:?} at {x}, {z}");
                }
            }
        }
    }

    #[test]
    fn a_lamp_lights_up_slowly_as_the_player_comes_closer() {
        for metre in -1_200..=1_200i16 {
            let at = |step: i16| shares(0.5, f32::from(step) / 4.0, 4);
            for (one, next) in at(metre).into_iter().zip(at(metre + 1)) {
                assert!((one - next).abs() < 0.1, "{one} then {next} at {metre}");
            }
        }
    }

    #[test]
    fn the_arm_reaches_over_the_road() {
        for lamp in street::map().lamps() {
            let mut world = World::new();
            let shape = Shape::default();
            let entity = world.spawn(street_lamp(&lamp, &shape)).id();
            let place = world.get::<Transform>(entity).copied().unwrap_or_default();
            let arm = place.right().xz();
            assert!(arm.distance(Vec2::from(lamp.towards)) < 1e-3, "{arm} and {lamp:?}");
        }
    }

    #[test]
    fn no_level_lights_more_bulbs_than_it_can_pay_for() {
        let bulbs: Vec<Vec2> = street::map()
            .buildings()
            .iter()
            .flat_map(|it| {
                let place = town::place_of(&it.area, it.towards, &Shape::default());
                let bulbs = Look::of(it.kind, it.variant).bulbs().iter();
                bulbs.map(move |&bulb| (place * bulb).xz()).collect::<Vec<_>>()
            })
            .collect();
        for level in Level::ALL {
            let at_once = level.settings().bulbs;
            let mut most = 0;
            for metre in (-300..=300i16).map(f32::from) {
                for eye in [Vec2::new(0.0, metre), Vec2::new(metre, 90.0)] {
                    let away = |bulb: &Vec2| bulb.distance(eye);
                    let reach = reach(bulbs.iter().map(away), at_once, BULB_REACH);
                    let share = |bulb| share_at(away(bulb), reach, BULB_LIGHTS_UP_OVER);
                    most = most.max(bulbs.iter().filter(|bulb| share(bulb) > 0.0).count());
                }
            }
            assert!((1..=usize::from(at_once)).contains(&most), "{level:?}: {most}");
        }
    }

    #[test]
    fn every_bulb_hangs_above_the_counter_and_on_its_own_ground() {
        for look in Look::all() {
            let half = look.size() / 2.0;
            for bulb in look.bulbs() {
                assert!((1.6..2.6).contains(&bulb.y), "{look:?}: {bulb}");
                // Roofs and parasols reach a little further.
                assert!(bulb.x.abs() < half.x && bulb.z < half.z + 0.6, "{look:?}: {bulb}");
                assert!(bulb.z > 0.0, "{look:?}: {bulb} is behind the counter");
            }
        }
    }
}
