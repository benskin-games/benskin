//! What moves on a car that drives: its wheels, and its lights at night. `town_view.rs` shows the
//! rest of it, like any other vehicle.

use std::f32::consts::TAU;

use avian3d::prelude::TransformInterpolation;
use bevy::{camera::visibility::VisibilityRange, light::NotShadowCaster, prelude::*};

use crate::{cars::Car, sky::StreetLight, soup::Soup};

/// A lamp of a car: its size, in metres.
const LAMP: Vec3 = Vec3::new(0.24, 0.12, 0.06);
/// How high the lamps are, in metres.
const LAMPS_AT: f32 = 0.62;
/// How far the lamps show, in metres.
const LAMPS_SHOW: f32 = 200.0;
/// The light of the lamps in front and behind.
const FRONT: Color = Color::srgb_u8(0xff, 0xf1, 0xc9);
const REAR: Color = Color::srgb_u8(0xd8, 0x1c, 0x12);

/// A wheel that turns. It hangs from the car.
#[derive(Component)]
pub(crate) struct Wheel;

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
        for (end, color) in [(1.0, FRONT), (-1.0, REAR)] {
            for side in [1.0, -1.0] {
                let at = Vec3::new(side * half.x * 0.62, LAMPS_AT, end * (half.y - 0.13));
                let lamp = Soup::boxed(at, LAMP, color.to_linear().to_f32_array());
                lamps.add(&lamp, Transform::IDENTITY);
            }
        }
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
    light: Option<Res<StreetLight>>,
    mut lamps: Query<&mut Visibility, With<Lamps>>,
) {
    let is_dark = light.is_some_and(|light| light.lamps > 0.0);
    for mut lamps in &mut lamps {
        lamps.set_if_neq(if is_dark { Visibility::Inherited } else { Visibility::Hidden });
    }
}

fn roll(
    time: Res<Time>,
    cars: Query<&Car>,
    mut wheels: Query<(&ChildOf, &mut Transform), With<Wheel>>,
) {
    for (car, mut wheel) in &mut wheels {
        let Ok(car) = cars.get(car.parent()) else { continue };
        let radius = wheel.translation.y.max(0.1);
        let step = Quat::from_rotation_x((car.speed() * time.delta_secs() / radius) % TAU);
        wheel.rotation = (step * wheel.rotation).normalize();
    }
}
