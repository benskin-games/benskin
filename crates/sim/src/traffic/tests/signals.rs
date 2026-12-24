//! What the others can read: every move has a sign that shows long enough.

use super::*;
use crate::riding::COASTING;

/// A crowded road, drawn from a seed.
fn crowded(seed: u64) -> Scene {
    let mut rng = Rng::with_seed(seed);
    let mut across = || rng.f32() * 6.0 - 3.0;
    let mut scene = Scene::default();
    for place in 1..=6u8 {
        let ahead = f32::from(place) * 25.0;
        scene.hazards.push(if place % 3 == 0 {
            goat(across(), ahead)
        } else {
            pothole(across(), ahead)
        });
        scene.bikes.push(bike(across(), ahead + 10.0, -6.0));
        scene.bikes.push(bike(across(), ahead - 5.0, 4.0));
    }
    scene.client = seed.is_multiple_of(2).then_some(90.0);
    scene
}

fn crowded_rides() -> impl Iterator<Item = Vec<Moment>> {
    (0..200u64).map(|seed| {
        let manner = Manner::ALL[(seed % 5) as usize];
        ride(&mut Rider::new(manner, seed), &crowded(seed), 20.0)
    })
}

/// How long a signal has been shown without a break, before each moment.
fn shown_for(ride: &[Moment], shows: impl Fn(&Signals) -> bool) -> Vec<f32> {
    let mut shown = 0.0;
    ride.iter()
        .map(|moment| {
            let before = shown;
            shown = if shows(&moment.choice.signals) { shown + BEAT } else { 0.0 };
            before
        })
        .collect()
}

#[test]
fn the_same_seed_makes_the_same_choices() {
    let choices = |seed| ride(&mut Rider::new(Manner::Ordinary, seed), &crowded(3), 20.0);
    assert_eq!(choices(7), choices(7));
    assert_ne!(choices(7), choices(8));
}

#[test]
fn a_rider_never_shows_an_arm_too_short_to_be_read() {
    let mut arms = 0;
    for ride in crowded_rides() {
        for shows in [
            (|signals| signals.arm_up) as fn(&Signals) -> bool,
            |signals| signals.arm_out == Some(Side::Left),
            |signals| signals.arm_out == Some(Side::Right),
        ] {
            let shown = shown_for(&ride, shows);
            for (moment, shown) in ride.iter().zip(shown) {
                let signals = moment.choice.signals;
                if shown > 0.0 && !shows(&signals) && !signals.light {
                    arms += 1;
                    assert!(shown > READABLE - 0.01, "an arm for {shown} s before {moment:?}");
                }
            }
        }
    }
    assert!(arms > 200, "only {arms} arms");
}

#[test]
fn a_rider_never_leaves_their_line_without_a_clue() {
    let mut moves = 0;
    for ride in crowded_rides() {
        for side in [Side::Left, Side::Right] {
            let shown = shown_for(&ride, |signals| points_to(signals, side));
            for (pair, shown) in ride.windows(2).zip(&shown[1..]) {
                let step = pair[1].choice.line - pair[0].choice.line;
                let stays = pair[1].choice.line == pair[0].across;
                if !stays && step != 0.0 && Side::of(step) == side {
                    moves += 1;
                    assert!(*shown > NOTICE - 0.01, "a clue of {shown} s before {pair:?}");
                }
            }
        }
    }
    assert!(moves > 200, "only {moves} moves");
}

#[test]
fn a_rider_never_brakes_hard_without_a_clue() {
    let mut brakes = 0;
    for ride in crowded_rides() {
        let shown = shown_for(&ride, |signals| signals.arm_up);
        for (pair, shown) in ride.windows(2).zip(&shown[1..]) {
            if pair[0].speed - pair[1].speed > COASTING * BEAT + 0.01 {
                brakes += 1;
                assert!(*shown > NOTICE - 0.01, "a clue of {shown} s before {pair:?}");
            }
        }
    }
    assert!(brakes > 200, "only {brakes} brakes");
}

#[test]
fn a_rider_signals_as_soon_as_a_client_waves() {
    let mut rider = Rider::new(Manner::Ordinary, 1);
    let ride = ride(&mut rider, &Scene { client: Some(10.0), ..Scene::default() }, 0.1);
    assert!(ride[0].choice.signals.arm_up);
}
