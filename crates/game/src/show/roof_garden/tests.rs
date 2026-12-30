use benskin_sim::region::Region;

use super::*;
use bevy::ecs::system::RunSystemOnce;

const HALF: i32 = 13;

/// A flat roof of 8 by 8 metres, 3 m high.
fn roof(at: Vec2) -> Roof {
    let places = (-HALF..=HALF).flat_map(|x| (-HALF..=HALF).map(move |z| (x, z)));
    let tops = places
        .map(|(x, z)| Top { at: Vec3::new(x as f32 * 0.3, 3.0, z as f32 * 0.3), normal: Vec3::Y });
    Roof {
        house: at.round().as_ivec2(),
        tops: tops.collect(),
        place: GlobalTransform::from_xyz(at.x, 0.0, at.y),
    }
}

/// The triangles on each of many roofs across a town.
fn on_each_roof(detail: Detail) -> Vec<usize> {
    let nursery = RoofNursery::of(detail);
    let at = |number: i32| Vec2::new((number % 20) as f32, (number / 20) as f32) * 23.0 - 230.0;
    (0..400).map(|it| grown(&[roof(at(it))], Vec2::ZERO, 90.0, &nursery).triangles()).collect()
}

#[test]
fn plants_grow_on_some_roofs_and_cost_little() {
    let fine = on_each_roof(Detail::Good).iter().sum::<usize>() / 400;
    assert!(fine < 2_500, "{fine} triangles on each roof, up close");
    let each = on_each_roof(Detail::Some);
    let bare = each.iter().filter(|it| **it == 0).count();
    let mean = each.iter().sum::<usize>() / each.len();
    let most = each.iter().max().unwrap();
    println!("{bare} of {} are bare, {mean} triangles on each, {most} on one", each.len());
    assert!((160..340).contains(&bare), "{bare} roofs are bare");
    assert!((150..1_200).contains(&mean), "{mean} triangles on each roof");
    assert!(*most < 9_000, "{most} triangles on one roof");
}

#[test]
fn the_same_roof_always_has_the_same_plants() {
    let nursery = RoofNursery::of(Detail::Some);
    let roofs: Vec<Roof> = (0..20).map(|it| roof(Vec2::new(it as f32 * 9.0, 40.0))).collect();
    let once = grown(&roofs, Vec2::ZERO, 90.0, &nursery).triangles();
    assert!(once > 0);
    assert_eq!(once, grown(&roofs, Vec2::ZERO, 90.0, &nursery).triangles());
}

#[test]
fn a_square_is_near_when_the_camera_stands_in_it() {
    assert_eq!(away(IVec2::ZERO, Vec2::splat(3.0)), 0.0);
    assert_eq!(away(IVec2::ZERO, Vec2::new(-10.0, 5.0)), 10.0);
}

#[test]
fn a_roof_keeps_its_plants_when_the_next_map_takes_over() {
    let at = Vec2::new(1930.0, -1110.0);
    let square = (at / SQUARE).floor().as_ivec2();
    // The same house, as each map has it.
    for net in Region::ALL.map(Net::over) {
        let place = in_the_square(net, square, &net.place(at).into());
        let corner = place.transform_point(Vec3::new(4.0, 3.0, -2.0));
        let from_middle = at - middle(square);
        let expected = Vec3::new(4.0 + from_middle.x, 3.0, from_middle.y - 2.0);
        assert!(corner.distance(expected) < 0.01, "{corner} is not {expected}");
    }
}

#[test]
fn a_parasol_has_no_old_roof_and_a_detailed_house_has_one() {
    assert!(!has_an_old_roof(Look::Building(BuildingKind::Terrace, 0)));
    let house = Look::Building(BuildingKind::House, 0);
    assert!(has_an_old_roof(house) && has_an_old_roof(house.on(Level::Full)));
}

/// Whether a square of plants, 40 m wide, stays in the picture when the camera is this far from its side.
fn stays_at(away: f32) -> bool {
    let mut world = World::new();
    let around =
        Aabb3d { min: Vec3::new(-20.0, 0.0, -20.0).into(), max: Vec3::new(20.0, 9.0, 20.0).into() };
    let square = OnRoofs { around, until: 38.0 };
    let place = GlobalTransform::from_xyz(300.0, 5.0, -80.0);
    let square = world.spawn((square, place, Visibility::Inherited)).id();
    world.spawn((Camera3d::default(), GlobalTransform::from_xyz(320.0 + away, 90.0, -80.0)));
    world.run_system_once(leave_out).unwrap();
    world.get::<Visibility>(square) == Some(&Visibility::Inherited)
}

#[test]
fn a_square_goes_only_when_all_its_plants_are_out_of_sight() {
    assert!(stays_at(-20.0), "the camera is over it");
    assert!(stays_at(30.0));
    assert!(stays_at(38.0), "the last plant just fades");
    assert!(!stays_at(45.0));
}
