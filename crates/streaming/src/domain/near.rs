//! How far something is from the viewer, and how large it is on screen.
//!
//! Textures use this to pick a size. Anything else that loads by distance can use it too: the
//! streets of a neighbourhood, sounds, or crowds.

use bevy::math::Vec3;

/// Where the viewer is, where it goes, and how its lens maps metres to pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewpoint {
    /// Where the viewer is, in metres.
    pub position: Vec3,
    /// How fast the viewer moves, in metres per second.
    pub velocity: Vec3,
    /// How many pixels a length of one metre covers at a distance of one metre.
    pub pixels_per_metre_at_one_metre: f32,
}

impl Viewpoint {
    /// A viewer with a perspective lens: `vertical_fov` in radians, on a screen `screen_height`
    /// pixels high.
    #[must_use]
    pub fn perspective(
        position: Vec3,
        velocity: Vec3,
        vertical_fov: f32,
        screen_height: f32,
    ) -> Self {
        let pixels_per_metre_at_one_metre = screen_height / (2.0 * (vertical_fov / 2.0).tan());
        Self { position, velocity, pixels_per_metre_at_one_metre }
    }

    /// The distance in metres to the surface of a ball, at the closest point the viewer reaches
    /// in the next `lookahead` seconds. It is 0.0 inside the ball.
    ///
    /// Looking ahead makes what the viewer rides towards count as near before it is.
    #[must_use]
    pub fn distance(&self, center: Vec3, radius: f32, lookahead: f32) -> f32 {
        let path = self.velocity * lookahead.max(0.0);
        let length_squared = path.length_squared();
        let along = if length_squared > 0.0 {
            ((center - self.position).dot(path) / length_squared).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let closest = self.position + path * along;
        (closest.distance(center) - radius).max(0.0)
    }

    /// The pixels that `length` metres cover on screen at `distance` metres. It is infinite at
    /// a distance of 0.0.
    #[must_use]
    pub fn pixels(&self, length: f32, distance: f32) -> f32 {
        if distance <= 0.0 {
            return f32::INFINITY;
        }
        length / distance * self.pixels_per_metre_at_one_metre
    }
}

/// Two distances that decide when something is near: it becomes near under `enter`, and stays
/// near until it is over `leave`. The gap stops it from loading and unloading at one limit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    /// Under this distance in metres, the thing becomes near.
    pub enter: f32,
    /// Over this distance in metres, the thing stops being near.
    pub leave: f32,
}

impl Band {
    /// Returns whether something at `distance` is near, given whether it `was_near`.
    #[must_use]
    pub fn is_near(&self, was_near: bool, distance: f32) -> bool {
        if was_near { distance <= self.leave } else { distance < self.enter }
    }
}

#[cfg(test)]
mod tests {
    use core::f32::consts::FRAC_PI_2;

    use super::*;

    fn still() -> Viewpoint {
        Viewpoint::perspective(Vec3::ZERO, Vec3::ZERO, FRAC_PI_2, 1000.0)
    }

    fn riding() -> Viewpoint {
        Viewpoint::perspective(Vec3::ZERO, Vec3::new(0.0, 0.0, -14.0), FRAC_PI_2, 1000.0)
    }

    #[test]
    fn one_metre_at_one_metre_covers_half_the_screen_at_90_degrees() {
        assert!((still().pixels(1.0, 1.0) - 500.0).abs() < 0.01);
    }

    #[test]
    fn pixels_halve_when_the_distance_doubles() {
        let view = still();
        assert!((view.pixels(2.0, 10.0) - 2.0 * view.pixels(2.0, 20.0)).abs() < 0.001);
    }

    #[test]
    fn narrow_lens_makes_things_larger() {
        let narrow = Viewpoint::perspective(Vec3::ZERO, Vec3::ZERO, FRAC_PI_2 / 2.0, 1000.0);
        assert!(narrow.pixels(1.0, 10.0) > still().pixels(1.0, 10.0));
    }

    #[test]
    fn pixels_are_endless_at_no_distance() {
        assert_eq!(still().pixels(1.0, 0.0), f32::INFINITY);
    }

    #[test]
    fn distance_stops_at_the_surface() {
        assert!((still().distance(Vec3::new(0.0, 0.0, -10.0), 2.0, 0.0) - 8.0).abs() < 0.001);
    }

    #[test]
    fn distance_is_zero_inside() {
        assert_eq!(still().distance(Vec3::new(0.0, 0.0, -1.0), 2.0, 0.0), 0.0);
    }

    #[test]
    fn thing_ahead_counts_as_nearer() {
        let distance = riding().distance(Vec3::new(0.0, 0.0, -20.0), 0.0, 1.0);
        assert!((distance - 6.0).abs() < 0.001, "{distance}");
    }

    #[test]
    fn thing_passed_on_the_way_counts_at_its_closest() {
        let distance = riding().distance(Vec3::new(3.0, 0.0, -7.0), 0.0, 1.0);
        assert!((distance - 3.0).abs() < 0.001, "{distance}");
    }

    #[test]
    fn thing_behind_does_not_count_as_nearer() {
        let distance = riding().distance(Vec3::new(0.0, 0.0, 20.0), 0.0, 1.0);
        assert!((distance - 20.0).abs() < 0.001, "{distance}");
    }

    const BAND: Band = Band { enter: 50.0, leave: 70.0 };

    #[test]
    fn thing_becomes_near_under_the_enter_distance() {
        assert!(BAND.is_near(false, 49.0));
    }

    #[test]
    fn thing_between_the_limits_does_not_become_near() {
        assert!(!BAND.is_near(false, 60.0));
    }

    #[test]
    fn near_thing_stays_near_between_the_limits() {
        assert!(BAND.is_near(true, 60.0));
    }

    #[test]
    fn near_thing_leaves_over_the_leave_distance() {
        assert!(!BAND.is_near(true, 71.0));
    }

    #[test]
    fn unknown_distance_is_not_near() {
        assert!(!BAND.is_near(true, f32::NAN));
    }
}
