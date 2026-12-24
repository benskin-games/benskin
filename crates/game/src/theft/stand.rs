//! Where other moto-taxi drivers wait for clients, with their bikes.

use avian3d::prelude::*;
use benskin_sim::crash::Obstacle;
use bevy::prelude::*;

use super::KnownPlaces;
use crate::{bike, ground::Shape, parts::Obstructs, walking::looking};

/// From the middle of a stand to the middle of each bike, in metres.
pub(crate) const BIKES: [f32; 2] = [-1.05, 1.05];

/// A stand of moto-taxis. Its origin is on the ground, and its `-z` looks at the road.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BikeStand {
    /// Its number, from 0.
    pub number: usize,
}

pub(super) fn spawn(mut commands: Commands, places: Res<KnownPlaces>, shape: Res<Shape>) {
    for (number, stand) in places.0.stands().iter().enumerate() {
        let (x, z) = stand.area.middle();
        let bikes = BIKES.map(|aside| {
            let middle = Vec3::new(aside, bike::SIZE.y / 2.0, 0.0);
            (middle, Quat::IDENTITY, Collider::cuboid(bike::SIZE.x, bike::SIZE.y, bike::SIZE.z))
        });
        commands.spawn((
            Name::new("Moto-taxi stand"),
            BikeStand { number },
            RigidBody::Static,
            Collider::compound(bikes.to_vec()),
            Obstructs(Obstacle::Bike),
            Transform::from_xyz(x, shape.0.height(x, z), z)
                .with_rotation(looking(Vec2::from(stand.towards))),
            Visibility::default(),
        ));
    }
}
