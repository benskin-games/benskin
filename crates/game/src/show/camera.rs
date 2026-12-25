//! The places the player can watch the ride from.
//!
//! Each mode is a [`Shot`]: how far and how high the camera is from the point it looks at. Looking
//! around turns the camera from there, and [`view`](crate::view) moves it.

use bevy::prelude::*;

/// The highest the camera goes over the bike, in radians above the horizon. Straight above it,
/// the camera would have no up.
const HIGHEST: f32 = 1.4;

/// Where the player watches the ride from.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CameraMode {
    /// Behind the bike and a little above it.
    #[default]
    Behind,
    /// Just behind the driver.
    CloseUp,
    /// Behind the bike, further and higher.
    Far,
    /// Behind the bike and beside it, so that its side shows.
    ThreeQuarter,
    /// High over the bike.
    Above,
    /// From the eyes of the driver.
    Driver,
}

impl CameraMode {
    /// Every mode, in the order the player goes through them.
    pub const ALL: [Self; 6] =
        [Self::Behind, Self::CloseUp, Self::Far, Self::ThreeQuarter, Self::Above, Self::Driver];

    /// The name written to the settings.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Behind => "behind",
            Self::CloseUp => "close-up",
            Self::Far => "far",
            Self::ThreeQuarter => "three-quarter",
            Self::Above => "above",
            Self::Driver => "driver",
        }
    }

    /// Reads a name from the settings.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.name() == name)
    }

    /// The mode after this one, back to the first after the last.
    #[must_use]
    pub fn next(self) -> Self {
        crate::settings::beside(&Self::ALL, self, true)
    }

    /// Where the camera is in this mode. The eyes of the driver turn around nothing, so that mode
    /// borrows the close-up, which the camera comes from when it leaves them.
    pub(crate) fn shot(self) -> Shot {
        let (target, up, back, side) = match self {
            Self::Behind => (2.1, 1.9, 8.0, 0.0),
            Self::CloseUp | Self::Driver => (1.6, 0.9, 4.2, 0.0),
            Self::Far => (2.1, 4.4, 13.0, 0.0),
            Self::ThreeQuarter => (1.2, 2.3, 6.2, 0.7),
            Self::Above => (0.8, 16.0, 4.0, 0.0),
        };
        Shot { target, up, back, side }
    }
}

/// Where the camera is around a bike that heads away from it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Shot {
    /// Height of the point it looks at above the middle of the bike, in metres.
    target: f32,
    /// Metres above that point.
    up: f32,
    /// Metres behind that point.
    back: f32,
    /// How far around the bike it stands, in radians: positive is on the right.
    side: f32,
}

impl Shot {
    /// The same way around the bike, but low and close enough for a room.
    pub(crate) fn under_a_roof(self) -> Self {
        Self {
            target: self.target.min(0.8),
            up: self.up.min(0.7),
            back: self.back.min(4.2),
            side: self.side,
        }
    }

    /// The point the camera looks at, from the middle of the bike.
    pub(crate) fn target(self) -> Vec3 {
        Vec3::Y * self.target
    }

    /// The camera seen from the point it looks at, for a bike that heads to `heading`, turned by
    /// `look`: yaw to the right and pitch up.
    pub(crate) fn arm(self, heading: f32, look: Vec2) -> Vec3 {
        let height = self.up.atan2(self.back);
        let pitch = look.y.max(height - HIGHEST);
        Quat::from_rotation_y(heading - look.x + self.side)
            * Quat::from_rotation_x(pitch)
            * Vec3::new(0.0, self.up, self.back)
    }

    /// Part of the way to `other`: 0 stays here and 1 arrives.
    pub(crate) fn towards(self, other: Self, part: f32) -> Self {
        let mix = |from: f32, to: f32| from + (to - from) * part;
        Self {
            target: mix(self.target, other.target),
            up: mix(self.up, other.up),
            back: mix(self.back, other.back),
            side: mix(self.side, other.side),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::{PITCH_DOWN, PITCH_UP};

    fn at_rest(mode: CameraMode) -> Vec3 {
        mode.shot().arm(0.0, Vec2::ZERO)
    }

    #[test]
    fn every_camera_fits_under_the_floor_above() {
        // The lowest ceiling that a bike rides under, from the middle of the bike.
        const CEILING: f32 = 2.4;
        for mode in CameraMode::ALL {
            let shot = mode.shot().under_a_roof();
            let height = (shot.target() + shot.arm(0.0, Vec2::ZERO)).y;
            assert!(height < CEILING - 0.35, "{mode:?} is at {height} m");
        }
    }

    #[test]
    fn the_names_read_back() {
        for mode in CameraMode::ALL {
            assert_eq!(CameraMode::from_name(mode.name()), Some(mode));
        }
        assert_eq!(CameraMode::from_name("drone"), None);
    }

    #[test]
    fn next_goes_through_every_mode_and_starts_again() {
        let mut mode = CameraMode::default();
        for expected in CameraMode::ALL.into_iter().skip(1).chain([CameraMode::default()]) {
            mode = mode.next();
            assert_eq!(mode, expected);
        }
    }

    #[test]
    fn the_close_up_is_nearer_and_the_far_camera_further_than_the_first_one() {
        let far_away = |mode| at_rest(mode).length();
        assert!(far_away(CameraMode::CloseUp) < 0.6 * far_away(CameraMode::Behind));
        assert!(far_away(CameraMode::Far) > 1.5 * far_away(CameraMode::Behind));
    }

    #[test]
    fn the_three_quarter_camera_stands_behind_and_beside_the_bike() {
        let arm = at_rest(CameraMode::ThreeQuarter);
        assert!(arm.x > 3.0 && arm.z > 3.0, "{arm}");
    }

    #[test]
    fn no_look_brings_a_camera_straight_above_the_bike_or_over_its_other_side() {
        for mode in CameraMode::ALL {
            for pitch in [-PITCH_DOWN, 0.0, PITCH_UP] {
                let shot = Shot { side: 0.0, ..mode.shot() };
                let arm = shot.arm(0.0, Vec2::new(0.0, pitch));
                assert!(arm.z > 0.5, "{mode:?} looks from {arm}");
            }
        }
    }
}
