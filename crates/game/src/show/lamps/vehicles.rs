//! The lamps of the bikes and the cars, and the headlamp of the player.

use std::f32::consts::PI;

use benskin_sim::parts::{Broken, Part};
use bevy::{camera::primitives::MeshAabb, prelude::*};

use super::{beam, shine};
use crate::{
    bike::{self, Bike, Controls},
    bike_view::{BikeLook, HasParts},
    daylight::STREET_LAMP,
    glow::{Glass, Glow, Hue, Surface},
    headlamp::HeadlampSwitch,
    parts::Damage,
    show::beams::{Throws, Whose},
    sky::StreetLight,
};

/// The glass of the headlamp, seen from the ground under the middle of a bike, in metres. The lamp of
/// the player's bike takes its place from the model instead, as soon as that is there.
pub(crate) const HEADLAMP_GLASS: Vec3 = Vec3::new(0.0, 0.895, -0.538);
/// The parts of the model that are the glass of the headlamp and of the lamp behind.
const HEADLAMP_PART: &str = "headlamp_glass";
const TAIL_PART: &str = "tail_lamp";
/// What the headlamp throws on the road, from its glass.
pub(crate) const HEADLAMP_BEAM: Throws =
    Throws { strength: 1.3, reach: 48.0, spread: 0.55, whose: Whose::Player };
/// The lamp of another rider is as good, but the driver looks at the light of their own.
const RIDER_BEAM: Throws = Throws { strength: 0.8, reach: 26.0, spread: 0.5, whose: Whose::Other };
/// Both lamps of a car, from the middle between them.
pub(crate) const CAR_BEAM: Throws =
    Throws { strength: 0.8, reach: 32.0, spread: 0.75, whose: Whose::Other };
/// The red light behind a vehicle reaches just the road next to it.
pub(crate) const TAIL_BEAM: Throws =
    Throws { strength: 0.35, reach: 3.0, spread: 1.0, whose: Whose::Behind };

/// What stands in the beam gets its light from this far above the glass, in metres. From the glass
/// itself, the light would turn everyone close to the bike white, and leave who is further dark.
const ABOVE_THE_GLASS: f32 = 2.9;
/// How far that light reaches, in metres.
const HEADLAMP_RANGE: f32 = 60.0;
/// Half its whole angle, in degrees. It fades all the way from its middle.
const HEADLAMP_ANGLE: f32 = 50.0;
const HEADLAMP_GLOW: Glow = Glow { radius: 0.9, ..FRONT_GLOW };
/// The red lamp behind the player's bike, seen from the ground under its middle.
const PLAYER_TAIL: Vec3 = Vec3::new(0.0, 0.7, 0.99);
/// How bright that lamp is, and while the driver brakes.
const TAIL_SHINES: (f32, f32) = (0.6, 1.0);
/// The light of the headlamp on what stands in its beam, in lumens.
pub(crate) const HEADLAMP_POWER: f32 = 2_500_000.0;
/// The lamps of the bike of another rider, in front and behind, seen from its middle.
pub(crate) const BIKE_LAMPS: LampPlaces =
    LampPlaces { front: &[from_the_middle(HEADLAMP_GLASS)], back: &[from_the_middle(PLAYER_TAIL)] };
pub(crate) const FRONT_GLOW: Glow = Glow {
    radius: 1.3,
    strength: 0.0,
    is_beam: true,
    hue: Hue::Warm,
    surface: Surface::Glass(Glass { half: Vec2::splat(0.085), bulge: 0.0, has_corners: false }),
};
pub(crate) const TAIL_GLOW: Glow = Glow {
    radius: 0.8,
    strength: 0.0,
    is_beam: true,
    hue: Hue::Red,
    surface: Surface::Glass(Glass { half: Vec2::new(0.05, 0.035), bulge: 0.0, has_corners: true }),
};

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
            let glass = Transform::from_translation(HEADLAMP_GLASS);
            bike.spawn((HeadlampGlass, HEADLAMP_GLOW, HEADLAMP_BEAM, glass, Visibility::default()))
                .with_child((Name::new("Headlamp"), Headlamp, headlamp(), Visibility::Hidden));
            let tail = (Glow { radius: 0.5, ..TAIL_GLOW }, TAIL_BEAM);
            bike.spawn((PlayerTail, tail, facing_back(PLAYER_TAIL), Visibility::default()));
        });
    }
}

