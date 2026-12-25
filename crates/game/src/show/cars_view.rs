//! What moves on a car that drives: its wheels, and its lights. `town_view.rs` shows the rest of
//! it, like any other vehicle.

use std::f32::consts::TAU;

use avian3d::prelude::TransformInterpolation;
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use crate::{
    cars::{self, Car},
    glow::{Glow, Surface},
    ground::{Shape, Town},
    headlamp::HeadlampSwitch,
    lamps::{CAR_BEAM, FRONT_GLOW, TAIL_BEAM, TAIL_GLOW, VehicleLamp, facing_back},
    show::beams::Throws,
    soup::Soup,
    standing,
};

/// A lamp of a car: its size, in metres.
const LAMP: Vec3 = Vec3::new(0.24, 0.12, 0.06);
/// How high the lamps are, in metres.
const LAMPS_AT: f32 = 0.62;
/// How far the lamps show, in metres.
const LAMPS_SHOW: f32 = 200.0;
/// How far a wheel follows a hole or a bump up and down, in metres. Farther, it would leave its car.
const SPRING: f32 = 0.12;
/// How wide their glow is, beside the one of a bike. These lamps are lower, and the road cuts a wide
/// glow in a hard line.
const GLOW: f32 = 0.6;
/// The light of the lamps in front and behind.
const FRONT: Color = Color::srgb_u8(0xff, 0xf1, 0xc9);
const REAR: Color = Color::srgb_u8(0xd8, 0x1c, 0x12);

/// A wheel that turns. It hangs from the car.
#[derive(Component)]
#[require(Axle)]
pub(crate) struct Wheel;

/// How high the axle of a wheel is while its car stands on level ground, in metres. The first step sets
/// it.
#[derive(Component, Default)]
struct Axle(Option<f32>);

/// The four lamps of a car.
#[derive(Component)]
struct Lamps;

/// Turns the wheels and lights the lamps of the cars that drive.
pub struct CarsViewPlugin;

impl Plugin for CarsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (give_lamps, light_the_lamps, roll).chain());
        // The rule moves them 64 times a second. This shows them moving smoothly on a fast screen.
        app.register_required_components::<Car, TransformInterpolation>();
    }
}

fn narrower(glow: Glow) -> Glow {
    Glow { radius: glow.radius * GLOW, surface: Surface::Itself, ..glow }
}

fn give_lamps(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut glowing: Local<Option<Handle<StandardMaterial>>>,
    cars: Query<(Entity, &Car), Added<Car>>,
) {
    for (entity, car) in &cars {
        let glowing = glowing
            .get_or_insert_with(|| materials.add(StandardMaterial { unlit: true, ..default() }));
        let half = car.half();
        let mut lamps = Soup::default();
        let mut glows = Vec::new();
        for (end, color) in [(1.0, FRONT), (-1.0, REAR)] {
            for side in [1.0, -1.0] {
                let at = Vec3::new(side * half.x * 0.62, LAMPS_AT, end * (half.y - 0.13));
                // The car looks towards `+z`, and a glow shines towards its own `-z`.
                glows.push(if end > 0.0 {
                    (VehicleLamp, narrower(FRONT_GLOW), facing_back(at), Visibility::default())
                } else {
                    let place = Transform::from_translation(at);
                    (VehicleLamp, narrower(TAIL_GLOW), place, Visibility::default())
                });
                let lamp = Soup::boxed(at, LAMP, color.to_linear().to_f32_array());
                lamps.add(&lamp, Transform::IDENTITY);
            }
        }
        commands.entity(entity).with_children(|car| {
            for glow in glows {
                car.spawn(glow);
            }
            // One beam for both lamps at each end. Its own glow is too small to see.
            let middle = facing_back(Vec3::new(0.0, LAMPS_AT, half.y - 0.13));
            let unseen = Glow { radius: 0.0, ..FRONT_GLOW };
            car.spawn((VehicleLamp, unseen, CAR_BEAM, middle, Visibility::default()));
            let behind = Transform::from_xyz(0.0, LAMPS_AT, 0.13 - half.y);
            let unseen = Glow { radius: 0.0, ..TAIL_GLOW };
            let wide = Throws { reach: 4.5, spread: 1.6, ..TAIL_BEAM };
            car.spawn((VehicleLamp, unseen, wide, behind, Visibility::default()));
        });
        commands.entity(entity).with_child((
            Lamps,
            Mesh3d(meshes.add(lamps.mesh())),
            MeshMaterial3d(glowing.clone()),
            VisibilityRange::abrupt(0.0, LAMPS_SHOW),
            NotShadowCaster,
            Visibility::Hidden,
        ));
    }
}

fn light_the_lamps(
    cars: Query<&HeadlampSwitch>,
    mut lamps: Query<(&ChildOf, &mut Visibility), With<Lamps>>,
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
    mut wheels: Query<(&ChildOf, &mut Transform, &mut Axle), With<Wheel>>,
) {
    for (car, mut wheel, mut axle) in &mut wheels {
        let Ok((car, place)) = cars.get(car.parent()) else { continue };
        let radius = axle.0.get_or_insert(wheel.translation.y).max(0.1);
        if car.is_here() {
            wheel.translation.y = radius
                + sprung(place, wheel.translation.with_y(radius), |at| {
                    cars::road(&shape, &town, at)
                });
        }
        let step = Quat::from_rotation_x((car.speed() * time.delta_secs() / radius) % TAU);
        wheel.rotation = (step * wheel.rotation).normalize();
    }
}
