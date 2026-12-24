//! The lamps of the bikes and the cars, and the headlamp of the player.

use std::f32::consts::PI;

use benskin_sim::parts::Broken;
use bevy::prelude::*;

use super::{beam, shine};
use crate::{
    bike::Bike,
    bike_view::BikeLook,
    daylight::STREET_LAMP,
    glow::{Glow, Hue},
    headlamp::HeadlampSwitch,
    parts::Damage,
    sky::StreetLight,
};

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
/// The red lamp behind the player's bike, seen from the ground under its middle.
const PLAYER_TAIL: Vec3 = Vec3::new(0.0, 0.72, 0.8);
/// The light of the headlamp, in lumens.
pub(crate) const HEADLAMP_POWER: f32 = 6_000_000.0;
/// The lamps of the bike of another rider, in front and behind, seen from its middle.
pub(crate) const BIKE_LAMPS: LampPlaces =
    LampPlaces { front: &[Vec3::new(0.0, 0.35, -1.0)], back: &[Vec3::new(0.0, 0.05, 1.0)] };
pub(crate) const FRONT_GLOW: Glow =
    Glow { radius: 1.3, strength: 0.0, is_beam: true, hue: Hue::Warm };
pub(crate) const TAIL_GLOW: Glow =
    Glow { radius: 0.8, strength: 0.0, is_beam: true, hue: Hue::Red };

/// Where the lamps of a vehicle are, seen from its origin. It points towards `-z`. They shine while
/// its [`HeadlampSwitch`] is on.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct LampPlaces {
    pub(crate) front: &'static [Vec3],
    pub(crate) back: &'static [Vec3],
}

/// The glow of one lamp of a vehicle. It hangs from the vehicle, and follows its switch.
#[derive(Component)]
pub(crate) struct VehicleLamp;

/// The red lamp behind the player's bike.
#[derive(Component)]
pub(super) struct PlayerTail;

/// The headlamp of the player's bike.
#[derive(Component)]
pub struct Headlamp;

/// The glass of that headlamp.
#[derive(Component)]
pub(super) struct HeadlampGlass;

pub(super) fn give_the_bike_a_headlamp(
    mut commands: Commands,
    bikes: Query<Entity, Added<BikeLook>>,
) {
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
pub(crate) fn facing_back(at: Vec3) -> Transform {
    Transform::from_translation(at).with_rotation(Quat::from_rotation_y(PI))
}

pub(super) fn fit_the_lamps(
    mut commands: Commands,
    vehicles: Query<(Entity, &LampPlaces), Added<LampPlaces>>,
) {
    for (vehicle, places) in &vehicles {
        commands.entity(vehicle).with_children(|vehicle| {
            for &at in places.front {
                let place = Transform::from_translation(at);
                vehicle.spawn((VehicleLamp, FRONT_GLOW, place, Visibility::default()));
            }
            for &at in places.back {
                vehicle.spawn((VehicleLamp, TAIL_GLOW, facing_back(at), Visibility::default()));
            }
        });
    }
}

/// Only the glow: a light on the ground for each vehicle would cost too much.
pub(super) fn light_the_vehicles(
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

/// Share of its light that the headlamp of this bike still gives. Light fades with the square of the
/// distance, so the rule of how far the driver sees sets it.
pub(crate) fn power(broken: Broken) -> f32 {
    (broken.sees_at_night() / Broken::default().sees_at_night()).powi(2)
}

type HeadlampGlasses = (With<HeadlampGlass>, Without<PlayerTail>);

pub(super) fn light_the_headlamp(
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