/// A lamp, and what holds it.
type Held = (Entity, &'static ChildOf);
type AtTheFront = (With<HeadlampGlass>, Without<PlayerTail>);

/// Once the model is there, its own lamps hold the light: the headlamp turns with the handlebar, and
/// hangs when it is broken. A model without such a part keeps the usual place.
pub(super) fn mount_the_lamps(
    mut commands: Commands,
    meshes: Res<Assets<Mesh>>,
    models: Query<(Entity, &ChildOf), Added<HasParts>>,
    children: Query<&Children>,
    (names, parts, drawn): (Query<&Name>, Query<(&Transform, &ChildOf)>, Query<&Mesh3d>),
    mut glows: Query<&mut Glow>,
    (fronts, tails): (Query<Held, AtTheFront>, Query<Held, With<PlayerTail>>),
) {
    // The outer face of the part, seen from what holds it, on the side where `towards` points.
    let face = |model, wanted: &str, towards: Vec3| {
        let is_it = |&part: &Entity| names.get(part).is_ok_and(|name| name.as_str() == wanted);
        let part = children.iter_descendants(model).find(is_it)?;
        let (&place, holder) = parts.get(part).ok()?;
        // Bevy puts the mesh of a model in a child of the named part.
        let mesh = std::iter::once(part)
            .chain(children.iter_descendants(part))
            .find_map(|it| drawn.get(it).ok())?;
        let bounds = meshes.get(&mesh.0)?.get_aabb()?;
        let half = Vec3::from(bounds.half_extents);
        // What is as wide as it is high is round.
        let has_corners = (half.y / half.z - 1.0).abs() > 0.1;
        // A glass with corners is a box: only a round one bulges.
        let bulge = if has_corners { 0.0 } else { half.x };
        let glass = Surface::Glass(Glass { half: Vec2::new(half.z, half.y), bulge, has_corners });
        Some((holder.parent(), place * (Vec3::from(bounds.center) + half * towards), glass))
    };
    // A lamp shines towards its own `-z`, and the model looks towards `-x`.
    for (model, look) in &models {
        let on_this_bike = |held: &ChildOf| held.parent() == look.parent();
        if let Some((holder, at, glass)) = face(model, HEADLAMP_PART, Vec3::NEG_X) {
            let place = Transform::from_translation(at).looking_to(Vec3::NEG_X, Vec3::Y);
            for (lamp, _) in fronts.iter().filter(|it| on_this_bike(it.1)) {
                commands.entity(lamp).insert((ChildOf(holder), place));
                if let Ok(mut glow) = glows.get_mut(lamp) {
                    glow.surface = glass;
                }
            }
        }
        if let Some((holder, at, glass)) = face(model, TAIL_PART, Vec3::X) {
            let place = Transform::from_translation(at).looking_to(Vec3::X, Vec3::Y);
            for (lamp, _) in tails.iter().filter(|it| on_this_bike(it.1)) {
                commands.entity(lamp).insert((ChildOf(holder), place));
                if let Ok(mut glow) = glows.get_mut(lamp) {
                    glow.surface = glass;
                }
            }
        }
    }
}

/// A place above the ground, seen from the middle of a bike.
const fn from_the_middle(place: Vec3) -> Vec3 {
    Vec3::new(place.x, place.y - bike::SIZE.y / 2.0, place.z)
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
                vehicle.spawn((VehicleLamp, FRONT_GLOW, RIDER_BEAM, place, Visibility::default()));
            }
            for &at in places.back {
                vehicle.spawn((
                    VehicleLamp,
                    TAIL_GLOW,
                    TAIL_BEAM,
                    facing_back(at),
                    Visibility::default(),
                ));
            }
        });
    }
}

pub(super) fn light_the_vehicles(
    vehicles: Query<&HeadlampSwitch>,
    mut lamps: Query<(&mut Glow, &ChildOf), With<VehicleLamp>>,
) {
    for (mut glow, vehicle) in &mut lamps {
        let is_on = vehicles.get(vehicle.parent()).is_ok_and(|switch| switch.0);
        glow.strength = if is_on { 1.0 } else { 0.0 };
    }
}

/// The light on what stands in the beam at full power, seen from the glass. It is still out.
pub(crate) fn headlamp() -> (SpotLight, Transform) {
    let light = SpotLight {
        color: STREET_LAMP.mix(&Color::WHITE, 0.5),
        intensity: 0.0,
        range: HEADLAMP_RANGE,
        inner_angle: 0.0,
        outer_angle: HEADLAMP_ANGLE.to_radians(),
        ..default()
    };
    (light, Transform::from_translation(Vec3::Y * ABOVE_THE_GLASS))
}

/// Share of its light that the headlamp of this bike still gives. Light fades with the square of the
/// distance, so the rule of how far the driver sees sets it.
pub(crate) fn power(broken: Broken) -> f32 {
    (broken.sees_at_night() / Broken::default().sees_at_night()).powi(2)
}

pub(super) fn light_the_headlamp(
    light: Res<StreetLight>,
    controls: Option<Res<Controls>>,
    bike: Option<Single<(&Damage, &HeadlampSwitch), With<Bike>>>,
    mut headlamps: Query<(&mut SpotLight, &mut Visibility), With<Headlamp>>,
    mut glasses: Query<&mut Glow, AtTheFront>,
    mut tails: Query<&mut Glow, With<PlayerTail>>,
) {
    let has_tail = bike.as_ref().is_none_or(|bike| !bike.0.0.has(Part::TailLamp));
    let (power, is_on) = bike.map_or((1.0, false), |bike| (power(bike.0.0), bike.1.0));
    let is_on = f32::from(u8::from(is_on));
    for mut glow in &mut glasses {
        glow.strength = is_on * power;
    }
    let brakes = controls.is_some_and(|controls| controls.throttle < 0.0);
    for mut glow in &mut tails {
        glow.strength = match (has_tail, brakes) {
            (false, _) => 0.0,
            (true, true) => TAIL_SHINES.1,
            (true, false) => is_on * TAIL_SHINES.0,
        };
    }
    for (mut lamp, mut visibility) in &mut headlamps {
        let share = is_on * power * beam(light.lamps);
        shine(&mut visibility, share);
        if share > 0.0 {
            lamp.intensity = HEADLAMP_POWER * share;
        }
    }
}
