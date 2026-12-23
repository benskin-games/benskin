//! What lights the road at night: a few street lamps, and the headlamp of the player's bike.
//!
//! The poles are part of the street. Their light, like the headlamp, follows the hour.

use avian3d::prelude::*;
use benskin_sim::{
    map::{self, LAMP_SPACING},
    parts::Broken,
};
use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    bike::Bike,
    bike_view::BikeLook,
    daylight::STREET_LAMP,
    ground::Shape,
    parts::Damage,
    quality::QualityChoice,
    sky::{self, StreetLight},
    view::painted,
};

const POLE: Vec3 = Vec3::new(0.14, 5.4, 0.14);
/// How far the arm holds the lamp over the road, in metres.
const ARM: f32 = 1.8;
const HEAD: Vec3 = Vec3::new(0.7, 0.12, 0.3);
// The approved colour, from `style/palette.toml` in the `benskin-assets` repository.
const SHEET_METAL: Color = Color::srgb_u8(0x9f, 0xa8, 0xab);

/// The light of one street lamp, in lumens. The ground under it is about as bright as by day.
const LAMP_POWER: f32 = 1_000_000.0;
/// How far a street lamp lights, in metres.
const LAMP_RANGE: f32 = 20.0;
/// A lamp lights up over this distance as the player comes closer, in metres.
const LIGHTS_UP_OVER: f32 = 12.0;
/// How many street lamps light at once when no tier says it.
const LAMPS_AT_ONCE: u8 = 4;

/// The light of the headlamp, in lumens.
pub(crate) const HEADLAMP_POWER: f32 = 10_000_000.0;
/// How far the headlamp lights, in metres.
const HEADLAMP_RANGE: f32 = 60.0;
/// Where the headlamp shines from: above the ground, and ahead of the middle of the bike, in
/// metres. It is higher than the glass of the model, or it would only brush the road.
const HEADLAMP: Vec3 = Vec3::new(0.0, 2.2, -0.8);
/// How far the headlamp points down, in degrees.
const HEADLAMP_DOWN: f32 = 3.0;
/// Half the angle of the brightest part and of the whole beam, in degrees.
const HEADLAMP_BEAM: (f32, f32) = (1.0, 24.0);

/// A street lamp. Its origin is on the ground, at the foot of the pole.
#[derive(Component)]
pub struct StreetLamp;

/// The light of a street lamp.
#[derive(Component)]
struct Bulb;

/// The headlamp of the player's bike.
#[derive(Component)]
pub struct Headlamp;

/// Shows the street lamps, and lights them and the headlamp at night.
pub(crate) struct LampsViewPlugin;

impl Plugin for LampsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare).add_systems(
            Update,
            (dress, give_the_bike_a_headlamp, (light_the_lamps, light_the_headlamp))
                .chain()
                .after(sky::light_the_street),
        );
    }
}

/// A street lamp of the map.
pub(crate) fn street_lamp(lamp: &map::StreetLamp, shape: &Shape) -> impl Bundle + use<> {
    let ((x, z), (right, back)) = (lamp.at, lamp.towards);
    let pole = Collider::cuboid(POLE.x, POLE.y, POLE.z);
    (
        Name::new("Street lamp"),
        StreetLamp,
        RigidBody::Static,
        Collider::compound(vec![(Vec3::Y * POLE.y / 2.0, Quat::IDENTITY, pole)]),
        // Without a turn, the arm reaches towards `+x`.
        Transform::from_xyz(x, shape.0.height(x, z), z)
            .with_rotation(Quat::from_rotation_y(f32::atan2(-back, right))),
        Visibility::default(),
    )
}

/// The meshes and materials that all lamps share.
#[derive(Resource)]
struct Looks {
    pole: Handle<Mesh>,
    head: Handle<Mesh>,
    metal: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
}

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut pole = painted(Cuboid::from_size(POLE).into(), SHEET_METAL)
        .translated_by(Vec3::Y * (POLE.y / 2.0));
    let arm = painted(Cuboid::new(ARM, 0.09, 0.09).into(), SHEET_METAL).translated_by(Vec3::new(
        ARM / 2.0,
        POLE.y - 0.05,
        0.0,
    ));
    // Both have the same attributes, so merging them cannot fail.
    let _ = pole.merge(&arm);
    commands.insert_resource(Looks {
        pole: meshes.add(pole),
        head: meshes.add(Cuboid::from_size(HEAD)),
        metal: materials.add(Color::WHITE),
        glass: materials.add(SHEET_METAL),
    });
}

fn dress(
    mut commands: Commands,
    looks: Res<Looks>,
    lamps: Query<Entity, (With<StreetLamp>, Without<Mesh3d>)>,
) {
    for lamp in &lamps {
        let head = Vec3::new(ARM, POLE.y - 0.1, 0.0);
        commands
            .entity(lamp)
            .insert((Mesh3d(looks.pole.clone()), MeshMaterial3d(looks.metal.clone())))
            .with_children(|lamp| {
                lamp.spawn((
                    Mesh3d(looks.head.clone()),
                    MeshMaterial3d(looks.glass.clone()),
                    NotShadowCaster,
                    Transform::from_translation(head),
                ));
                lamp.spawn((
                    Bulb,
                    PointLight {
                        color: STREET_LAMP,
                        intensity: 0.0,
                        range: LAMP_RANGE,
                        ..default()
                    },
                    Transform::from_translation(head - Vec3::Y * 0.2),
                    Visibility::Hidden,
                ));
            });
    }
}

