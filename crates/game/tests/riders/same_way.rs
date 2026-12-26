//! Riders who go the same way as the player.

use super::*;

#[test]
fn a_loaded_rider_goes_the_same_way_and_the_player_catches_up() {
    for manner in [Manner::ThreeClients, Manner::WithGoat, Manner::WithMattress] {
        let mut app = quiet_street();
        let rider = add_the_same_way(&mut app, manner, 1, -20.0);
        let bike = player(&mut app);
        put(&mut app, bike, -5.0);
        app.insert_resource(STRAIGHT_ON);
        run(&mut app, 7);
        assert!(place_of(&app, rider).z < -40.0, "{manner:?} is at {}", place_of(&app, rider));
        assert!(place_of(&app, bike).z < place_of(&app, rider).z, "{manner:?} is faster");
    }
}

#[test]
fn a_hurried_rider_turns_their_head_and_overtakes_a_slow_player_without_a_touch() {
    for seed in 0..6 {
        let mut app = quiet_street();
        let rider = add_the_same_way(&mut app, Manner::Hurried, seed, 45.0);
        let bike = player(&mut app);
        let x = place_of(&app, rider).x;
        put(&mut app, bike, x);
        app.insert_resource(Controls { throttle: 0.4, steer: 0.0 });
        let mut turned = false;
        for _ in 0..14 * STEPS_PER_SECOND {
            app.update();
            turned |= app.world().get::<OtherRider>(rider).unwrap().signals().head.is_some();
        }
        let (rider, bike) = (place_of(&app, rider), place_of(&app, bike));
        assert!(rider.z < bike.z - 5.0, "seed {seed}: still behind, {rider} and {bike}");
        assert!(turned, "seed {seed}: no clue");
        assert_eq!(touches_of_the_player(&app), 0, "seed {seed}");
    }
}

#[test]
fn loads_start_in_front_of_the_player_and_hurried_riders_behind() {
    let mut app = new_app(Traffic { from_the_front: 0, ..Traffic::default() }, Shape::default());
    let world = app.world_mut();
    let mut riders = world.query::<(&OtherRider, &Transform)>();
    let manners = |behind: bool| {
        let there = riders.iter(world).filter(|(_, place)| (place.translation.z > 0.0) == behind);
        there.map(|(rider, _)| rider.manner()).collect::<Vec<_>>()
    };
    let [ahead, behind] = [false, true].map(manners);
    assert_eq!(behind, [Manner::Hurried; 2]);
    assert_eq!(ahead.len(), 2);
    assert!(ahead.iter().all(|manner| manner.pace() < Manner::Ordinary.pace()), "{ahead:?}");
}
