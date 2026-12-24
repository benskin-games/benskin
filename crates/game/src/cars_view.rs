//! What moves on a car that drives: its wheels, and its lights in the rain and in the dark. `town_view.rs` shows the
//! rest of it, like any other vehicle.

use std::f32::consts::{PI, TAU};

use avian3d::prelude::TransformInterpolation;
use benskin_sim::map::VehicleKind;
use bevy::prelude::*;

use crate::{
    cars::Car,
    headlamp::{self, HeadlampSwitch},
    lamps::LampPlaces,
    weather::Day,
};

/// A wheel that turns. It hangs from the car.
#[derive(Component)]
pub(crate) struct Wheel;

/// What holds the four lamps of a car. It looks where the car goes, towards its own `-z`, as
/// [`LampPlaces`] wants, while the car itself looks towards `+z`.
#[derive(Component)]
#[require(HeadlampSwitch, Visibility)]
struct Lamps;

/// Turns the wheels and lights the lamps of the cars that drive.
pub struct CarsViewPlugin;

impl Plugin for CarsViewPlugin {
    fn build(&self, app: &mut App) {
        let switch = switch.run_if(resource_exists::<Day>);
        app.add_systems(Update, (give_lamps, switch, roll).chain());
        // The rule moves them 64 times a second. This shows them moving smoothly on a fast screen.
        app.register_required_components::<Car, TransformInterpolation>();
    }
}

/// How wide the glow of these lamps is, beside the one of a bike: less, because they are lower.
const GLOW: f32 = 0.6;
/// The lamps of a taxi and of a car, on their front and on their back, in metres.
const LOW: LampPlaces = LampPlaces {
    front: &[Vec3::new(-0.56, 0.62, -2.2), Vec3::new(0.56, 0.62, -2.2)],
    back: &[Vec3::new(-0.56, 0.62, 2.2), Vec3::new(0.56, 0.62, 2.2)],
    glow: GLOW,
};
/// The same for a minibus.
const HIGH: LampPlaces = LampPlaces {
    front: &[Vec3::new(-0.7, 0.75, -2.35), Vec3::new(0.7, 0.75, -2.35)],
    back: &[Vec3::new(-0.7, 0.75, 2.35), Vec3::new(0.7, 0.75, 2.35)],
    glow: GLOW,
};

fn lamps_of(kind: VehicleKind) -> LampPlaces {
    if kind == VehicleKind::Minibus { HIGH } else { LOW }
}

fn give_lamps(mut commands: Commands, cars: Query<(Entity, &Car), Added<Car>>) {
    for (entity, car) in &cars {
        let turned = Transform::from_rotation(Quat::from_rotation_y(PI));
        commands.entity(entity).with_child((Lamps, lamps_of(car.kind()), turned));
    }
}

fn switch(day: Res<Day>, mut lamps: Query<&mut HeadlampSwitch, With<Lamps>>) {
    let needed = headlamp::is_needed(&day);
    for mut lamps in &mut lamps {
        lamps.set_if_neq(HeadlampSwitch(needed));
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

#[cfg(test)]
mod tests {
    use benskin_sim::{
        cars::DRIVES,
        weather::{Sky, Weather},
    };

    use super::*;

    fn is_lit(weather: Weather, hour: f32) -> bool {
        let mut app = App::new();
        app.insert_resource(Day::under(Sky::always(weather)).at_hour(hour));
        app.add_systems(Update, switch);
        let lamps = app.world_mut().spawn(Lamps).id();
        app.update();
        app.world().get::<HeadlampSwitch>(lamps).unwrap().0
    }

    #[test]
    fn cars_drive_with_light_in_the_rain_and_in_the_dark() {
        assert!(is_lit(Weather::Rain, 12.0));
        assert!(is_lit(Weather::Dry, 21.0));
        assert!(!is_lit(Weather::Dry, 12.0));
    }

    #[test]
    fn the_lamps_are_on_the_ends_of_each_car() {
        for kind in DRIVES {
            let ((length, width, height), lamps) = (kind.size(), lamps_of(kind));
            for (places, end) in [(lamps.front, -length / 2.0), (lamps.back, length / 2.0)] {
                for at in places {
                    assert!((at.z - end).abs() < 0.05, "{kind:?} {at}");
                    assert!(at.x.abs() < width / 2.0 && at.y < height / 2.0, "{kind:?} {at}");
                }
            }
        }
    }
}
