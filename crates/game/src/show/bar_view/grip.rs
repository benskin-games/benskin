//! How the hand of the driver holds a glass. Everything here is as the bone of his right hand sees
//! it: its `y` points along the fingers.

use bevy::prelude::*;

pub(super) const HAND: &str = "mixamorig:RightHand";
/// The bones that bend around the glass, from the hand to the tips, and how far each one turns, in
/// radians.
pub(super) const FINGERS: [(&str, f32); 3] = [
    ("mixamorig:RightFingers1", 0.75),
    ("mixamorig:RightFingers2", 0.8),
    ("mixamorig:RightFingers3", 0.6),
];
/// The bone of the thumb, and how far it turns towards the palm, in radians.
pub(super) const THUMB: (&str, f32) = ("mixamorig:RightThumb", 0.6);

/// Out of the palm, and from the little finger to the thumb. Both have length 1.
const PALM: Vec3 = Vec3::new(-0.707_106_77, 0.0, 0.707_106_77);
const SIDE: Vec3 = Vec3::new(0.707_106_77, 0.0, 0.707_106_77);
/// The middle of the glass: before the first joint of the fingers, and this far out of the palm, in
/// metres.
const ALONG: f32 = 0.098;
const OUT: f32 = 0.056;

/// The middle of what the hand holds.
pub(super) fn middle() -> Vec3 {
    Vec3::Y * ALONG + PALM * OUT + SIDE * 0.012
}

/// The turn of the hand when the fingers point there and the thumb is on this side of the glass.
pub(super) fn turned(fingers: Vec3, thumb: Vec3) -> Quat {
    let wanted = Mat3::from_cols(thumb, fingers, thumb.cross(fingers));
    let flat = Mat3::from_cols(SIDE, Vec3::Y, SIDE.cross(Vec3::Y));
    Quat::from_mat3(&(wanted * flat.transpose()))
}

/// The axis around which the fingers close.
pub(super) fn closes() -> Vec3 {
    Vec3::Y.cross(PALM)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_palm_faces_the_glass_and_the_fingers_close_over_it() {
        let hand = turned(Vec3::Z, Vec3::Y);
        assert!((hand * Vec3::Y).distance(Vec3::Z) < 1e-5);
        // With his thumb up and his fingers ahead, the palm of a right hand looks to his left.
        assert!((hand * PALM).distance(Vec3::X) < 1e-5);
        let tip = Quat::from_axis_angle(closes(), 1.0) * Vec3::Y;
        assert!(tip.dot(PALM) > 0.5);
    }
}
