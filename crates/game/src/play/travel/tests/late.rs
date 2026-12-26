//! The next map is not ready in time.

use super::*;

/// Where the bike is in the country.
fn in_the_country(app: &mut App) -> Vec2 {
    let laid = region(app).laid();
    let mut bikes = app.world_mut().query_filtered::<&Transform, With<Bike>>();
    laid.out(bikes.single(app.world()).unwrap().translation.xz().into()).into()
}

#[test]
fn a_rider_far_behind_the_gate_stays_there_when_the_picture_goes_dark() {
    let mut app = game();
    ride_through_the_gate(&mut app, Region::FirstRoad);
    let town = &app.world().resource::<Town>().0;
    assert!(town.shown().joins().next().is_some(), "the road shows no neighbour");
    let gate = *town.gate_to(Region::MountainTown).unwrap();
    let far = Vec2::from(gate.at) - Vec2::from(gate.inwards) * (over::AT_LAST + 10.0);
    let mut bikes = app.world_mut().query_filtered::<&mut Transform, With<Bike>>();
    let mut bike = bikes.single_mut(app.world_mut()).unwrap();
    (bike.translation.x, bike.translation.z) = far.into();
    app.update();
    assert!(matches!(app.world().resource::<Journey>(), Journey::Leaves(..)), "it was ready");
    let mut before = in_the_country(&mut app);
    for _ in 0..200 {
        app.update();
        let now = in_the_country(&mut app);
        assert!(now.distance(before) < 1.0, "from {before} to {now}");
        before = now;
    }
    assert_eq!(region(&app), Region::MountainTown);
}
