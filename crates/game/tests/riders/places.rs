//! Where riders come from, wait and disappear.

use super::*;

#[test]
fn riders_come_from_the_front_and_pass_a_player_who_waits() {
    let mut app = new_app(ONLY_FROM_THE_FRONT, Shape::default());
    let bike = player(&mut app);
    put(&mut app, bike, -3.5);
    assert!(riders(&mut app).iter().all(|(place, _)| place.z < -20.0));
    run(&mut app, 25);
    assert!(riders(&mut app).iter().any(|(place, _)| place.z > 20.0));
}

#[test]
fn the_same_seed_gives_the_same_traffic() {
    let after = |seed| {
        let mut app = new_app(Traffic { seed, ..Traffic::default() }, Shape::default());
        run(&mut app, 12);
        riders(&mut app)
    };
    assert_eq!(after(7), after(7));
    assert_ne!(after(7), after(8));
}

#[test]
fn a_rider_far_away_moves_without_physics() {
    let mut app = quiet_street();
    let rider = add_rider(&mut app, 1, -200.0);
    run(&mut app, 1);
    assert!(app.world().get::<RigidBodyDisabled>(rider).is_some());
    assert!(app.world().get::<ColliderDisabled>(rider).is_some());
    let before = place_of(&app, rider);
    run(&mut app, 2);
    let moved = place_of(&app, rider).z - before.z;
    assert!((moved - 2.0 * 0.65 * TOP_SPEED).abs() < 0.5, "{moved} m");
}

#[test]
fn a_rider_gets_physics_near_the_player_and_keeps_their_speed() {
    let mut app = quiet_street();
    let bike = player(&mut app);
    put(&mut app, bike, -8.0);
    let rider = add_rider(&mut app, 1, -90.0);
    let mut last = place_of(&app, rider);
    let mut had_physics = false;
    for _ in 0..12 * STEPS_PER_SECOND {
        app.update();
        let place = place_of(&app, rider);
        assert!((place.z - last.z) < 0.2 && place.z >= last.z, "from {last} to {place}");
        assert!((place.y - last.y).abs() < 0.1, "from {last} to {place}");
        had_physics |= app.world().get::<Far>(rider).is_none();
        last = place;
    }
    assert!(had_physics);
    assert!(last.z > 0.0, "the rider only reached {last}");
}

#[test]
fn a_rider_starts_again_at_the_other_end_out_of_sight() {
    let mut app = quiet_street();
    let rider = add_rider(&mut app, 1, 210.0);
    run(&mut app, 3);
    let place = place_of(&app, rider);
    assert!(place.z < -250.0, "{place}");
}

#[test]
fn nobody_sees_a_rider_wait_at_the_end_of_the_street() {
    let mut app = quiet_street();
    let bike = player(&mut app);
    app.world_mut().get_mut::<Transform>(bike).unwrap().translation.z = -200.0;
    let rider = add_rider(&mut app, 1, 210.0);
    run(&mut app, 3);
    assert!(place_of(&app, rider).z > 210.0);
    assert_eq!(app.world().get::<Visibility>(rider), Some(&Visibility::Hidden));
}

#[test]
fn a_rider_never_falls_off_the_end_of_the_street_next_to_the_player() {
    let mut app = quiet_street();
    let bike = player(&mut app);
    let near_the_end = Vec3::new(-8.0, 0.6, 200.0);
    if let Some(mut place) = app.world_mut().get_mut::<Transform>(bike) {
        place.translation = near_the_end;
    }
    let rider = add_rider(&mut app, 1, 180.0);
    run(&mut app, 7);
    let place = place_of(&app, rider);
    assert!(place.z < -200.0, "{place}");
}

#[test]
fn a_rider_who_leaves_the_player_behind_keeps_their_line_and_holds_the_bike_steady() {
    let mut app = quiet_street();
    let rider = add_rider(&mut app, 1, 60.0);
    run(&mut app, 1);
    let aside = place_of(&app, rider).x + 1.5;
    put(&mut app, rider, aside);
    let bike = player(&mut app);
    if let Some(mut place) = app.world_mut().get_mut::<Transform>(bike) {
        place.translation.z = -60.0;
    }
    app.world_mut().get_mut::<Wobbling>(rider).unwrap().0 = Wobble::after_a_touch(10.0, true);
    run(&mut app, 1);
    assert!(app.world().get::<Far>(rider).is_some());
    let shift = (place_of(&app, rider).x - aside).abs();
    assert!(shift < 0.1, "the rider jumps {shift} m sideways");
    assert!(app.world().get::<Wobbling>(rider).unwrap().0.is_over());
}

/// Puts the player nearer to the far end of the main street than to the near one, and lets a minute pass.
#[test]
fn the_riders_and_the_clients_follow_the_player_along_the_street() {
    let mut app = app_on(RidersRoad::default(), Traffic::default(), Shape::default());
    let bike = player(&mut app);
    put_at(&mut app, bike, Vec3::new(0.0, 1.0, -160.0));
    for _ in 0..60 * STEPS_PER_SECOND {
        app.update();
    }
    let world = app.world_mut();
    let z = world.get::<Transform>(bike).map_or(0.0, |place| place.translation.z);
    let mut riders = world.query_filtered::<&Transform, With<OtherRider>>();
    let near = riders.iter(world).filter(|place| (place.translation.z - z).abs() < 300.0);
    assert_eq!(near.count(), 8);
    let mut clients = world.query::<(&Transform, &Waving)>();
    let waiting = clients.iter(world).filter(|(_, client)| client.waits());
    let near = waiting.filter(|(place, _)| (place.translation.z - z).abs() < 300.0);
    assert!(near.count() >= 1, "nobody waits near the player");
}
