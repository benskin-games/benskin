//! The cars of a map: they come with it, and those around a rider drive on over a gate.

use avian3d::prelude::*;
use benskin_sim::{
    cars::{DRIVES, Driver},
    crash::Obstacle,
};
use bevy::prelude::*;

use super::{Car, Cars, Lanes};
use crate::{
    bike::Bike,
    parts::Obstructs,
    travel::{Over, ThisMap},
};

pub(super) fn spawn(
    mut commands: Commands,
    cars: Res<Cars>,
    map: ThisMap,
    (there, player): (Query<(), With<Car>>, Option<Single<&Transform, With<Bike>>>),
) {
    let mut lanes = map.part::<Lanes>();
    let known = there.iter().count() as u8;
    if known > 0 {
        // The cars around the player drove on over a gate. No other one may appear close by.
        lanes.player = player.map(|it| it.translation.xz());
    }
    commands.insert_resource(lanes);
    bring(&mut commands, known..cars.count);
}

/// The cars around a rider who comes over a gate stay on their lanes.
pub(super) fn drive_on(over: Res<Over>, mut cars: Query<(Entity, &mut Car)>) {
    for (entity, mut car) in &mut cars {
        car.lane = car.lane.as_ref().map(|lane| lane.moved(over.laid()));
        over.keep(entity);
    }
}

/// The player chose another level: more cars come, or the last ones go.
pub(super) fn count_again(
    mut commands: Commands,
    cars: Res<Cars>,
    there: Query<Entity, With<Car>>,
) {
    let known = there.iter().count();
    if known < cars.count.into() {
        bring(&mut commands, known as u8..cars.count);
    }
    for car in there.iter().skip(cars.count.into()) {
        commands.entity(car).despawn();
    }
}

fn bring(commands: &mut Commands, numbers: std::ops::Range<u8>) {
    for number in numbers {
        let kind = DRIVES[usize::from(number) % DRIVES.len()];
        let (length, width, height) = kind.size();
        // Its foot is above the road, or it would push the ground.
        let solid = Collider::cuboid(width, height - 0.2, length);
        let middle = Vec3::Y * (height + 0.2) / 2.0;
        commands.spawn((
            Name::new("Car"),
            Car { kind, driver: Driver::default(), lane: None },
            Obstructs(Obstacle::Vehicle),
            Transform::default(),
            Visibility::Hidden,
            RigidBody::Kinematic,
            ColliderDisabled,
            Collider::compound(vec![(middle, Quat::IDENTITY, solid)]),
        ));
    }
}
