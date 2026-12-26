//! Whether the player can see a car, for the moment when it comes or goes.

use avian3d::prelude::*;
use bevy::{ecs::system::SystemParam, prelude::*};

use super::Car;
use crate::{bike::Motorbike, crossing::Crosser};

/// The eye of the player over the bike, and the middle of a car over the road, in metres.
const EYE: f32 = 4.0;
const MIDDLE: f32 = 1.0;
/// From the middle of a car to its ends, in metres, with a little more for the next step of the bike.
const ENDS: f32 = 3.0;

/// What hides a car from the player: anything that stands still.
type Hides = (With<RigidBody>, Without<Car>, Without<Motorbike>, Without<Crosser>, Without<Sensor>);

/// Looks from the player to a car.
#[derive(SystemParam)]
pub(super) struct Hiding<'w, 's> {
    space: SpatialQuery<'w, 's>,
    bodies: Query<'w, 's, &'static RigidBody, Hides>,
}

impl Hiding<'_, '_> {
    /// Whether something hides all of a car that looks `ahead` from a player on this bike. If only
    /// its middle counted, half of a car would show beside a wall.
    pub(super) fn hides(&self, bike: Vec3, car: Vec3, ahead: Vec3) -> bool {
        let eye = bike + Vec3::Y * EYE;
        let stands = |it: Entity| self.bodies.get(it).is_ok_and(RigidBody::is_static);
        let filter = SpatialQueryFilter::default();
        [0.0, ENDS, -ENDS].into_iter().all(|end| {
            let way = car + ahead * end + Vec3::Y * MIDDLE - eye;
            Dir3::new(way).is_ok_and(|to| {
                let hit =
                    self.space.cast_ray_predicate(eye, to, way.length(), true, &filter, &stands);
                hit.is_some()
            })
        })
    }
}
