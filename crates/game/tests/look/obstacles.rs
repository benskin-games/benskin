//! Walls, the ground and other riders near the camera.

use super::*;

#[test]
fn a_wall_behind_the_bike_brings_the_camera_closer_instead_of_through_it() {
    let mut app = new_app();
    wall_behind(&mut app);
    frames(&mut app, 6);
    let (place, _) = bike(&mut app);
    let target = place.translation + LOOK_TARGET;
    for frame in 0..90 {
        app.update();
        let seen = camera(&mut app);
        assert!(
            seen.translation.z < 5.8,
            "the camera went through the wall to z={} (frame {frame})",
            seen.translation.z
        );
        assert!(seen.translation.y > 0.2, "the camera went under the ground (frame {frame})");
    }
    let seen = camera(&mut app);
    let away = seen.translation.distance(target);
    assert!(away < 7.5, "the camera stayed {away:.2} m from the bike");
    assert!(seen.translation.z < 5.7, "the camera sits at z={}", seen.translation.z);
}

#[test]
fn a_moto_taxi_that_passes_behind_the_bike_never_moves_the_camera() {
    let mut app = new_app();
    app.world_mut().spawn((
        RigidBody::Kinematic,
        Collider::cuboid(2.0, 3.0, 2.0),
        Transform::from_xyz(0.0, 3.0, 5.0),
    ));
    frames(&mut app, 120);
    let (place, _) = bike(&mut app);
    let seen = camera(&mut app).translation;
    let wanted = old_camera_wanted(&place);
    assert!(seen.distance(wanted) < 0.05, "camera at {seen} instead of {wanted}");
}

#[test]
fn the_camera_never_goes_under_the_ground_or_through_the_wall_while_looking() {
    let mut app = new_app();
    wall_behind(&mut app);
    frames(&mut app, 6);
    click(&mut app, MouseButton::Left);
    let (place, _) = bike(&mut app);
    let target = place.translation + LOOK_TARGET;
    let mut blocked = false;
    for frame in 0..180 {
        let up = if frame % 20 < 10 { 3.0 } else { -3.0 };
        move_mouse(&mut app, Vec2::new(20.0, up));
        app.update();
        let seen = camera(&mut app);
        assert!(
            seen.translation.y > 0.2,
            "the camera went under the ground to y={} (frame {frame})",
            seen.translation.y
        );
        assert!(
            seen.translation.z < 5.8,
            "the camera went through the wall to z={} (frame {frame})",
            seen.translation.z
        );
        let behind =
            looking(&app).yaw().abs() < 0.3 || (PI - looking(&app).yaw().abs()).abs() < 0.3;
        if behind && seen.translation.distance(target) < 7.5 {
            blocked = true;
        }
    }
    assert!(blocked, "the wall never came between the bike and the camera");
}

#[test]
fn looking_up_keeps_the_camera_above_the_ground() {
    let mut app = new_app();
    frames(&mut app, 6);
    click(&mut app, MouseButton::Left);
    move_mouse(&mut app, Vec2::new(0.0, -500.0));
    app.update();
    let look = looking(&app);
    assert!((look.pitch() - PITCH_UP).abs() < 1e-4, "pitch is {}", look.pitch());
    let (place, _) = bike(&mut app);
    let target = place.translation + LOOK_TARGET;
    for frame in 0..90 {
        let seen = camera(&mut app);
        assert!(
            seen.translation.y > 0.3,
            "the camera went under the ground to y={} (frame {frame})",
            seen.translation.y
        );
        app.update();
    }
    let seen = camera(&mut app);
    let away = seen.translation.distance(target);
    // With nothing in its way, the camera stays 8.2 m from the point it looks at.
    assert!(away < 7.5, "the camera stayed {away:.2} m from the bike");
}

