//! The noises that the bike of the player makes, and those of the people around it.

use avian3d::prelude::LinearVelocity;
use benskin_sim::{
    crash::Obstacle,
    noise::{BREAKS, ENGINE, ROBBERY, SHOUT, Source, skid},
    parts::Part,
};
use bevy::prelude::*;

use super::{Clash, Noise};
use crate::{
    bike::{self, Bike, Controls, Driven},
    crossing::Scared,
    parts::{PartBroke, Smashed, Touches},
    riders::Touched,
    runaway::Runner,
    strangers::Robbed,
    theft::{News, What},
};

/// A slower bike stops without a skid, in metres per second.
const SKIDS_FROM: f32 = 6.0;
/// One hit shakes the bike several times. It makes one noise, in seconds.
const ONE_HIT: f32 = 0.35;
/// The throttle is low under the first share, and wide open over the second.
const LOW: f32 = 0.3;
const HIGH: f32 = 0.8;
/// An engine surprises people only after this long at a low throttle, in seconds.
const CALM: f32 = 2.0;

type Rider = (Entity, &'static Transform, &'static Driven);

/// The player's bike hits something else than a bike. Only the loudest hit of one moment sounds.
pub(super) fn hit(
    time: Res<Time>,
    bike: Option<Single<Rider, With<Bike>>>,
    touches: Touches,
    mut smashed: MessageReader<Smashed>,
    mut quiet: Local<f32>,
    mut clashes: MessageWriter<Clash>,
) {
    let Some(bike) = bike else { return };
    let (bike, place, came) = *bike;
    *quiet -= time.delta_secs();
    let clash =
        |other, closing| Clash { at: place.translation, one: Obstacle::Bike, other, closing };
    let gone = smashed.read().map(|it| clash(it.obstacle, it.closing));
    let there = touches
        .of(bike, came.0)
        // Two bikes have their own message, and the road is no obstacle.
        .filter(|it| !matches!(it.obstacle, Obstacle::Bike | Obstacle::Road))
        .map(|it| clash(it.obstacle, it.comes));
    let loudest = gone
        .chain(there)
        .map(|clash| (clash, clash.crash().loudness()))
        .filter(|(_, loudness)| *loudness > 0.0)
        .max_by(|one, other| one.1.total_cmp(&other.1));
    if let Some((clash, _)) = loudest {
        if *quiet <= 0.0 {
            clashes.write(clash);
        }
        *quiet = ONE_HIT;
    }
}

/// Any two bikes hit each other.
pub(super) fn touch(mut touched: MessageReader<Touched>, mut clashes: MessageWriter<Clash>) {
    clashes.write_batch(touched.read().map(|touch| Clash {
        at: touch.at,
        one: Obstacle::Bike,
        other: Obstacle::Bike,
        closing: touch.closing,
    }));
}

/// The tyres slide once each time the player brakes hard.
pub(super) fn brake(
    controls: Option<Res<Controls>>,
    bike: Option<Single<(&Transform, &LinearVelocity), With<Bike>>>,
    mut braked: Local<bool>,
    mut noises: MessageWriter<Noise>,
) {
    let (Some(controls), Some(bike)) = (controls, bike) else { return };
    let brakes = controls.throttle < -0.5;
    let first = brakes && !std::mem::replace(&mut *braked, brakes);
    let (place, velocity) = *bike;
    let speed = velocity.dot(bike::heading(place));
    if first && speed > SKIDS_FROM {
        noises.write(Noise { source: Source::Skid, at: place.translation, loudness: skid(speed) });
    }
}

/// The throttle, and how long it has been low, in seconds.
#[derive(Debug, Default)]
pub(super) struct Throttle {
    low: f32,
}

impl Throttle {
    /// Whether the engine roars out of nowhere now.
    fn roars(&mut self, throttle: f32, seconds: f32) -> bool {
        if throttle < LOW {
            self.low += seconds;
        }
        let roars = throttle > HIGH && self.low >= CALM;
        if throttle > HIGH {
            self.low = 0.0;
        }
        roars
    }
}

/// The engine roars when the driver opens the throttle after a calm moment.
pub(super) fn roar(
    time: Res<Time>,
    controls: Option<Res<Controls>>,
    bike: Option<Single<&Transform, With<Bike>>>,
    mut throttle: Local<Throttle>,
    mut noises: MessageWriter<Noise>,
) {
    let (Some(controls), Some(bike)) = (controls, bike) else { return };
    if throttle.roars(controls.throttle, time.delta_secs()) {
        noises.write(Noise { source: Source::Engine, at: bike.translation, loudness: ENGINE });
    }
}

/// A part of the bike breaks, or whoever jumped away from it shouts with fright.
pub(super) fn shout(
    bike: Option<Single<&Transform, With<Bike>>>,
    mut broke: MessageReader<PartBroke>,
    mut scared: MessageReader<Scared>,
    mut noises: MessageWriter<Noise>,
) {
    // The hit that bends a wheel says it all.
    let breaks = broke.read().filter(|it| it.0 != Part::Wheel).count() > 0;
    let shouts = scared.read().count() > 0;
    let Some(bike) = bike else { return };
    let at = bike.translation;
    if breaks {
        noises.write(Noise { source: Source::Breaks, at, loudness: BREAKS });
    }
    if shouts {
        noises.write(Noise { source: Source::Shout, at, loudness: SHOUT });
    }
}

/// Someone calls for help: a client runs away with the fare, a bandit takes the cash, or a thief
/// takes the bike.
pub(super) fn call_for_help(
    bike: Option<Single<&Transform, With<Bike>>>,
    runners: Query<(), Added<Runner>>,
    mut robbed: MessageReader<Robbed>,
    mut news: MessageReader<News>,
    mut noises: MessageWriter<Noise>,
) {
    let is_robbed = robbed.read().count() > 0 || !runners.is_empty();
    let here = bike.filter(|_| is_robbed).map(|bike| bike.translation);
    let stolen = news.read().filter(|it| it.what == What::RodeOff).last().map(|it| it.at);
    if let Some(at) = here.or(stolen) {
        noises.write(Noise { source: Source::Robbery, at, loudness: ROBBERY });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_engine_roars_only_after_a_calm_moment() {
        let mut throttle = Throttle::default();
        assert!(!throttle.roars(1.0, 0.1), "it was not calm");
        assert!(!throttle.roars(0.0, CALM));
        assert!(throttle.roars(1.0, 0.1));
        assert!(!throttle.roars(1.0, 0.1), "once");
        assert!(!throttle.roars(0.0, 0.2) && !throttle.roars(1.0, 0.1), "too soon");
    }
}
