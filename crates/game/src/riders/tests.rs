use std::time::Duration;

use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::horn::Horn;

#[test]
fn eight_riders_near_the_player_never_all_choose_at_the_same_step() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, crate::SimulationPlugin, RidersPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(15_625)))
        .insert_resource(Traffic::EMPTY);
    app.finish();
    app.cleanup();
    app.update();
    let shape = app.world().resource::<Shape>().clone();
    for number in 0..8u8 {
        let z = -10.0 - 7.0 * f32::from(number);
        app.world_mut().spawn(from_the_front(&shape, 1, number.into(), z));
    }
    let mut choices = 0;
    for _ in 0..64 {
        app.update();
        let world = app.world_mut();
        let mut riders = world.query_filtered::<&OtherRider, Without<Far>>();
        let now = riders.iter(world).filter(|rider| rider.since_choice == 0.0).count();
        assert!(now <= 2, "{now} riders choose at once");
        choices += now;
    }
    assert!((78..=90).contains(&choices), "{choices} choices in a second");
}

#[test]
fn riders_hear_the_horn_from_the_bike_of_the_player_only() {
    let mut app = App::new();
    app.init_resource::<BikesNearby>()
        .insert_resource(Horn::sounding())
        .add_systems(Update, look_around);
    let player = (Motorbike, Transform::default(), LinearVelocity::ZERO);
    let player = app.world_mut().spawn(player).id();
    app.world_mut().spawn(from_the_front(&Shape::default(), 1, 1, -10.0));
    app.update();
    let seen = &app.world().resource::<BikesNearby>().0;
    assert_eq!(seen.len(), 2);
    for bike in seen {
        assert_eq!(bike.honks, bike.entity == player);
    }
}

#[test]
fn the_riders_know_the_ends_of_the_main_street() {
    assert_eq!(street::map().main_street(), Some(street::ENDS));
}