fn give_the_bike_a_headlamp(mut commands: Commands, bikes: Query<Entity, Added<BikeLook>>) {
    for bike in &bikes {
        commands.entity(bike).with_child((
            Name::new("Headlamp"),
            Headlamp,
            headlamp(),
            Visibility::Hidden,
        ));
    }
}

/// The beam at full power, seen from the bike. It is still out.
pub(crate) fn headlamp() -> (SpotLight, Transform) {
    let (inner, outer) = HEADLAMP_BEAM;
    let light = SpotLight {
        color: STREET_LAMP.mix(&Color::WHITE, 0.5),
        intensity: 0.0,
        range: HEADLAMP_RANGE,
        inner_angle: inner.to_radians(),
        outer_angle: outer.to_radians(),
        ..default()
    };
    let down = Quat::from_rotation_x(-HEADLAMP_DOWN.to_radians());
    (light, Transform::from_translation(HEADLAMP).with_rotation(down))
}

/// How far from the camera a lamp goes out, so that at most `at_once` of them light: at the one
/// after them, or sooner.
fn reach(distances: impl Iterator<Item = f32>, at_once: u8) -> f32 {
    let mut distances: Vec<f32> = distances.collect();
    distances.sort_by(f32::total_cmp);
    let along_a_street = f32::from(at_once) * LAMP_SPACING / 2.0;
    let next = distances.get(usize::from(at_once)).copied();
    next.map_or(along_a_street, |next| next.min(along_a_street))
}

/// How bright a lamp is at this distance, from 0 to 1. None lights up at once.
fn share_at(distance: f32, reach: f32) -> f32 {
    ((reach - distance) / LIGHTS_UP_OVER).clamp(0.0, 1.0)
}

fn light_the_lamps(
    light: Res<StreetLight>,
    tier: Option<Res<QualityChoice>>,
    looks: Res<Looks>,
    camera: Single<&GlobalTransform, With<Camera3d>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut bulbs: Query<(&GlobalTransform, &mut PointLight, &mut Visibility), With<Bulb>>,
) {
    if light.is_changed()
        && let Some(mut glass) = materials.get_mut(&looks.glass)
    {
        glass.emissive = STREET_LAMP.to_linear() * light.lamps;
    }
    let at_once = tier.map_or(LAMPS_AT_ONCE, |tier| tier.0.settings().street_lamps);
    let away =
        |place: &GlobalTransform| place.translation().xz().distance(camera.translation().xz());
    let reach = reach(bulbs.iter().map(|(place, ..)| away(place)), at_once);
    for (place, mut bulb, mut visibility) in &mut bulbs {
        let share = light.lamps * share_at(away(place), reach);
        shine(&mut visibility, share);
        if share > 0.0 {
            bulb.intensity = LAMP_POWER * share;
        }
    }
}

/// Share of its light that the headlamp of this bike still gives. Light fades with the square of the
/// distance, so the rule of how far the driver sees sets it.
pub(crate) fn power(broken: Broken) -> f32 {
    (broken.sees_at_night() / Broken::default().sees_at_night()).powi(2)
}

fn light_the_headlamp(
    light: Res<StreetLight>,
    bike: Option<Single<&Damage, With<Bike>>>,
    mut headlamps: Query<(&mut SpotLight, &mut Visibility), With<Headlamp>>,
) {
    let power = bike.map_or(1.0, |damage| power(damage.0));
    for (mut beam, mut visibility) in &mut headlamps {
        let share = light.lamps * power;
        shine(&mut visibility, share);
        if share > 0.0 {
            beam.intensity = HEADLAMP_POWER * share;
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
    use benskin_sim::quality::Quality;

    use super::*;
    use crate::street;

    /// How bright each lamp of the map is for a camera at `x`, `z`.
    fn shares(x: f32, z: f32, at_once: u8) -> Vec<f32> {
        let lamps = street::map().lamps();
        let away = |lamp: &map::StreetLamp| (lamp.at.0 - x).hypot(lamp.at.1 - z);
        let reach = reach(lamps.iter().map(away), at_once);
        lamps.iter().map(|lamp| share_at(away(lamp), reach)).collect()
    }

    #[test]
    fn no_tier_lights_more_lamps_than_it_can_pay_for() {
        for tier in Quality::ALL {
            let at_once = tier.settings().street_lamps;
            for metre in -300..=300i16 {
                let metre = f32::from(metre);
                for (x, z) in [(0.0, metre), (metre, -150.0), (metre, 90.0), (120.0, metre)] {
                    let lit = shares(x, z, at_once).into_iter().filter(|share| *share > 0.0);
                    assert!(lit.count() <= usize::from(at_once), "{tier:?} at {x}, {z}");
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
}
