//! The camera of a visit: it watches the driver go in, follows him to the counter, and stays there.

use std::f32::consts::FRAC_PI_4;

use bevy::prelude::*;

use super::people::DRIVER;

/// The picture goes dark, or comes back, in this time, in seconds.
const FADES: f32 = 0.45;
/// How long the camera needs from the door to the counter, in seconds.
const TO_THE_COUNTER: f32 = 3.2;

/// Where the camera is, and where it looks, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Shot {
    from: Vec3,
    at: Vec3,
}

/// Outside, seen from the middle of the bar.
const STREET: [Shot; 2] = [
    Shot { from: Vec3::new(4.4, 1.9, 8.2), at: Vec3::new(0.6, 1.1, 4.2) },
    Shot { from: Vec3::new(2.5, 1.75, 5.9), at: Vec3::new(0.35, 1.35, 1.6) },
];
/// Inside, seen from the middle of the room: from the door, and across the counter.
const DOOR: Shot = Shot { from: Vec3::new(1.15, 1.85, 2.6), at: Vec3::new(-0.75, 1.2, -1.0) };
const COUNTER: Shot =
    Shot { from: Vec3::new(1.0, 1.62, -1.62), at: Vec3::new(-0.42, 1.36, DRIVER.z - 0.4) };

fn between(one: Shot, other: Shot, share: f32) -> Shot {
    let share = share.clamp(0.0, 1.0);
    let ease = share * share * (3.0 - 2.0 * share);
    Shot { from: one.from.lerp(other.from, ease), at: one.at.lerp(other.at, ease) }
}

fn seen(shot: Shot, from: &Transform, roll: f32) -> Transform {
    let place = Transform::from_translation(shot.from).looking_at(shot.at, Vec3::Y);
    *from * place * Transform::from_rotation(Quat::from_rotation_z(roll))
}

/// The vertical angle of the picture, in radians. A narrow screen sees as much to the sides.
pub(super) fn field(aspect: f32) -> f32 {
    2.0 * ((FRAC_PI_4 / 2.0).tan() * (1.5 / aspect.max(0.1)).max(1.0)).atan().min(1.0)
}

/// The camera in the street while the driver is this far in front of the middle of the bar.
pub(super) fn outside(bar: &Transform, before: f32) -> Transform {
    seen(between(STREET[0], STREET[1], (6.5 - before) / 5.0), bar, 0.0)
}

/// How dark the picture is while he goes through the door.
pub(super) fn dark_outside(before: f32) -> f32 {
    ((1.5 - before) / 1.2).clamp(0.0, 1.0)
}

/// The camera in the room, some seconds after he came in. The head of a drunk man sways.
pub(super) fn inside(bar: &Transform, since: f32, beers: f32) -> Transform {
    let shot = between(DOOR, COUNTER, (since - 0.3) / TO_THE_COUNTER);
    seen(shot, bar, sway(since, beers))
}

/// How far the picture of someone who drank this much leans now, in radians.
pub(crate) fn sway(seconds: f32, beers: f32) -> f32 {
    let slow = (seconds * 0.9).sin() + 0.5 * (seconds * 1.7 + 1.0).sin();
    0.011 * beers.min(6.0) * slow
}

/// How dark the picture is, some seconds after a cut.
pub(super) fn dark_after(since: f32) -> f32 {
    (1.0 - since / FADES).clamp(0.0, 1.0)
}

/// Whether the camera has reached the counter.
pub(crate) fn has_arrived(since: f32) -> bool {
    since > TO_THE_COUNTER
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_is_dark_at_every_cut() {
        assert_eq!((dark_outside(0.0), dark_after(0.0)), (1.0, 1.0));
        assert_eq!((dark_outside(4.0), dark_after(1.0)), (0.0, 0.0));
    }

    #[test]
    fn only_a_drunk_man_sees_the_room_lean() {
        assert_eq!(sway(3.0, 0.0), 0.0);
        let most = (0..600).map(|at| sway(at as f32 * 0.1, 6.0).abs()).fold(0.0, f32::max);
        assert!((0.05..0.15).contains(&most), "{most}");
    }
}
