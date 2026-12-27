//! Rides from one map to the next in the water of a river.

use super::*;

fn put_the_bike(app: &mut App, at: Vec3) {
    let mut bikes = app.world_mut().query_filtered::<&mut Transform, With<Bike>>();
    bikes.single_mut(app.world_mut()).unwrap().translation = at;
}

#[test]
fn a_rider_who_sinks_over_the_border_gets_out_on_the_next_map() {
    let mut app = game();
    ride_through_the_gate(&mut app, Region::FirstRoad);
    let town = app.world().resource::<Town>().0.clone();
    let shape = app.world().resource::<Shape>().clone();
    let waters = &town.shown().waters;
    // Where the bike is in the water, and the gate that it is behind.
    let over = |&(x, z): &(f32, f32)| {
        let (join, far) = town.is_over(x, z)?;
        let is_just_over = (over::BEHIND + 1.0..over::BEHIND + 40.0).contains(&far);
        (is_just_over && waters.depth(x, z) > 2.0).then(|| ((x, z), join.gate()))
    };
    let deep = waters.rivers.iter().filter(|it| !it.is_shallow());
    let ((x, z), gate) = deep.flat_map(|it| it.points()).find_map(over).unwrap();

    put_the_bike(&mut app, bike::standing(&shape, gate.at.0, gate.at.1).translation);
    let since = std::time::Instant::now();
    while !app.world().resource::<Next>().has(gate.to, nights::today(app.world())) {
        assert!(since.elapsed().as_secs() < 100, "nobody makes the map behind the gate");
        app.update();
    }
    put_the_bike(&mut app, Vec3::new(x, shape.0.ground(x, z) + bike::SIZE.y / 2.0 + 0.05, z));
    (0..10).for_each(|_| app.update());
    assert_eq!(region(&app), gate.to);
    let mut bikes = app.world_mut().query_filtered::<(&Transform, Has<Sinks>), With<Bike>>();
    assert!(bikes.single(app.world()).unwrap().1, "the bike does not sink on the next map");

    (0..200).for_each(|_| app.update());
    let (bike, sinks) = bikes.single(app.world()).unwrap();
    let at = bike.translation;
    let waters = &app.world().resource::<Town>().0.shown().waters;
    assert!(!sinks && !waters.is_near(at.x, at.z, 1.0), "the bike is still in the river at {at}");
}
