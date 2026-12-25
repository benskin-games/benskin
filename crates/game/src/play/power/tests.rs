use benskin_sim::map::Map;

use super::*;

#[test]
fn a_wire_that_is_high_or_on_the_ground_stops_nobody() {
    let shape = Shape::default();
    let ground = shape.0.height(0.0, 0.0);
    let stops = |height: f32| {
        let at = |x: f32| Vec3::new(x, ground + height, 0.0);
        solid(at(-0.5), at(0.5), Vec3::ZERO, &shape).is_some()
    };
    assert_eq!([0.1, 1.4, 3.0].map(stops), [false, true, false]);
}

#[test]
fn a_cable_of_the_town_starts_at_its_pole_and_ends_at_its_house_or_at_the_next_pole() {
    let map = Map::first(21);
    let power = Power::new(Network::of(&map), &Town(map.clone()), &Shape::default());
    for (number, cable) in power.network.cables.iter().enumerate() {
        let points = power.points(number, 0.0, |pole| power.standing(pole));
        let near = |at: Vec3, (x, z): (f32, f32)| at.xz().distance(Vec2::new(x, z)) < 0.15;
        assert!(near(points[0], power.network.poles[cable.from].at), "{cable:?}");
        let end = match cable.to {
            End::Pole(pole) => power.network.poles[pole].at,
            End::House { at, .. } => at,
        };
        assert!(near(points[POINTS - 1], end), "{cable:?}");
    }
}
