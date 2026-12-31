//! What a crash sounds like: the files follow from what hit what, and how fast.

use benskin_sim::{
    crash::Obstacle,
    noise::{Blow, Crash},
};
use bevy::prelude::*;

use super::{Heard, Sound, ride::strength};
use crate::noise::Clash;

/// A crash plays at full strength from here on, in decibels: that is a bike into a car at 19 m/s. A
/// harder one is no louder, or every usual crash would be too soft.
const LOUDEST: f32 = 129.0;

pub(super) struct CrashSoundsPlugin;

impl Plugin for CrashSoundsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Clash>().add_systems(Update, clashes.before(super::play));
    }
}

fn clashes(mut clashes: MessageReader<Clash>, mut heard: MessageWriter<Heard>) {
    for clash in clashes.read() {
        let crash = clash.crash();
        for (sound, share, pitch) in sounds_of(&crash) {
            heard.write(
                Heard::from(*sound, clash.at)
                    .with_strength(strength(crash.loudness(), LOUDEST) * share)
                    .with_pitch(crash.pitch() * pitch),
            );
        }
    }
}

/// The files that play together for a crash: how strong and how high each one is.
fn sounds_of(crash: &Crash) -> &'static [(Sound, f32, f32)] {
    let is_hit = |things: &[Obstacle]| crash.things.iter().any(|it| things.contains(it));
    match crash.blow() {
        // Bodies are soft, so they are never as loud as metal.
        _ if is_hit(&[Obstacle::Animal, Obstacle::Person, Obstacle::Cattle]) => {
            &[(Sound::CrashThud, 1.0, 1.0)]
        }
        Blow::Scrape => &[(Sound::CrashScrape, 1.0, 1.0)],
        _ if is_hit(&[Obstacle::Wood, Obstacle::Cart]) => &[(Sound::CrashWood, 1.0, 1.0)],
        Blow::Knock => &[(Sound::HitLight, 1.5, 0.9)],
        Blow::Crunch => &[(Sound::CrashCrunch, 1.0, 1.0)],
        Blow::Smash => &[(Sound::CrashSmash, 1.0, 1.0), (Sound::HitHard, 0.8, 0.85)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn into(other: Obstacle, closing: f32) -> Crash {
        Crash { things: [Obstacle::Bike, other], closing }
    }

    fn first(other: Obstacle, closing: f32) -> Sound {
        sounds_of(&into(other, closing))[0].0
    }

    #[test]
    fn a_faster_crash_plays_other_files_and_louder() {
        let speeds = [1.0, 3.0, 6.0, 14.0];
        let sounds = speeds.map(|closing| first(Obstacle::Vehicle, closing));
        let expected = [Sound::CrashScrape, Sound::HitLight, Sound::CrashCrunch, Sound::CrashSmash];
        assert_eq!(sounds, expected);
        let loud = speeds.map(|it| strength(into(Obstacle::Vehicle, it).loudness(), LOUDEST));
        assert!(loud.is_sorted() && loud[3] > 3.0 * loud[0], "{loud:?}");
    }

    #[test]
    fn wood_breaks_and_a_body_only_thuds() {
        assert_eq!(first(Obstacle::Wood, 8.0), Sound::CrashWood);
        assert_eq!(first(Obstacle::Cart, 8.0), Sound::CrashWood);
        for body in [Obstacle::Animal, Obstacle::Person, Obstacle::Cattle] {
            assert!([2.0, 14.0].map(|closing| first(body, closing)) == [Sound::CrashThud; 2]);
        }
    }

    #[test]
    fn a_crash_at_19_metres_per_second_plays_at_full_strength_and_a_harder_one_too() {
        let plays = |closing| {
            let loudness = into(Obstacle::Vehicle, closing).loudness();
            Heard::here(Sound::CrashSmash).with_strength(strength(loudness, LOUDEST)).strength
        };
        assert!(plays(14.0) < 0.85 && plays(19.0) > 0.95, "{} {}", plays(14.0), plays(19.0));
        assert!(plays(45.0) >= plays(19.0));
    }
}
