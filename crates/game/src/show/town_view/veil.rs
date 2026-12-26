//! What hides the map until the things around the player are there, at the start of the game and after
//! a gate. The ride waits behind it, so nobody rides through houses that are not there yet.

use std::time::Duration;

use bevy::{platform::time::Instant, prelude::*};

use super::{
    Looks,
    far::{FarTowns, far_until},
    loading::Loading,
    near::{AT_THE_START, FIRST_RIDE},
};
use crate::{
    flora::Album,
    groves_view,
    mirror::Eye,
    quality::{self, QualityChoice},
    work::Steps,
};

/// The veil takes this long to go, in seconds.
const FADES: f32 = 0.7;
/// It goes after this time in any case, in seconds: on a slow network, plain boxes stand in for the
/// houses that are still on their way.
const LONGEST: f32 = 60.0;
/// The least time that a browser works on the town in each frame, in milliseconds: during the ride, and
/// behind the veil, where nobody sees a slow frame.
const LEAST: (u64, u64) = (3, 60);
/// The share of a slow frame that it works, so that the town also comes on a slow device.
const SHARE: (f32, f32) = (0.12, 0.6);
/// Never more than this in one frame, in seconds.
const MOST: (f32, f32) = (0.02, 0.5);

/// How dark the picture is while the town comes.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Veil {
    waits: Option<f32>,
    darkness: f32,
    /// How long a browser may still work on the town in this frame.
    left: Duration,
}

impl Default for Veil {
    fn default() -> Self {
        Self { waits: Some(0.0), darkness: 1.0, left: Duration::ZERO }
    }
}

impl Veil {
    /// Whether nobody sees the map yet.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.waits.is_some()
    }

    /// How dark the picture is, from 0 to 1.
    #[must_use]
    pub fn darkness(&self) -> f32 {
        self.darkness
    }

    /// Goes on with this work. All that works on the town shares the time of the frame.
    pub(crate) fn go_on<T: Send + 'static>(&mut self, steps: &mut Steps<T>) -> Option<T> {
        let start = Instant::now();
        let done = steps.go_on(self.left);
        self.left = self.left.saturating_sub(start.elapsed());
        done
    }

    /// How long a browser may work on the town in this frame, when the last one took `frame`.
    fn slice(&self, frame: Duration) -> Duration {
        let slice = |least, share, most| {
            Duration::from_millis(least)
                .max(frame.mul_f32(share).min(Duration::from_secs_f32(most)))
        };
        if self.is_closed() {
            slice(LEAST.1, SHARE.1, MOST.1)
        } else {
            slice(LEAST.0, SHARE.0, MOST.0)
        }
    }
}

/// Gives the town its time in this frame.
pub(super) fn share_the_frame(mut veil: ResMut<Veil>, time: Res<Time<Real>>) {
    veil.left = veil.slice(time.delta());
}

/// Hides the map that the player comes to.
pub(super) fn close(mut veil: ResMut<Veil>, mut ride: ResMut<Time<Virtual>>) {
    *veil = Veil::default();
    ride.set_relative_speed(0.0);
}

/// Shows the map once what is around the player is there.
pub(super) fn open(
    (real, mut ride): (Res<Time<Real>>, ResMut<Time<Virtual>>),
    mut veil: ResMut<Veil>,
    (loading, looks, far): (Res<Loading>, Res<Looks>, Res<FarTowns>),
    (groves, album): (Option<Res<groves_view::Around>>, Option<Res<Album>>),
    (camera, choice): (Query<&GlobalTransform, Eye>, Option<Res<QualityChoice>>),
) {
    let seconds = real.delta_secs();
    if let Some(waits) = veil.waits {
        let eye = camera.iter().next().map_or(Vec2::ZERO, |eye| eye.translation().xz());
        let reach = far_until(quality::now(choice)).min(AT_THE_START) + FIRST_RIDE;
        let is_there = groves.is_none_or(|it| it.is_there())
            && album.is_none_or(|it| it.is_painted())
            && loading.has_the_first(&looks)
            && far.has_the_nearest(eye, reach, |look| loading.is_first(*look));
        veil.waits = Some(waits + seconds);
        if is_there || waits > LONGEST {
            veil.waits = None;
            info!("the first things of the town came after {:.1} s", waits + seconds);
            ride.set_relative_speed(1.0);
        }
    } else if veil.darkness > 0.0 {
        // The first frame after a long wait can be a slow one.
        veil.darkness = (veil.darkness - seconds.min(0.05) / FADES).max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slow_device_works_longer_but_never_stops_the_ride() {
        let mut veil = Veil::default();
        let ms = Duration::from_millis;
        assert_eq!(veil.slice(ms(16)), ms(60));
        assert!(veil.slice(ms(400)) > ms(200));
        veil.waits = None;
        assert_eq!(veil.slice(ms(16)), ms(3));
        assert!(veil.slice(ms(50)) > ms(5));
        assert_eq!(veil.slice(ms(5_000)), ms(20));
    }
}
