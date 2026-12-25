//! Lightning far away, in the clouds of the rain.
//!
//! It is soft on purpose: one part of the sky glows, and it never flashes more than twice in a second.
//! Three flashes in a second can hurt people with photosensitive epilepsy.

use bevy::prelude::*;

use crate::seeds::{Behaviour, Seeds};

/// A flash can come once in each of these spans, in seconds.
const SPAN: f32 = 8.0;
/// The share of the spans that have one.
const OFTEN: f32 = 0.45;
/// Below this rain, there is none.
const LEAST_RAIN: f32 = 0.5;
/// From the first glow of a flash to the second, weaker one, in seconds.
const AGAIN: f32 = 0.6;

/// How bright the flash is at this moment, from 0 to 1, and the way to it along x and z.
pub(super) fn at(seconds: f32, rain: f32, seeds: &Seeds) -> (f32, Vec2) {
    let span = (seconds / SPAN).floor();
    let mut dice = fastrand::Rng::with_seed(seeds.with(Behaviour::Lightning, span as u64));
    // The first numbers of two seeds that follow each other are alike.
    let [_, comes, when, turn] = std::array::from_fn(|_| dice.f32());
    let since = seconds - (span + 0.6 * when) * SPAN;
    if rain < LEAST_RAIN || comes > OFTEN || since < 0.0 {
        return (0.0, Vec2::NEG_Y);
    }
    let glow = |since: f32| if since < 0.0 { 0.0 } else { (-since * 6.0).exp() };
    let bright = 0.8 * glow(since) + 0.5 * glow(since - AGAIN);
    // Mostly ahead of a rider who leaves the start.
    let away = Vec2::from_angle((turn - 0.5) * 4.0).rotate(Vec2::NEG_Y);
    (if bright < 0.01 { 0.0 } else { bright * rain }, away)
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEPS: u32 = 60;

    /// The brightness at each frame of ten minutes of this game.
    fn storm(rain: f32, game: u64) -> Vec<f32> {
        let seeds = Seeds(benskin_sim::seeds::Seeds::of_game(game));
        (0..600 * STEPS).map(|step| at(step as f32 / STEPS as f32, rain, &seeds).0).collect()
    }

    /// The frames where the sky suddenly gets brighter.
    fn starts(sky: &[f32]) -> Vec<usize> {
        (1..sky.len()).filter(|&at| sky[at] > sky[at - 1] + 0.05).collect()
    }

    #[test]
    fn only_heavy_rain_brings_lightning() {
        assert!(storm(0.3, 0).iter().all(|bright| *bright == 0.0));
        for game in 0..10 {
            let flashes = starts(&storm(1.0, game)).len();
            assert!((20..120).contains(&flashes), "{flashes} in ten minutes of game {game}");
        }
    }

    #[test]
    fn it_never_flashes_more_than_twice_in_a_second() {
        for game in 0..40 {
            let starts = starts(&storm(1.0, game));
            let shortest = starts.windows(3).map(|it| it[2] - it[0]).min().unwrap();
            assert!(shortest as u32 >= STEPS, "three flashes in {shortest} frames of game {game}");
        }
    }

    #[test]
    fn each_game_has_its_own_lightning() {
        assert_ne!(storm(1.0, 1), storm(1.0, 2));
        assert_eq!(storm(1.0, 1), storm(1.0, 1));
    }
}
