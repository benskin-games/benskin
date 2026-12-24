//! Rides down the whole street, and streets full of riders.

use super::*;

/// Rides down the whole street. A careful player slows down, reads the arms of the riders around
/// them, and looks for the line with the most room. A careless one goes straight on. `None` when
/// the player never arrives.
fn ride_down_the_street(seed: u64, careful: bool) -> Option<App> {
    let mut app = new_app(Traffic { seed, ..Traffic::default() }, Shape::default());
    let bike = player(&mut app);
    for _ in 0..150 * STEPS_PER_SECOND {
        let place = *app.world().get::<Transform>(bike)?;
        if place.translation.z < -285.0 {
            return Some(app);
        }
        let controls = if careful { careful_controls(&mut app, place) } else { straight_on(place) };
        app.insert_resource(controls);
        app.update();
    }
    None
}

/// Full throttle down the middle of the street, whoever comes.
fn straight_on(place: Transform) -> Controls {
    Controls { throttle: 1.0, steer: towards_the_line(place, 0.0) }
}

/// The steering that brings the bike to the line `x` of the street.
fn towards_the_line(place: Transform, x: f32) -> f32 {
    let wanted = ((x - place.translation.x) * 0.8).clamp(-0.5, 0.5);
    ((place.forward().x - wanted) * 4.0).clamp(-1.0, 1.0)
}

fn careful_controls(app: &mut App, place: Transform) -> Controls {
    let at = place.translation;
    let world = app.world_mut();
    let mut riders = world.query::<(&Transform, &OtherRider)>();
    let around: Vec<(f32, f32)> = riders
        .iter(world)
        .map(|(other, rider)| {
            // An arm out to the right of someone who faces the player is on the player's left.
            let right = other.right().x;
            let aside = match rider.signals().arm_out {
                Some(Side::Right) => right,
                Some(Side::Left) => -right,
                None => 0.0,
            };
            (other.translation.x + aside, at.z - other.translation.z)
        })
        // The camera is 8 m behind the bike, so the player sees who is about to overtake.
        .filter(|(_, ahead)| (-7.0..35.0).contains(ahead))
        .collect();
    let crowded = |line: f32| -> f32 {
        let near = around.iter().filter(|(x, _)| (x - line).abs() < 1.9);
        let room: f32 = near.map(|(x, ahead)| (2.2 - (x - line).abs()) * (40.0 - ahead)).sum();
        // Never cross in front of someone who is already close.
        let between = |x: f32| (x - x.clamp(line.min(at.x), line.max(at.x))).abs() < 1.2;
        let crosses = around.iter().any(|&(x, ahead)| ahead < 14.0 && between(x));
        room + if crosses { 500.0 } else { 0.0 }
    };
    let line = (-8..=8i8)
        .map(|step| f32::from(step) * 0.4)
        .min_by(|&one, &other| {
            let cost = |line: f32| crowded(line) + 6.0 * (line - at.x).abs();
            cost(one).total_cmp(&cost(other))
        })
        .unwrap_or(at.x);
    let blocked =
        around.iter().any(|(x, ahead)| (x - at.x).abs() < 1.3 && (0.0..9.0).contains(ahead));
    Controls {
        throttle: match (blocked, around.is_empty()) {
            (true, _) => 0.12,
            (_, true) => 0.5,
            _ => 0.3,
        },
        steer: towards_the_line(place, line),
    }
}

#[test]
fn a_careful_player_crosses_the_whole_street_without_a_touch() {
    for seed in 0..4 {
        let app = ride_down_the_street(seed, true).unwrap();
        assert_eq!(touches_of_the_player(&app), 0, "seed {seed}");
    }
}

#[test]
fn a_careless_player_does_not() {
    let touched = (0..4)
        .filter(|&seed| touches_of_the_player(&ride_down_the_street(seed, false).unwrap()) > 0);
    assert!(touched.count() >= 2);
}

/// Eight riders, and people who wave, around a player who stands beside the road.
#[test]
fn a_crowded_street_never_stops_for_good() {
    for seed in 0..2 {
        let mut app = new_app(Traffic { seed, ..Traffic::default() }, Shape::default());
        let bike = player(&mut app);
        put_at(&mut app, bike, Vec3::new(-9.0, 0.8, -120.0));
        let mut places = vec![riders(&mut app)];
        assert_eq!(places[0].len(), 8);
        for _ in 0..90 {
            run(&mut app, 1);
            places.push(riders(&mut app));
        }
        // To move to and fro does not count.
        for (before, after) in places.iter().zip(&places[25..]) {
            for ((before, _), (after, _)) in before.iter().zip(after) {
                let waits_at_an_end = after.z.abs() > 285.0;
                let went_on = (after.z - before.z).abs() > 5.0;
                assert!(went_on || waits_at_an_end, "seed {seed}: stuck at {after}");
            }
        }
    }
}

#[test]
fn riders_stay_upright_on_the_road() {
    let mut app = new_app(Traffic::default(), Shape::default());
    for _ in 0..40 {
        run(&mut app, 1);
        let relief = app.world().resource::<Shape>().0.clone();
        for (place, _) in riders(&mut app) {
            let height = place.y - relief.height(place.x, place.z);
            assert!(place.x.abs() < 4.5, "off the road at {place}");
            assert!((0.2..1.5).contains(&height), "{height} m above the ground at {place}");
        }
    }
}
