//! Clients whom the other riders take.

use super::*;

#[test]
fn a_rider_takes_a_client_who_waves_then_goes_on() {
    let mut app = new_app(Traffic { seed: 5, clients: 1, ..Traffic::EMPTY }, Shape(Relief::flat()));
    let world = app.world_mut();
    let waving = world.query_filtered::<(Entity, &Transform), With<Waving>>();
    let (client, z) =
        { waving }.single(world).map(|(it, place)| (it, place.translation.z)).unwrap();
    let bike = player(&mut app);
    put_at(&mut app, bike, Vec3::new(-12.0, 0.6, z));
    let rider = add_rider(&mut app, 1, z - 45.0);
    let (mut still, mut stopped_at) = (0, 0.0);
    for _ in 0..16 * STEPS_PER_SECOND {
        app.update();
        if app.world().get::<LinearVelocity>(rider).unwrap().length() < 0.2 {
            still += 1;
            stopped_at = place_of(&app, rider).z;
        }
    }
    let seconds = still as f32 / STEPS_PER_SECOND as f32;
    assert!((3.5..6.0).contains(&seconds), "still for {seconds} s");
    assert!((stopped_at - z).abs() < 8.0, "stopped at {stopped_at} for a client at {z}");
    assert!(place_of(&app, rider).z > z + 10.0, "the rider never leaves");
    assert!(!app.world().get::<Waving>(client).unwrap().waits());
}

#[test]
fn one_rider_takes_one_client() {
    let mut app = new_app(Traffic { seed: 5, clients: 2, ..Traffic::EMPTY }, Shape::default());
    let world = app.world_mut();
    let mut waving = world.query_filtered::<(Entity, &mut Transform), With<Waving>>();
    for ((_, mut client), z) in waving.iter_mut(world).zip([-150.0, -154.0]) {
        client.translation.z = z;
    }
    let clients: Vec<_> = waving.iter(world).map(|(client, _)| client).collect();
    let bike = player(&mut app);
    put_at(&mut app, bike, Vec3::new(-12.0, 0.8, -150.0));
    add_rider(&mut app, 1, -195.0);
    run(&mut app, 14);
    let waits = |client: &&Entity| app.world().get::<Waving>(**client).unwrap().waits();
    assert_eq!(clients.iter().filter(waits).count(), 1);
}

#[test]
fn someone_else_waits_somewhere_else_later() {
    let mut app = new_app(Traffic { seed: 5, clients: 1, ..Traffic::EMPTY }, Shape::default());
    let world = app.world_mut();
    let mut waving = world.query_filtered::<Entity, With<Waving>>();
    let client = waving.single(world).unwrap();
    let before = place_of(&app, client);
    let bike = player(&mut app);
    put_at(&mut app, bike, before.with_x(-12.0));
    add_rider(&mut app, 1, before.z - 45.0);
    run(&mut app, 45);
    assert!(app.world().get::<Waving>(client).unwrap().waits());
    assert!(place_of(&app, client).distance(before) > 1.0);
}

/// Puts the player among the winding lanes, far from the main street.
#[test]
fn the_clients_follow_the_player_into_the_lanes_and_back() {
    let mut app = app_on(RidersRoad::default(), Traffic::default(), Shape::default());
    let bike = player(&mut app);
    let mut waiting_after_a_while = |x: f32| {
        if let Some(mut place) = app.world_mut().get_mut::<Transform>(bike) {
            place.translation = Vec3::new(x, 1.0, -10.0);
        }
        for _ in 0..30 * STEPS_PER_SECOND {
            app.update();
        }
        let world = app.world_mut();
        let mut clients = world.query::<(&Transform, &Waving)>();
        let waiting = clients.iter(world).filter(|(_, client)| client.waits());
        waiting.map(|(place, _)| place.translation).collect::<Vec<_>>()
    };
    let lane = Vec3::new(-306.0, 1.0, -10.0);
    let waiting = waiting_after_a_while(lane.x);
    assert_eq!(waiting.len(), 2);
    assert!(waiting.iter().all(|at| at.distance(lane) < 160.0), "{waiting:?}");
    let waiting = waiting_after_a_while(0.0);
    assert!(waiting.iter().any(|at| at.x.abs() < 6.0), "{waiting:?}");
}

/// A rider with this load 40 m before the only client, on flat ground, while the camera sees all of it.
fn seen_from_afar(manner: Manner) -> (App, Entity, Entity) {
    let mut app = new_app(Traffic { seed: 5, clients: 1, ..Traffic::EMPTY }, Shape(Relief::flat()));
    let world = app.world_mut();
    world.insert_resource(InView::from(Vec3::new(0.0, 4.0, 40.0), Vec3::NEG_Z));
    let mut clients = world.query_filtered::<(Entity, &mut Transform), With<Waving>>();
    let client = clients.iter_mut(world).map(|(client, mut place)| {
        (place.translation.x, place.translation.z) = (5.0, -40.0);
        client
    });
    let client = client.last().unwrap_or(Entity::PLACEHOLDER);
    let rider = add_the_same_way(&mut app, manner, 1, 0.0);
    (app, rider, client)
}

#[test]
fn the_player_sees_where_a_client_goes_whom_someone_else_takes() {
    let (mut app, rider, client) = seen_from_afar(Manner::Ordinary);
    let mut before = place_of(&app, client);
    while app.world().get::<Waving>(client).unwrap().waits() {
        app.update();
        let now = place_of(&app, client);
        assert!(now.distance(before) < 0.05, "they walk, from {before} to {now}");
        before = now;
        assert!(app.world().get::<Transform>(rider).unwrap().translation.z > -80.0, "rode past");
    }
    let aside = (before.x - place_of(&app, rider).x).abs();
    assert!(aside < 1.0, "they get on from {aside} m beside the bike");
    for _ in 0..2 * STEPS_PER_SECOND {
        app.update();
        assert_eq!(app.world().get::<RidesWith>(client).unwrap().bike, rider);
        assert_ne!(app.world().get::<Visibility>(client), Some(&Visibility::Hidden));
    }
    // Then the player looks away.
    app.insert_resource(InView::default());
    app.update();
    assert!(app.world().get::<RidesWith>(client).is_none());
    assert_eq!(app.world().get::<Visibility>(client), Some(&Visibility::Hidden));
}

#[test]
fn a_rider_without_a_seat_left_takes_nobody() {
    let (mut app, _, client) = seen_from_afar(Manner::WithMattress);
    for _ in 0..20 * STEPS_PER_SECOND {
        app.update();
    }
    assert!(app.world().get::<Waving>(client).unwrap().waits());
}
