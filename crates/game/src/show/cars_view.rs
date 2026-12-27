//! What moves on a car that drives: its wheels, and its lights. `town_view.rs` shows the rest of
//! it, like any other vehicle.

use std::f32::consts::TAU;

use avian3d::prelude::TransformInterpolation;
use benskin_sim::quality::Level;
use bevy::prelude::*;

use crate::{
    cars::{self, Car, Cars},
    glow::{Glow, Surface},
    ground::{Shape, Town},
    headlamp::HeadlampSwitch,
    lamps::{CAR_BEAM, FRONT_GLOW, TAIL_BEAM, TAIL_GLOW, VehicleLamp, facing_back},
    mirror::Eye,
    quality::QualityChoice,
    show::beams::Throws,
    standing,
};

/// How far the lamps show, in metres.
pub(crate) const LAMPS_SHOW: f32 = 200.0;
/// How far a wheel follows a hole or a bump up and down, in metres. Farther, it would leave its car.
const SPRING: f32 = 0.12;
/// Farther from the camera than this, nobody sees a wheel follow the road, in metres.
const SPRINGS_SHOW: f32 = 60.0;
/// Farther than this, nobody sees that a wheel turns, in metres.
const TURNS_SHOW: f32 = 90.0;
/// How wide their glow is, beside the one of a bike. These lamps are lower, and the road cuts a wide
/// glow in a hard line.
const GLOW: f32 = 0.6;
/// The colours of the lit glass in front and behind.
pub(crate) const FRONT: Color = Color::srgb_u8(0xff, 0xf1, 0xc9);
pub(crate) const REAR: Color = Color::srgb_u8(0xd8, 0x1c, 0x12);

/// A wheel that turns. It hangs from the car.
#[derive(Component)]
#[require(Axle)]
pub(crate) struct Wheel;

/// How high the axle of a wheel is while its car stands on level ground, in metres. The first step sets
/// it.
#[derive(Component, Default)]
struct Axle(Option<f32>);

/// The outer face of the glass of each lamp, on the left and on the right. The model says where.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct LampsAt {
    pub(crate) front: [Vec3; 2],
    pub(crate) back: [Vec3; 2],
}

/// The glass of the four lamps while they shine.
#[derive(Component)]
pub(crate) struct LitGlass;

/// Turns the wheels and lights the lamps of the cars that drive.
pub struct CarsViewPlugin;

impl Plugin for CarsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                limit.run_if(resource_exists_and_changed::<QualityChoice>),
                (give_lamps, light_the_lamps, roll).chain(),
            ),
        );
        // The rule moves them 64 times a second. This shows them moving smoothly on a fast screen.
        app.register_required_components::<Car, TransformInterpolation>();
    }
}

/// How many cars drive on this level.
fn most(level: Level) -> u8 {
    match level {
        Level::Least => 3,
        Level::Light => 4,
        Level::Medium => 8,
        Level::Strong => 12,
        Level::Full => 16,
    }
}

fn limit(choice: Res<QualityChoice>, cars: Option<ResMut<Cars>>) {
    // A street without cars stays empty.
    if let Some(mut cars) = cars.filter(|cars| cars.count > 0) {
        let count = most(choice.level());
        cars.set_if_neq(Cars { count, ..*cars });
    }
}

fn narrower(glow: Glow) -> Glow {
    Glow { radius: glow.radius * GLOW, surface: Surface::Itself, ..glow }
}

fn give_lamps(mut commands: Commands, cars: Query<(Entity, &LampsAt), Added<LampsAt>>) {
    for (entity, lamps) in &cars {
        commands.entity(entity).with_children(|car| {
            // The car looks towards `+z`, and a glow shines towards its own `-z`.
            for at in lamps.front {
                let place = facing_back(at);
                car.spawn((VehicleLamp, narrower(FRONT_GLOW), place, Visibility::default()));
            }
            for at in lamps.back {
                let place = Transform::from_translation(at);
                car.spawn((VehicleLamp, narrower(TAIL_GLOW), place, Visibility::default()));
            }
            // One beam for both lamps at each end. Its own glow is too small to see.
            let between = |[left, right]: [Vec3; 2]| left.midpoint(right);
            let unseen = Glow { radius: 0.0, ..FRONT_GLOW };
            let ahead = facing_back(between(lamps.front));
            car.spawn((VehicleLamp, unseen, CAR_BEAM, ahead, Visibility::default()));
            let unseen = Glow { radius: 0.0, ..TAIL_GLOW };
            let wide = Throws { reach: 4.5, spread: 1.6, ..TAIL_BEAM };
            let behind = Transform::from_translation(between(lamps.back));
            car.spawn((VehicleLamp, unseen, wide, behind, Visibility::default()));
        });
    }
}

fn light_the_lamps(
    cars: Query<&HeadlampSwitch>,
    mut lamps: Query<(&ChildOf, &mut Visibility), With<LitGlass>>,
) {
    for (car, mut lamps) in &mut lamps {
        let is_on = cars.get(car.parent()).is_ok_and(|switch| switch.0);
        lamps.set_if_neq(if is_on { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// How far a wheel is above its place on level ground, in metres.
pub(crate) fn sprung(car: &Transform, axle: Vec3, road: impl Fn((f32, f32)) -> f32) -> f32 {
    standing::above_a_wheel(car, axle, road).clamp(-SPRING, SPRING)
}

/// Turns each wheel and keeps it on the road, whatever the car above it does.
fn roll(
    (time, shape, town): (Res<Time>, Res<Shape>, Res<Town>),
    cars: Query<(&Car, &Transform), Without<Wheel>>,
    eye: Option<Single<&GlobalTransform, Eye>>,
    mut wheels: Query<(&ChildOf, &mut Transform, &mut Axle), With<Wheel>>,
) {
    for (car, mut wheel, mut axle) in &mut wheels {
        let Ok((car, place)) = cars.get(car.parent()) else { continue };
        let radius = axle.0.get_or_insert(wheel.translation.y).max(0.1);
        let is_within = |metres: f32| {
            eye.as_ref().is_none_or(|eye| {
                eye.translation().distance_squared(place.translation) < metres * metres
            })
        };
        if car.is_here() && is_within(SPRINGS_SHOW) {
            wheel.translation.y = radius
                + sprung(place, wheel.translation.with_y(radius), |at| {
                    cars::road(&shape, &town, at)
                });
        }
        // A wheel that turns has a new place in the world, and that costs more than the turn.
        if car.speed() == 0.0 || !is_within(TURNS_SHOW) {
            continue;
        }
        let step = Quat::from_rotation_x((car.speed() * time.delta_secs() / radius) % TAU);
        wheel.rotation = (step * wheel.rotation).normalize();
    }
}
