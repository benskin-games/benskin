//! What a crash does to the picture: it stands still for a blink, and the camera shakes. The shake
//! grows with the square of the hit, so a small touch hardly moves it.

use bevy::prelude::*;

use crate::{bike::Bike, knock::Knocked};

/// A hit that takes this much speed shakes the camera the most, in metres per second.
const STRONGEST: f32 = 12.0;
/// How fast the shake dies away, per second.
const CALMS: f32 = 1.9;
/// The most the camera turns, in radians.
const TURNS: Vec3 = Vec3::new(0.035, 0.03, 0.045);
/// How fast it shakes, in radians per second. The three never swing together.
const SWINGS: Vec3 = Vec3::new(61.0, 47.0, 53.0);
/// How long the picture stands still after a fall, in real seconds.
const BLINK: f32 = 0.07;
/// How slow the game then is: not 0, which means a pause.
const SLOW: f32 = 0.06;

/// How much the camera shakes, from 0 to 1.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Jolt {
    shakes: f32,
    seconds: f32,
    blink: f32,
}

impl Jolt {
    fn after(lost: f32) -> f32 {
        (lost / STRONGEST).clamp(0.0, 1.0)
    }

    /// How far the camera is turned now.
    pub(super) fn turn(&self) -> Quat {
        let swing = |at: f32| (at * self.seconds).sin();
        let much = TURNS * self.shakes * self.shakes;
        let Vec3 { x, y, z } = SWINGS;
        Quat::from_euler(EulerRot::YXZ, much.y * swing(y), much.x * swing(x), much.z * swing(z))
    }

    pub(super) fn is_over(&self) -> bool {
        self.shakes == 0.0
    }
}

/// Before the camera moves.
pub(super) fn feel(
    (real, mut ride): (Res<Time<Real>>, ResMut<Time<Virtual>>),
    knocked: Query<&Knocked, (With<Bike>, Added<Knocked>)>,
    mut jolt: ResMut<Jolt>,
) {
    if ride.is_paused() {
        return;
    }
    let seconds = real.delta_secs().min(ride.max_delta().as_secs_f32());
    let before = jolt.blink;
    jolt.blink = (jolt.blink - seconds).max(0.0);
    if !jolt.is_over() {
        jolt.shakes = (jolt.shakes - CALMS * seconds).max(0.0);
        jolt.seconds += seconds;
    }
    for knocked in &knocked {
        jolt.shakes = jolt.shakes.max(Jolt::after(knocked.shock.lost()));
        jolt.seconds = 0.0;
        if knocked.shock.falls() {
            jolt.blink = BLINK;
        }
    }
    if (before > 0.0) != (jolt.blink > 0.0) {
        ride.set_relative_speed(if jolt.blink > 0.0 { SLOW } else { 1.0 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn widest(lost: f32) -> f32 {
        let turned = |step: u8| {
            let jolt =
                Jolt { shakes: Jolt::after(lost), seconds: f32::from(step) / 60.0, blink: 0.0 };
            jolt.turn().angle_between(Quat::IDENTITY)
        };
        (0..60).map(turned).fold(0.0, f32::max)
    }

    #[test]
    fn a_hard_hit_shakes_the_camera_much_more_than_a_touch() {
        assert!(widest(2.0) < 0.1 * widest(12.0));
        assert!(widest(100.0) < 0.08);
    }

    #[test]
    fn a_calm_camera_stands_still() {
        assert_eq!(Jolt::default().turn(), Quat::IDENTITY);
    }
}
