//! What lights the road at night: a few street lamps, and the headlamp of the player's bike.
//!
//! The poles are part of the street. Their light, like the headlamp, follows the hour.

use std::f32::consts::PI;

use avian3d::prelude::*;
use benskin_sim::parts::Broken;
use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    bike::Bike,
    bike_view::BikeLook,
    daylight::STREET_LAMP,
    ground::Shape,
    parts::Damage,
    quality::QualityChoice,
    sky::{self, StreetLight},
    street,
    view::painted,
};

/// From one lamp to the next along the street, in metres. They stand on each side in turn.
const SPACING: f32 = 45.0;
/// The first lamp that a new player meets, along the street, in metres.
const FIRST: f32 = -30.0;
/// From the middle of the street to a pole, in metres. Goats turn back at 5 metres.
const ASIDE: f32 = 6.2;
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

/// Puts the street lamps beside the street.
pub struct LampsPlugin;

impl Plugin for LampsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn);
    }
}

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

/// Where each lamp stands: `x` and `z`.
fn places() -> impl Iterator<Item = (f32, f32)> {
    let end = street::HALF_LENGTH - SPACING / 2.0;
    let count = (end / SPACING) as i16;
    (-count..=count)
        .map(|number| (number, FIRST + f32::from(number) * SPACING))
        .filter(move |(_, z)| z.abs() < end)
        .map(|(number, z)| (if number % 2 == 0 { -ASIDE } else { ASIDE }, z))
}

fn spawn(mut commands: Commands, shape: Res<Shape>) {
    let middle = Vec3::Y * POLE.y / 2.0;
    for (x, z) in places() {
        commands.spawn((
            Name::new("Street lamp"),
            StreetLamp,
            RigidBody::Static,
            Collider::compound(vec![(
                middle,
                Quat::IDENTITY,
                Collider::cuboid(POLE.x, POLE.y, POLE.z),
            )]),
            // The arm reaches towards `+x`, and over the road from both sides.
            Transform::from_xyz(x, shape.0.height(x, z), z)
                .with_rotation(Quat::from_rotation_y(if x > 0.0 { PI } else { 0.0 })),
            Visibility::default(),
        ));
    }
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

/// How bright a lamp is at this distance along the street, from 0 to 1, so that at most `at_once`
/// of them light, and none lights up at once.
fn share_at(distance: f32, at_once: u8) -> f32 {
    let reach = f32::from(at_once) * SPACING / 2.0;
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
    for (place, mut bulb, mut visibility) in &mut bulbs {
        let distance = (place.translation().z - camera.translation().z).abs();
        let share = light.lamps * share_at(distance, at_once);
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

    #[test]
    fn no_tier_lights_more_lamps_than_it_can_pay_for() {
        for tier in Quality::ALL {
            let at_once = tier.settings().street_lamps;
            for metre in -300..=300i16 {
                let lit =
                    places().filter(|(_, z)| share_at((z - f32::from(metre)).abs(), at_once) > 0.0);
                assert!(lit.count() <= usize::from(at_once), "{tier:?} at {metre} m");
            }
        }
    }

    #[test]
    fn a_lamp_lights_up_slowly_as_the_player_comes_closer() {
        let shares: Vec<_> = (0..=100u8).map(|metre| share_at(f32::from(metre), 2)).collect();
        assert_eq!((shares[0], shares[100]), (1.0, 0.0));
        assert!(shares.windows(2).all(|pair| (pair[0] - pair[1]).abs() < 0.1), "{shares:?}");
    }

    #[test]
    fn lamps_stand_on_both_sides_and_never_on_the_road() {
        let (left, right): (Vec<_>, Vec<_>) = places().partition(|(x, _)| *x < 0.0);
        assert!(left.len().abs_diff(right.len()) <= 1 && right.len() > 3);
        assert!(places().all(|(x, z)| x.abs() > 5.0 && z.abs() < street::HALF_LENGTH));
    }
}
