//! The wave of a hard hit: a low ridge of dust that runs away from it over the ground, for a moment.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::pool::{Puff, Puffs};
use crate::view::CREAM;

/// Speed that a hit takes from the bike for the strongest wave, in metres per second, and the speed
/// up to which the wave is the weakest.
const STRONGEST: f32 = 14.0;
const WEAKEST: f32 = 5.0;
/// How far the weakest and the strongest wave run, in metres.
const REACH: (f32, f32) = (2.2, 5.5);
/// Where it starts, in metres from the middle.
const STARTS: f32 = 0.5;
/// How long it runs, in seconds.
const LIFE: f32 = 0.5;
/// How well it shows, from 0 to 1.
const SHOWS: (f32, f32) = (0.45, 0.8);
/// Small clouds that run with it.
const CLOUDS: (f32, f32) = (10.0, 22.0);
/// Width of a cloud when it comes and when it goes, in metres.
const CLOUD: (f32, f32) = (0.25, 0.9);
/// How high the ridge is, and how far it lies above the ground at its edges, in metres.
const HIGH: f32 = 0.3;
const ABOVE: f32 = 0.06;
/// Width of the slope that looks outwards and of the one behind it, in metres.
const FRONT: f32 = 0.25;
const BEHIND: f32 = 0.85;
/// How much thinner the dust is in some places, from 0 to 1.
const UNEVEN: f32 = 0.35;
/// Corners around the ring, on each of its three lines.
const AROUND: u16 = 40;

/// How strong the wave of a hit is, from 0 to 1.
pub(super) fn strength(lost: f32) -> f32 {
    ((lost - WEAKEST) / (STRONGEST - WEAKEST)).clamp(0.0, 1.0)
}

fn between((weak, strong): (f32, f32), strength: f32) -> f32 {
    weak + (strong - weak) * strength
}

/// A ring that grows over the ground.
#[derive(Debug, Clone, Copy)]
pub(super) struct Wave {
    middle: Vec2,
    /// Seconds so far.
    age: f32,
    /// In metres.
    reach: f32,
    pub(super) color: Color,
    alpha: f32,
}

impl Wave {
    /// Lets the time pass, and says whether it still runs.
    pub(super) fn lasts(&mut self, seconds: f32) -> bool {
        self.age += seconds;
        self.age < LIFE
    }

    /// Distance of its ridge from the middle, in metres. It starts fast and slows down.
    fn radius(&self) -> f32 {
        let left = 1.0 - self.age / LIFE;
        STARTS + (self.reach - STARTS) * (1.0 - left * left)
    }

    /// Its corners and how well each shows: from the line inside to the ridge and the line outside.
    pub(super) fn corners(
        &self,
        height: impl Fn(Vec2) -> f32,
    ) -> impl Iterator<Item = (Vec3, f32)> {
        let radius = self.radius();
        let left = 1.0 - self.age / LIFE;
        let lines = [
            ((radius - BEHIND).max(0.0), ABOVE, 0.0),
            (radius, ABOVE + HIGH * left, self.alpha * left),
            (radius + FRONT, ABOVE, 0.0),
        ];
        (0..AROUND).flat_map(move |step| {
            let angle = f32::from(step) / f32::from(AROUND) * TAU;
            let out = Vec2::from_angle(angle);
            let thin = (angle * 5.0 + self.middle.x).sin() * (angle * 3.0 + self.middle.y).cos();
            let shows = 1.0 - UNEVEN * (0.5 + 0.5 * thin);
            lines.map(|(away, up, alpha)| {
                let at = self.middle + out * away;
                (Vec3::new(at.x, height(at) + up, at.y), alpha * shows)
            })
        })
    }

    /// The corners of its triangles, two for each slope of each step around it.
    pub(super) fn triangles() -> impl Iterator<Item = u16> {
        (0..AROUND).flat_map(|step| {
            let (here, next) = (step * 3, (step + 1) % AROUND * 3);
            [0, 1].into_iter().flat_map(move |line| {
                let (a, b, c, d) = (here + line, here + line + 1, next + line, next + line + 1);
                [a, b, d, a, d, c]
            })
        })
    }
}

impl Puffs {
    /// A wave around `ground`. Wet ground, where `dry` is below 1, gives less.
    pub(super) fn wave(&mut self, ground: Vec3, strength: f32, dry: f32, color: Color) {
        let color = color.mix(&CREAM, 0.6);
        let reach = between(REACH, strength);
        let alpha = between(SHOWS, strength) * dry;
        self.waves.push(Wave { middle: ground.xz(), age: 0.0, reach, color, alpha });
        let clouds = between(CLOUDS, strength) as u16;
        for cloud in 0..clouds {
            // Not all as fast, or it would look like a machine made it.
            let (turned, faster) = (self.dice.f32(), 0.75 + 0.3 * self.dice.f32());
            let angle = (f32::from(cloud) + 0.8 * turned) / f32::from(clouds) * TAU;
            let out = Vec3::new(angle.cos(), 0.0, angle.sin());
            self.add(Puff {
                at: ground + out * STARTS,
                velocity: out * reach / LIFE * faster + Vec3::Y * 0.4,
                weight: 0.0,
                age: 0.0,
                life: LIFE,
                width: CLOUD,
                streak: 0.0,
                color,
                alpha: alpha * 0.6,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far the ridge is after some seconds, or nothing when the wave is gone.
    fn ridge(strength: f32, seconds: f32) -> Option<f32> {
        let mut puffs = Puffs::default();
        puffs.wave(Vec3::ZERO, strength, 1.0, CREAM);
        puffs.step(seconds);
        puffs.waves.first().map(Wave::radius)
    }

    #[test]
    fn a_harder_hit_sends_the_wave_further() {
        assert!(strength(6.0) < strength(12.0) && strength(5.0) == 0.0 && strength(90.0) == 1.0);
        assert!(ridge(0.0, 0.3) < ridge(1.0, 0.3));
    }

    #[test]
    fn it_runs_outwards_and_soon_goes_away() {
        assert!(ridge(1.0, 0.0) < ridge(1.0, 0.1) && ridge(1.0, 0.1) < ridge(1.0, 0.4));
        assert_eq!(ridge(1.0, LIFE + 0.01), None);
    }

    #[test]
    fn it_follows_the_ground() {
        let mut puffs = Puffs::default();
        puffs.wave(Vec3::ZERO, 1.0, 1.0, CREAM);
        let slope = |at: Vec2| at.x * 0.2;
        let corners: Vec<_> = puffs.waves[0].corners(slope).collect();
        assert!(corners.iter().all(|(at, _)| at.y > slope(at.xz())));
        assert!(Wave::triangles().all(|corner| usize::from(corner) < corners.len()));
    }
}
