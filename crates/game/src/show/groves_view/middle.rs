//! Around which place the next plants grow. They must be there before the camera needs them, so the
//! place lies ahead of a camera that moves.

use bevy::math::Vec2;

/// How far ahead the plants of a level grow.
#[derive(Debug, Clone, Copy)]
pub(super) struct Lead {
    /// The plants are right for a camera up to this far from their middle, in metres.
    pub(super) margin: f32,
    /// The next plants take this long at most, in seconds: they grow on another thread, and then go
    /// to the graphics chip one mesh in each frame.
    pub(super) grows: f32,
}

impl Lead {
    /// Few plants.
    pub(super) const SHORT: Self = Self { margin: 8.0, grows: 0.25 };
    pub(super) const MIDDLE: Self = Self { margin: 11.0, grows: 0.35 };
    /// Many plants.
    pub(super) const LONG: Self = Self { margin: 15.0, grows: 0.5 };
    /// Plants that are further away, which take longer to grow and to hand over.
    pub(super) const WIDE: Self = Self { margin: 19.0, grows: 0.6 };
    pub(super) const WIDEST: Self = Self { margin: 36.0, grows: 0.75 };

    /// The next plants start when the camera would get this far from the middle.
    pub(super) fn starts(self) -> f32 {
        self.margin - 2.0
    }
}

/// Below this speed, nobody can say where the camera goes, in metres in a second.
const STANDS: f32 = 1.0;
/// The middle lies this much of the margin further ahead than the camera is when they are there.
const AHEAD: f32 = 0.6;
/// The same for the fastest ride, which needs all the room that there is.
const FAR_AHEAD: f32 = 0.95;
/// Room that a fast ride keeps for the frames before the next plants start, in metres.
const SPARE: f32 = 3.0;

/// The middle of the next plants, if they must start to grow now. `now` is the middle of the last
/// ones, and whether they are wrong wherever the camera is.
pub(super) fn next(
    lead: Lead,
    camera: Vec2,
    velocity: Vec2,
    (now, is_wrong): (Option<Vec2>, bool),
) -> Option<Vec2> {
    let Some(now) = now else { return Some(camera) };
    // A camera that jumps has no way.
    if camera.distance(now) > 2.0 * lead.margin {
        return Some(camera);
    }
    let then = camera + velocity * lead.grows;
    if !is_wrong && then.distance(now) < lead.starts() {
        return None;
    }
    let speed = velocity.length();
    // The plants after these ones grow while the camera crosses these ones.
    let crossed = (speed * lead.grows + SPARE) / lead.margin - 1.0;
    let ahead = lead.margin * crossed.clamp(AHEAD, FAR_AHEAD);
    Some(if speed > STANDS { then + velocity / speed * ahead } else { camera })
}

#[cfg(test)]
mod tests {
    use benskin_sim::{riding::Handling, turbo::TOP_SPEED};

    use super::*;

    const STEP: f32 = 1.0 / 60.0;

    /// How far the camera gets from the middle of the plants that show, on this way.
    fn furthest(lead: Lead, way: impl Fn(f32) -> Vec2) -> f32 {
        // The ride is on its way: nobody goes this fast from one moment to the next.
        let first = way(0.0) + (way(STEP) - way(0.0)).normalize() * lead.margin * AHEAD;
        let (mut shown, mut coming) = (first, None::<(Vec2, f32)>);
        let mut most = 0.0_f32;
        for frame in 1..3_000 {
            let time = frame as f32 * STEP;
            let (before, camera) = (way(time - STEP), way(time));
            if let Some((middle, since)) = coming {
                let is_grown = time - since > lead.grows;
                if is_grown && camera.distance(middle) < camera.distance(shown) {
                    (shown, coming) = (middle, None);
                }
            } else if let Some(middle) =
                next(lead, camera, (camera - before) / STEP, (Some(shown), false))
            {
                coming = Some((middle, time));
            }
            most = most.max(camera.distance(shown));
        }
        most
    }

    #[test]
    fn a_rider_never_leaves_the_plants_behind() {
        for lead in [Lead::SHORT, Lead::MIDDLE, Lead::LONG, Lead::WIDE, Lead::WIDEST] {
            for speed in [2.0, 14.0, TOP_SPEED] {
                let straight = furthest(lead, |time| Vec2::X * speed * time);
                // No bike turns sharper than its tyres hold.
                let radius = (speed * speed / Handling::PLAYER.grip).max(25.0);
                let bend = |time| Vec2::from_angle(time * speed / radius) * radius;
                let round = furthest(lead, bend);
                let most = straight.max(round);
                assert!(most <= lead.margin, "{lead:?} at {speed} m/s: {straight} m, {round} m");
            }
        }
    }
}
