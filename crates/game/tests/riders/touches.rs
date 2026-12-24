//! Hazards and touches between bikes.

use super::*;

#[test]
fn a_pothole_throws_another_rider_up_too() {
    let mut app = quiet_street();
    let bike = player(&mut app);
    put(&mut app, bike, -8.0);
    let rider = add_rider(&mut app, 1, -40.0);
    let x = place_of(&app, rider).x;
    app.world_mut().spawn(pothole(x, -36.0));
    let mut highest = 0.0f32;
    for _ in 0..2 * STEPS_PER_SECOND {
        app.update();
        highest = highest.max(place_of(&app, rider).y);
    }
    assert!(highest > bike::SIZE.y / 2.0 + 0.1, "{highest} m");
}

/// Rides at full throttle, and grazes a rider who comes from the front.
fn a_touch() -> App {
    let mut app = quiet_street();
    let rider = add_rider(&mut app, 1, -40.0);
    let bike = player(&mut app);
    let x = place_of(&app, rider).x;
    put(&mut app, bike, x + 0.58);
    app.insert_resource(Controls { throttle: 1.0, steer: 0.0 });
    for _ in 0..4 * STEPS_PER_SECOND {
        app.update();
        if touches_of_the_player(&app) > 0 {
            break;
        }
        // The rider keeps to their line, whatever they decide.
        put(&mut app, rider, x);
    }
    assert_eq!(touches_of_the_player(&app), 1);
    app
}

#[test]
fn a_touch_makes_both_bikes_wobble() {
    let mut app = a_touch();
    let world = app.world_mut();
    let mut wobbling = world.query_filtered::<&Wobbling, With<Motorbike>>();
    assert_eq!(wobbling.iter(world).filter(|wobbling| !wobbling.0.is_over()).count(), 2);
}

#[test]
fn a_touch_shakes_the_client() {
    let mut app = a_touch();
    run(&mut app, 1);
    let world = app.world_mut();
    let moods: Vec<_> = world.query::<&Client>().iter(world).map(Client::mood).collect();
    assert_ne!(moods, [Mood::Calm]);
}

#[test]
fn a_touch_costs_speed() {
    let mut app = a_touch();
    let bike = player(&mut app);
    let speed = app.world().get::<LinearVelocity>(bike).unwrap().length();
    assert!(speed < TOP_SPEED - 3.0, "still {speed} m/s");
}

#[test]
fn a_bike_that_wobbles_does_not_go_straight() {
    let mut app = a_touch();
    let bike = player(&mut app);
    let mut furthest = 0.0f32;
    for _ in 0..STEPS_PER_SECOND {
        app.update();
        let turned = app.world().get::<Transform>(bike).unwrap().forward().x;
        furthest = furthest.max(turned.abs());
    }
    assert!((0.03..0.3).contains(&furthest), "{furthest}");
}

/// How far beside their line a rider passes a hazard, given by where it is, in metres.
fn aside_from<Hazard: Bundle>(hazard: impl Fn(f32, f32) -> Hazard) -> f32 {
    let mut app = quiet_street();
    let bike = player(&mut app);
    put(&mut app, bike, -8.0);
    let rider = add_rider(&mut app, 1, -60.0);
    let line = place_of(&app, rider).x;
    app.world_mut().spawn(hazard(line, -20.0));
    while place_of(&app, rider).z < -20.0 {
        app.update();
    }
    (place_of(&app, rider).x - line).abs()
}

#[test]
fn a_rider_avoids_a_pothole() {
    let aside = aside_from(pothole);
    assert!(aside > 0.6, "{aside} m beside the middle of the pothole");
}

#[test]
fn a_rider_avoids_the_edge_of_a_puddle_but_not_of_one_that_dried_out() {
    // In the middle of so wide a puddle, a rider does not bother to go around it.
    let aside = aside_from(|x, z| puddle(x + 1.0, z));
    assert!(aside > 0.6, "{aside} m beside their line");
    let aside = aside_from(|x, z| (puddle(x + 1.0, z), ColliderDisabled));
    assert!(aside < 0.1, "{aside} m to avoid a puddle that nobody sees");
}

#[test]
fn a_rider_goes_around_a_player_who_never_moves() {
    for seed in 0..12 {
        let mut app = quiet_street();
        let rider = add_rider(&mut app, seed, -40.0);
        let bike = player(&mut app);
        let x = place_of(&app, rider).x;
        put(&mut app, bike, x);
        let mut seconds = 0;
        while place_of(&app, rider).z < 5.0 {
            run(&mut app, 1);
            seconds += 1;
            assert!(seconds < 30, "seed {seed} is stuck at {}", place_of(&app, rider));
        }
        assert_eq!(touches_of_the_player(&app), 0, "seed {seed}");
    }
}

#[test]
fn a_mattress_touches_what_a_bare_bike_would_pass() {
    let touches = |manner| {
        let mut app = quiet_street();
        let rider = add_the_same_way(&mut app, manner, 1, 86.0);
        let bike = player(&mut app);
        let line = place_of(&app, rider).x;
        // There is no hazard at this end of the street.
        put_at(&mut app, bike, Vec3::new(line + 0.9, 0.6, 90.0));
        app.insert_resource(STRAIGHT_ON);
        for _ in 0..3 * STEPS_PER_SECOND {
            put(&mut app, rider, line);
            app.update();
        }
        touches_of_the_player(&app)
    };
    assert_eq!(touches(Manner::ThreeClients), 0);
    assert!(touches(Manner::WithMattress) > 0);
}
