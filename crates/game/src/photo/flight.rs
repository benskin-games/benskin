//! The camera that the player flies, and what stops it.

use avian3d::prelude::{
    Collider, RigidBody, Sensor, ShapeCastConfig, SpatialQuery, SpatialQueryFilter,
};
use bevy::prelude::*;

/// How fast the camera reaches that speed and stops again, per second.
const FLIGHT_STIFFNESS: f32 = 8.0;
/// How far the camera goes from where it was, in metres.
const FARTHEST: f32 = 25.0;
/// Room between the camera and the ground or a wall, in metres.
const ROOM: f32 = 0.3;
/// How far the camera looks up or down, in radians: straight up, it would have no top.
const STEEPEST: f32 = 1.5;
/// The narrowest and the widest vertical angle of the picture, in radians.
const NARROWEST: f32 = 0.15;
const WIDEST: f32 = 1.3;

/// The camera while the player flies it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Flight {
    /// Where the camera was when the ride stopped.
    from: Vec3,
    pub(super) at: Vec3,
    /// In metres per second.
    speed: Vec3,
    /// To the left, in radians.
    yaw: f32,
    /// Up, in radians.
    pitch: f32,
    /// The vertical angle of the picture, in radians.
    pub(super) field: f32,
}

impl Flight {
    pub(super) fn new(camera: &Transform, field: f32) -> Self {
        let (yaw, pitch, _) = camera.rotation.to_euler(EulerRot::YXZ);
        let at = camera.translation;
        Self { from: at, at, speed: Vec3::ZERO, yaw, pitch, field }
    }

    pub(super) fn rotation(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0)
    }

    /// Turns and zooms, and returns the way that the camera wants to go in this frame.
    pub(super) fn steer(&mut self, wish: Wish, seconds: f32) -> Vec3 {
        self.yaw += wish.turn.x;
        self.pitch = (self.pitch + wish.turn.y).clamp(-STEEPEST, STEEPEST);
        self.field = (self.field * (-wish.zoom).exp()).clamp(NARROWEST, WIDEST);
        let ahead = self.rotation();
        // Up is up in the street, wherever the camera looks.
        let level = Vec3::new(wish.fly.x, 0.0, wish.fly.z);
        let speed = (ahead * level + Vec3::Y * wish.fly.y).clamp_length_max(1.0) * wish.speed;
        self.speed += (speed - self.speed) * (1.0 - (-FLIGHT_STIFFNESS * seconds).exp());
        self.speed * seconds
    }

    /// Goes there, but neither far away nor into the ground.
    pub(super) fn go(&mut self, to: Vec3, ground: impl Fn(Vec3) -> f32) {
        let near = self.from + (to - self.from).clamp_length_max(FARTHEST);
        self.at = near.with_y(near.y.max(ground(near) + ROOM));
    }
}

/// What the player's hands ask the camera to do in one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Wish {
    /// To the left and up, in radians.
    pub(super) turn: Vec2,
    /// To the right, up and back, each from -1 to 1.
    pub(super) fly: Vec3,
    /// How fast, in metres per second.
    pub(super) speed: f32,
    /// More than 0 comes closer.
    pub(super) zoom: f32,
}

/// Whatever stands. The camera passes through what moves, such as a rider.
pub(super) type Walls<'w, 's> = Query<'w, 's, &'static RigidBody, Without<Sensor>>;

/// Where the camera arrives when it goes this way: along a wall, never through it.
pub(super) fn past_the_walls(spatial: &SpatialQuery, walls: &Walls, from: Vec3, way: Vec3) -> Vec3 {
    let ball = Collider::sphere(ROOM);
    let filter = SpatialQueryFilter::default();
    let stands = |entity| walls.get(entity).is_ok_and(RigidBody::is_static);
    let (mut at, mut way) = (from, way);
    // Two walls make a corner, and the third time it stays there.
    for _ in 0..3 {
        let Ok((direction, length)) = Dir3::new_and_length(way) else { break };
        let config = ShapeCastConfig {
            // It already touches the wall that it slides along.
            ignore_origin_penetration: true,
            ..ShapeCastConfig::from_max_distance(length)
        };
        let hit = spatial.cast_shape_predicate(
            &ball,
            at,
            Quat::IDENTITY,
            direction,
            &config,
            &filter,
            &stands,
        );
        let Some(hit) = hit else { return at + way };
        at += *direction * (hit.distance - 0.01).max(0.0);
        let left = *direction * (length - hit.distance);
        way = left - hit.normal1 * left.dot(hit.normal1).min(0.0);
    }
    at
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAST: f32 = 5.0;

    fn flight() -> Flight {
        Flight::new(&Transform::from_xyz(0.0, 2.0, 8.0), 0.8)
    }

    #[test]
    fn the_camera_stays_near_the_ride_and_above_the_ground() {
        let mut flight = flight();
        flight.go(Vec3::new(0.0, 2.0, -500.0), |_| 0.0);
        assert!((flight.at.distance(flight.from) - FARTHEST).abs() < 1e-3);
        flight.go(Vec3::new(0.0, -9.0, 8.0), |_| 1.0);
        assert_eq!(flight.at.y, 1.0 + ROOM);
    }

    #[test]
    fn the_camera_never_turns_over_and_zooms_within_its_limits() {
        let mut flight = flight();
        flight.steer(Wish { turn: Vec2::Y * 9.0, zoom: 99.0, ..default() }, 0.1);
        assert_eq!((flight.pitch, flight.field), (STEEPEST, NARROWEST));
        flight.steer(Wish { turn: Vec2::Y * -9.0, zoom: -99.0, ..default() }, 0.1);
        assert_eq!((flight.pitch, flight.field), (-STEEPEST, WIDEST));
    }

    #[test]
    fn it_flies_where_it_looks_and_rises_straight_up() {
        let mut flight = flight();
        // Half a turn: ahead is now `+z`.
        flight.yaw = std::f32::consts::PI;
        let ahead = Wish { fly: Vec3::NEG_Z, speed: FAST, ..default() };
        assert!(flight.steer(ahead, 0.1).z > 0.1);
        flight.speed = Vec3::ZERO;
        flight.pitch = -1.0;
        let way = flight.steer(Wish { fly: Vec3::Y, ..ahead }, 0.1);
        assert!(way.y > 0.1 && way.xz().length() < 1e-5, "{way}");
    }
}
