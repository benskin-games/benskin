//! What hides the map until the things around the player are there, at the start of the game, after a
//! gate and after a new level of quality. The ride waits behind it, so nobody rides through houses that
//! are not there yet.

use std::time::Duration;

use benskin_sim::quality::Level;
use bevy::{platform::time::Instant, prelude::*};

use super::{
    Looks,
    far::{FarTowns, far_until},
    loading::Loading,
    near::{AT_THE_START, FIRST_RIDE},
};
use crate::{
    chip::Prepares,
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
/// So many frames in a row, the graphics chip had nothing left to prepare: each new thing may need more.
const CALM_FRAMES: u32 = 10;
/// Once the things are there, the chip gets this long at most, in seconds.
const LONGEST_FOR_THE_CHIP: f32 = 30.0;
/// The least time that a browser works on the town in each frame, in milliseconds: during the ride, and
/// behind the veil, where nobody sees a slow frame.
const LEAST: (u64, u64) = (3, 60);
/// The share of a slow frame that it works, so that the town also comes on a slow device.
const SHARE: (f32, f32) = (0.12, 0.6);
/// Never more than this in one frame, in seconds.
const MOST: (f32, f32) = (0.02, 0.5);

/// What only looks how far away things are does so once in so many frames.
const TURNS: u32 = 4;

/// Once in [`TURNS`] frames, or in each one while nobody sees the map: then the town should come soon.
/// Systems with another `turn` run in other frames, so that no frame has them all.
pub(crate) fn takes_turns(
    turn: u32,
) -> impl FnMut(Option<Res<Veil>>, Local<u32>) -> bool + Clone + Send + 'static {
    let all = std::env::var("BENSKIN_TURNS").is_ok_and(|it| !it.contains(&turn.to_string()));
    move |veil, mut frame| {
        if all {
            return true;
        }
        *frame = frame.wrapping_add(1);
        veil.is_none_or(|veil| veil.is_closed()) || (*frame + turn).is_multiple_of(TURNS)
    }
}

/// How dark the picture is while the town comes.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Veil {
    waits: Option<f32>,
    darkness: f32,
    /// Since when the things are there, in seconds of `waits`, and how long the chip is calm, in frames.
    there: Option<f32>,
    calm: u32,
    /// How long a browser may still work on the town in this frame.
    left: Duration,
}

impl Default for Veil {
    fn default() -> Self {
        Self { waits: Some(0.0), darkness: 1.0, there: None, calm: 0, left: Duration::ZERO }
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

    /// Whether the graphics chip can draw what is there. It draws behind the veil, so that it knows all of
    /// it when the veil goes.
    fn chip_is_ready(&mut self, is_there: bool, is_busy: Option<bool>, waits: f32) -> bool {
        if !is_there {
            (self.there, self.calm) = (None, 0);
            return false;
        }
        // Nothing draws in most tests.
        let Some(is_busy) = is_busy else { return true };
        self.calm = if is_busy { 0 } else { self.calm + 1 };
        let since = *self.there.get_or_insert(waits);
        self.calm >= CALM_FRAMES || waits - since > LONGEST_FOR_THE_CHIP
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

/// Hides the map while another level of quality comes. The chip needs new programs for nearly all that it
/// draws: on a phone with OpenGL, the picture stood still for 15 seconds, and things were missing.
pub(super) fn close_for_a_new_level(
    choice: Option<Res<QualityChoice>>,
    mut last: Local<Option<Level>>,
    veil: ResMut<Veil>,
    ride: ResMut<Time<Virtual>>,
) {
    let level = quality::now(choice);
    if last.replace(level).is_some_and(|last| last != level) {
        close(veil, ride);
    }
}

/// Shows the map once what is around the player is there, and the graphics chip can draw it.
pub(super) fn open(
    (real, mut ride): (Res<Time<Real>>, ResMut<Time<Virtual>>),
    mut veil: ResMut<Veil>,
    (loading, looks, far): (Res<Loading>, Res<Looks>, Res<FarTowns>),
    (groves, album): (Option<Res<groves_view::Around>>, Option<Res<Album>>),
    (camera, choice): (Query<&GlobalTransform, Eye>, Option<Res<QualityChoice>>),
    chip: Option<Res<Prepares>>,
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
        let is_ready = veil.chip_is_ready(is_there, chip.map(|chip| chip.is_busy()), waits);
        if is_ready || waits > LONGEST {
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
    fn a_system_takes_its_turn_only_once_the_map_shows() {
        #[derive(Resource, Default)]
        struct Ran([u32; 2]);
        let mut app = App::new();
        app.init_resource::<Ran>().init_resource::<Veil>().add_systems(
            Update,
            (
                (|mut ran: ResMut<Ran>| ran.0[0] += 1).run_if(takes_turns(0)),
                (|mut ran: ResMut<Ran>| ran.0[1] += 1).run_if(takes_turns(1)),
            ),
        );
        (0..8).for_each(|_| app.update());
        assert_eq!(app.world().resource::<Ran>().0, [8, 8]);
        app.world_mut().resource_mut::<Veil>().waits = None;
        (0..8).for_each(|_| app.update());
        assert_eq!(app.world().resource::<Ran>().0, [10, 10]);
    }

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

    #[test]
    fn the_veil_waits_for_the_graphics_chip_but_not_for_ever() {
        let mut veil = Veil::default();
        assert!(veil.chip_is_ready(true, None, 1.0), "nothing draws");
        assert!(!veil.chip_is_ready(false, None, 1.0), "the houses are missing");
        let mut frames = |is_busy, waits| {
            (0..CALM_FRAMES).map(|_| veil.chip_is_ready(true, Some(is_busy), waits)).collect()
        };
        let busy: Vec<bool> = frames(true, 2.0);
        assert!(!busy.contains(&true));
        let calm: Vec<bool> = frames(false, 3.0);
        assert_eq!(calm.iter().position(|it| *it), Some(calm.len() - 1));
        let still_busy: Vec<bool> = frames(true, 3.0 + LONGEST_FOR_THE_CHIP);
        assert!(still_busy.contains(&true));
    }

    #[test]
    fn only_another_level_closes_the_veil_and_stops_the_ride() {
        use benskin_sim::quality::{Platform, Quality};

        let mut app = App::new();
        app.init_resource::<Time<Virtual>>().add_systems(Update, close_for_a_new_level);
        let mut closes = |tier| {
            let open = Veil { waits: None, darkness: 0.0, ..default() };
            app.insert_resource(open);
            app.insert_resource(QualityChoice { tier, platform: Platform::Phone });
            app.world_mut().resource_mut::<Time<Virtual>>().set_relative_speed(1.0);
            app.update();
            let speed = app.world().resource::<Time<Virtual>>().relative_speed();
            (app.world().resource::<Veil>().is_closed(), speed)
        };
        assert_eq!(closes(Quality::Low), (false, 1.0), "the start has its own veil");
        assert_eq!(closes(Quality::Low), (false, 1.0), "the same again");
        assert_eq!(closes(Quality::Medium), (true, 0.0));
        assert_eq!(closes(Quality::Medium), (false, 1.0));
    }
}