#[test]
fn a_wall_right_behind_the_bike_keeps_the_camera_in_front_of_it() {
    let mut app = new_app();
    // The bike drops a little at the start. It stands still by then.
    frames(&mut app, 30);
    let (place, _) = bike(&mut app);
    let target = place.translation + LOOK_TARGET;
    let wall_z = target.z + 0.15;
    app.world_mut().spawn((
        RigidBody::Static,
        Collider::cuboid(40.0, 4.0, 0.1),
        Transform::from_xyz(target.x, target.y + 1.5, wall_z),
    ));
    frames(&mut app, 30);
    let seen = camera(&mut app);
    let offset = seen.translation - target;
    assert!(offset.z <= 0.06, "the camera jumped past the bike to z offset {}", offset.z);
    assert!(
        seen.translation.z < wall_z - 0.05,
        "the camera sits inside the wall at z={}",
        seen.translation.z
    );
    let away = seen.translation.distance(target);
    assert!(away <= 0.2, "the camera stayed {away:.2} m away");
    assert!(seen.translation.is_finite() && seen.rotation.is_finite());
    let towards = (target - seen.translation).normalize();
    let dot = seen.forward().dot(towards);
    assert!(
        dot > 0.95,
        "camera at {} looks {:?} instead of {towards} (dot {dot}, target {target})",
        seen.translation,
        seen.forward()
    );
}

#[test]
fn a_collider_around_the_look_point_keeps_a_valid_camera() {
    let mut app = new_app();
    // The bike drops a little at the start. It stands still by then.
    frames(&mut app, 30);
    let (place, _) = bike(&mut app);
    let target = place.translation + LOOK_TARGET;
    app.world_mut().spawn((
        RigidBody::Static,
        Collider::cuboid(1.0, 0.6, 1.0),
        Transform::from_xyz(target.x, target.y, target.z),
    ));
    frames(&mut app, 30);
    let seen = camera(&mut app);
    assert!(seen.translation.is_finite() && seen.rotation.is_finite());
    assert!(seen.forward().is_finite());
    let away = seen.translation.distance(target);
    assert!((0.04..=0.2).contains(&away), "the camera is {away:.2} m from the bike");
    let towards = (target - seen.translation).normalize();
    assert!(seen.forward().dot(towards) > 0.95, "camera looks {:?}", seen.forward());
}

#[test]
fn a_post_beside_the_camera_never_covers_the_picture() {
    let mut app = new_app();
    frames(&mut app, 60);
    let (place, _) = bike(&mut app);
    let seen = camera(&mut app).translation;
    // Nothing stands between the bike and the camera: the post is just beside their line.
    let post = Vec3::new(seen.x + 0.4, 3.0, seen.z);
    app.world_mut().spawn((
        RigidBody::Static,
        Collider::cuboid(0.4, 6.0, 0.4),
        Transform::from_translation(post),
    ));
    frames(&mut app, 30);
    let seen = camera(&mut app).translation;
    assert!(seen.z < post.z - 0.3, "the camera at {seen} is beside the post at {post}");
    let away = seen.distance(place.translation + LOOK_TARGET);
    assert!(away > 5.0, "the camera came as close as {away:.2} m");
}

#[test]
fn the_camera_never_goes_under_the_water_of_a_river() {
    let mut app = new_app();
    app.insert_resource(Shape(benskin::street::relief()));
    let map = benskin::street::map();
    let waters = &map.waters;
    // The middle of the large river, far from its bridges.
    let is_open = |at: &&(f32, f32)| {
        let far =
            |it: &benskin_sim::water::Bridge| Vec2::from(it.at).distance((**at).into()) > 40.0;
        let ahead = waters.flow(at.0, at.1);
        // The camera is 8 m behind the bike.
        map.has_ground(at.0, at.1)
            && waters.depth(at.0, at.1) > 3.0
            && waters.depth(at.0 - 8.0 * ahead.0, at.1 - 8.0 * ahead.1) > 3.0
            && waters.bridges.iter().all(far)
    };
    let &(x, z) = waters.rivers[0].points().iter().find(is_open).expect("the river is deep");
    let ahead = waters.flow(x, z);
    let surface = benskin_sim::water::LEVEL + app.world().resource::<Shape>().0.lifted_flat(x, z);
    let world = app.world_mut();
    let mut bikes = world.query_filtered::<&mut Transform, With<Bike>>();
    if let Ok(mut bike) = bikes.single_mut(world) {
        // Down on the bed.
        *bike = Transform::from_xyz(x, surface - 2.6, z)
            .with_rotation(Quat::from_rotation_y((-ahead.0).atan2(-ahead.1)));
    }
    click(&mut app, MouseButton::Left);
    move_mouse(&mut app, Vec2::new(0.0, -500.0));
    frames(&mut app, 60);
    let seen = camera(&mut app).translation;
    assert!(waters.depth(seen.x, seen.z) > 0.0, "the camera is over dry ground at {seen}");
    assert!(seen.y > surface + 0.2, "the camera is under the water at {seen}");
}
