//! What the camera of the player shows. Whoever comes and goes asks here first: nobody vanishes while the
//! player looks at them, also when they look back.

use bevy::prelude::*;

/// How far to each side of its middle the picture reaches at most: the cosine of 60 degrees, more than any window
/// shows.
const WIDE: f32 = 0.5;

/// Where the camera is and which way it looks, seen from above. What draws the game writes it in each frame.
/// Without a camera, nobody sees anything.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct InView(Option<(Vec2, Vec2)>);

impl InView {
    /// InView from here, this way.
    #[must_use]
    pub fn from(eye: Vec3, ahead: Vec3) -> Self {
        Self(ahead.xz().try_normalize().map(|ahead| (eye.xz(), ahead)))
    }

    /// Whether this place may be in the picture. It does not ask about walls.
    #[must_use]
    pub fn sees(&self, at: Vec2) -> bool {
        self.0.is_some_and(|(eye, ahead)| {
            let to = at - eye;
            to.dot(ahead) > WIDE * to.length()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_camera_sees_ahead_and_not_behind() {
        let view = InView::from(Vec3::new(0.0, 4.0, 0.0), Vec3::new(0.0, -0.2, -1.0));
        assert!(view.sees(Vec2::new(0.0, -20.0)) && view.sees(Vec2::new(15.0, -20.0)));
        assert!(!view.sees(Vec2::new(0.0, 20.0)) && !view.sees(Vec2::new(20.0, -2.0)));
        assert!(!InView::default().sees(Vec2::NEG_Y));
    }
}
